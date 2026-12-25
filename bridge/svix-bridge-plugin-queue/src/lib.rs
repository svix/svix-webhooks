#![recursion_limit = "256"]

use std::time::{Duration, Instant};

use omniqueue::{Delivery, DynConsumer, QueueError};
use svix_bridge_types::{
    CreateMessageRequest, JsObject, TransformationConfig, TransformerInput, TransformerInputFormat,
    TransformerJob, TransformerOutput, TransformerTx, async_trait, svix::api::Svix,
};

pub const PLUGIN_NAME: &str = env!("CARGO_PKG_NAME");
pub const PLUGIN_VERS: &str = env!("CARGO_PKG_VERSION");

pub mod config;
mod error;
mod gcp_pubsub;
mod rabbitmq;
mod receiver_output;
mod redis;
pub mod sender_input;
mod sqs;

pub use self::config::{into_receiver_output, into_sender_input};
use self::error::Error;

/// Newtype for [`omniqueue::queue::Delivery`].
///
/// Mostly vestigial at this point, though it doesn't hurt to have something to act as a facade to
/// group helper functions for handling payload details.
pub struct DeliveryWrapper(Delivery);

impl From<Delivery> for DeliveryWrapper {
    fn from(value: Delivery) -> Self {
        Self(value)
    }
}

impl DeliveryWrapper {
    /// Delegates to the inner delivery types ack method.
    async fn ack(self) -> Result<(), QueueError> {
        self.0.ack().await.map_err(|(e, _)| e)
    }
    /// Delegates to the inner delivery types nack method.
    async fn nack(self) -> Result<(), QueueError> {
        self.0.nack().await.map_err(|(e, _)| e)
    }

    /// Decodes the inner delivery as String.
    fn raw_payload(&self) -> Result<&str, QueueError> {
        // TODO: used to be unsupported for redis. Is it now? Check for skipped tests to prove it.
        let bytes = self.0.borrow_payload().ok_or(QueueError::NoData)?;
        std::str::from_utf8(bytes).map_err(QueueError::generic)
    }

    /// Decodes the inner delivery as `serde_json::Value`.
    fn payload(&self) -> Result<serde_json::Value, QueueError> {
        self.0.payload_serde_json()?.ok_or(QueueError::NoData)
    }
}

#[async_trait]
trait Consumer {
    /// The source of the stream of messages, e.g. the name or id for the queue, subscription, etc.
    fn source(&self) -> &str;
    /// The name of the messaging system, e.g. rabbitmq, sqs, etc.
    fn system(&self) -> &str;
    /// Gets the channel sender for running transformations.
    fn transformer_tx(&self) -> Option<&TransformerTx>;
    /// The js source for the transformation to run on each payload.
    fn transformation(&self) -> Option<&TransformationConfig>;
    /// The client to use when creating messages in svix.
    fn svix_client(&self) -> &Svix;

    async fn transform(
        &self,
        script: String,
        input: TransformerInput,
    ) -> std::io::Result<JsObject> {
        let (job, rx) = TransformerJob::new(script, input);
        self.transformer_tx()
            .as_ref()
            .expect("transformations not configured")
            .send(job)
            .map_err(|e| Error::Generic(e.to_string()))?;

        let ret = rx
            .await
            .map_err(|_e| Error::Generic("transformation rx failed".to_string()))
            .and_then(|x| {
                x.map_err(|_e| Error::Generic("transformation execution failed".to_string()))
            })?;

        match ret {
            TransformerOutput::Object(v) => Ok(v),
            TransformerOutput::Invalid => {
                Err(Error::Generic("transformation produced unexpected value".to_string()).into())
            }
        }
    }

    /// Gets consumer (likely based on a config value), called by [`consume`].
    async fn consumer(&self) -> std::io::Result<DynConsumer>;

    /// Main consumer loop
    async fn consume(&self) -> std::io::Result<()> {
        let mut consumer = self.consumer().await?;
        tracing::debug!("{} consuming: {}", self.system(), self.source(),);
        loop {
            self.receive(&mut consumer).await?;
        }
    }

    /// Pulls N messages off the queue and feeds them to [`Self::process`].
    #[tracing::instrument(skip_all,
    fields(
        otel.kind = "CONSUMER",
        messaging.system = self.system(),
        messaging.operation = "receive",
        messaging.source = self.source(),
        svix_bridge_plugin.name = crate::PLUGIN_NAME,
        svix_bridge_plugin.vers = crate::PLUGIN_VERS,
    )
    )]
    async fn receive(&self, consumer: &mut DynConsumer) -> std::io::Result<()> {
        // FIXME: omniqueue has a fixed batch size of 1 afaict. Would be nicer to pull N at a time.
        let delivery = consumer.receive().await.map_err(Error::from)?;
        self.process(delivery.into()).await?;
        Ok(())
    }

    /// Parses the delivery as JSON and feeds it into [`create_svix_message`].
    /// Will nack the delivery if either the JSON parse, transformation, or the request to svix fails.
    #[tracing::instrument(skip_all, fields(messaging.operation = "process"))]
    async fn process(&self, delivery: DeliveryWrapper) -> std::io::Result<()> {
        let parsed = if let Some(xform_cfg) = self.transformation() {
            let input = match xform_cfg.format() {
                TransformerInputFormat::Json => {
                    let json_payload = match delivery.payload() {
                        Ok(p) => p,
                        Err(e) => {
                            tracing::warn!("{e}");
                            delivery.nack().await.map_err(Error::from)?;
                            return Ok(());
                        }
                    };
                    TransformerInput::Json(json_payload)
                }
                TransformerInputFormat::String => {
                    // N.b. our redis backend doesn't support string payloads, but higher up in the
                    // call stack, during the plugin construction, we should be catching this and
                    // giving an error about bad config.
                    // If we get here somehow with a redis delivery, this call will panic.
                    let raw_payload = match delivery.raw_payload() {
                        Ok(p) => p,
                        Err(e) => {
                            tracing::warn!("{e}");
                            delivery.nack().await.map_err(Error::from)?;
                            return Ok(());
                        }
                    };
                    // FIXME: if we add a lifetime to `TransformerInput` we might avoid this allocation.
                    TransformerInput::String(raw_payload.to_string())
                }
            };
            let script = xform_cfg.source().clone();
            match self.transform(script, input).await {
                Err(e) => {
                    tracing::error!("nack: {e}");
                    delivery.nack().await.map_err(Error::from)?;
                    return Ok(());
                }
                Ok(x) => serde_json::from_value(serde_json::Value::Object(x)),
            }
        } else {
            // Parse as JSON when not using a transformation because Create Message requires JSON.
            // If this fails, the config needs to change.
            let json_payload = match delivery.payload() {
                Ok(p) => p,
                Err(e) => {
                    tracing::warn!("{e}");
                    delivery.nack().await.map_err(Error::from)?;
                    return Ok(());
                }
            };
            serde_json::from_value(json_payload)
        };
        let payload: CreateMessageRequest = match parsed {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!(err = %e, "nacking invalid message");
                delivery.nack().await.map_err(Error::from)?;
                return Ok(());
            }
        };

        match create_svix_message(self.svix_client(), payload).await {
            Ok(_) => {
                tracing::trace!("ack");
                delivery.ack().await.map_err(Error::from)?
            }
            Err(e) => {
                tracing::error!("nack: {e}");
                delivery.nack().await.map_err(Error::from)?
            }
        }
        Ok(())
    }
}

async fn run_inner(consumer: &(impl Consumer + Send + Sync)) -> ! {
    let mut fails: u64 = 0;
    let mut last_fail = Instant::now();
    let system_name = consumer.system();
    let source = consumer.source();

    tracing::info!("{system_name} starting: {source}");

    loop {
        if let Err(e) = consumer.consume().await {
            tracing::error!("{e}");
        }

        tracing::error!("{system_name} disconnected: {source}");

        if last_fail.elapsed() > Duration::from_secs(10) {
            // reset the fail count if we didn't have a hiccup in the past short while.
            tracing::trace!("been a while since last fail, resetting count");
            fails = 0;
        } else {
            fails += 1;
        }

        last_fail = Instant::now();
        tokio::time::sleep(Duration::from_millis((300 * fails).min(3000))).await;
    }
}

#[tracing::instrument(skip_all, level = "error", fields(
    app_id,
    event_type = message.event_type
))]
async fn create_svix_message(
    svix: &Svix,
    CreateMessageRequest { app_id, message }: CreateMessageRequest,
) -> std::io::Result<()> {
    svix.message()
        .create(
            app_id, message,
            // FIXME: add a way for the caller to give an idempotency key like we have in kafka
            None,
        )
        .await
        .map_err(Error::from)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use omniqueue::backends::InMemoryBackend;
    use svix_bridge_types::{TransformerInputFormat, svix::api::Svix};

    use super::*;

    struct TestConsumer {
        svix: Svix,
        transformation: Option<TransformationConfig>,
        transformer_tx: Option<TransformerTx>,
    }

    #[async_trait]
    impl Consumer for TestConsumer {
        fn source(&self) -> &str {
            "test"
        }
        fn system(&self) -> &str {
            "in-memory"
        }
        fn transformer_tx(&self) -> Option<&TransformerTx> {
            self.transformer_tx.as_ref()
        }
        fn transformation(&self) -> Option<&TransformationConfig> {
            self.transformation.as_ref()
        }
        fn svix_client(&self) -> &Svix {
            &self.svix
        }
        async fn consumer(&self) -> std::io::Result<DynConsumer> {
            unimplemented!()
        }
    }

    /// Valid JSON which is not a Create Message request should be nacked, not bubbled up as an
    /// error which would leave the delivery neither acked nor nacked.
    async fn assert_nacked(consumer: TestConsumer) {
        let (producer, mut queue) = InMemoryBackend::new_pair();
        producer.send_raw(br#"{"foo":"bar"}"#).await.unwrap();
        let delivery = queue.receive().await.unwrap();

        consumer
            .process(delivery.into())
            .await
            .expect("Process shouldn't bubble up errors");

        // The in-memory backend puts nacked messages back on the queue.
        assert_eq!(queue.len(), 1);
    }

    #[tokio::test]
    async fn test_process_nacks_unexpected_shape() {
        assert_nacked(TestConsumer {
            svix: Svix::new("xxxx".into(), None),
            transformation: None,
            transformer_tx: None,
        })
        .await;
    }

    #[tokio::test]
    async fn test_process_nacks_unexpected_transformation_output() {
        let (transformer_tx, mut transformer_rx) =
            tokio::sync::mpsc::unbounded_channel::<TransformerJob>();
        tokio::spawn(async move {
            while let Some(job) = transformer_rx.recv().await {
                let TransformerInput::Json(input) = job.input else {
                    unreachable!()
                };
                let output = input.as_object().unwrap().clone();
                job.callback_tx
                    .send(Ok(TransformerOutput::Object(output)))
                    .ok();
            }
        });

        assert_nacked(TestConsumer {
            svix: Svix::new("xxxx".into(), None),
            transformation: Some(TransformationConfig::Explicit {
                format: TransformerInputFormat::Json,
                src: String::from("function handler(x) { return x; }"),
            }),
            transformer_tx: Some(transformer_tx),
        })
        .await;
    }
}
