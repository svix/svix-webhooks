use lapin::{
    ConnectionProperties,
    options::{BasicConsumeOptions, ExchangeDeclareOptions, QueueBindOptions, QueueDeclareOptions},
    types::{AMQPValue, FieldTable},
};
use omniqueue::backends::{RabbitMqBackend, RabbitMqConfig};
use svix_ksuid::{KsuidLike, KsuidMs};

use super::{TaskQueueConsumer, TaskQueueProducer};
use crate::error::{Result, Traceable};

/// Returns a new_pair producers/consumers that use RabbitMQ under the hood.
///
/// USE WITH CAUTION - For the time being, this implementation has only been exercised in local development
/// and testing environments. There may be production kinks that need working out
pub async fn new_pair(
    dsn: &str,
    queue_name: String,
    prefetch_size: u16,
) -> Result<(TaskQueueProducer, TaskQueueConsumer)> {
    let conn = lapin::Connection::connect(dsn, ConnectionProperties::default()).await?;
    let channel = conn.create_channel().await.unwrap();

    let exchange_name = declare_delayed_message_exchange(&channel).await.trace()?;
    declare_bound_queue(&queue_name, &exchange_name, &channel)
        .await
        .trace()?;

    drop(channel);

    // Ref https://www.rabbitmq.com/amqp-0-9-1-reference.html#basic.consume.consumer-tag
    //
    // Include a random KSUID to prevent possible errors around duplicate consumer tags.
    let consumer_tag = format!("{queue_name}-consumer-{}", KsuidMs::now(None));

    let (producer, consumer) = RabbitMqBackend::builder(RabbitMqConfig {
        uri: dsn.to_owned(),
        connection_properties: ConnectionProperties::default().enable_auto_recover(),
        publish_exchange: "first-message".to_owned(),
        publish_routing_key: queue_name.clone(),
        publish_options: Default::default(),
        publish_properties: Default::default(),
        consume_queue: queue_name,
        consumer_tag,
        consume_options: BasicConsumeOptions {
            // https://www.rabbitmq.com/amqp-0-9-1-reference.html#domain.no-local
            // false because I don't care if the same connection reads and publishes to the same
            // queue
            no_local: false,

            // https://www.rabbitmq.com/amqp-0-9-1-reference.html#domain.no-ack
            // Obviously want message ACKs to ensure message are handled
            no_ack: false,

            // https://www.rabbitmq.com/amqp-0-9-1-reference.html#basic.consume.exclusive
            // More than one worker should be able to read from the same queue
            exclusive: false,

            // https://www.rabbitmq.com/amqp-0-9-1-reference.html#domain.no-wait
            // want the server to respond if there's a failure
            nowait: false,
        },
        consume_arguments: Default::default(),
        // Ref https://www.rabbitmq.com/amqp-0-9-1-reference.html#basic.qos.prefetch-size
        //
        // prefetch_size tells the consumer how many messages to load in batches from the queue.
        // Higher values generally means better queue performance (fewer messages stuck in the
        // queue), at the cost of consumer memory.
        // Additionally, if the prefetch_size is *too* large, a single worker can "starve" other
        // workers, potentially hurting total message throughput.
        //
        // "global" enforces the same limit for other consumers on the channel, which isn't
        // necessarily what we want
        consume_prefetch_count: Some(prefetch_size),
        requeue_on_nack: false, // TODO
    })
    .build_pair()
    .await
    .expect("Error initializing rabbitmq queue");

    let producer = TaskQueueProducer::new(producer);
    let consumer = TaskQueueConsumer::new(consumer);

    Ok((producer, consumer))
}

async fn declare_delayed_message_exchange(channel: &lapin::Channel) -> Result<String> {
    let exchange_name = "first-message";

    // See https://www.rabbitmq.com/amqp-0-9-1-reference.html#exchange.declare
    let opts = ExchangeDeclareOptions {
        // Want the server to create the exchange if it doesn't already exist
        passive: false,
        nowait: false,
        // Want the exchange to survive restarts, and not be deleted even when the underlying queues are
        // deleted
        durable: true,
        auto_delete: false,
        internal: false,
    };

    // See https://github.com/rabbitmq/rabbitmq-delayed-message-exchange#usage
    let mut args = FieldTable::default();
    args.insert(
        "x-delayed-type".into(),
        AMQPValue::LongString("direct".into()),
    );

    channel
        .exchange_declare(
            exchange_name.into(),
            lapin::ExchangeKind::Custom("x-delayed-message".into()),
            opts,
            args,
        )
        .await?;

    Ok(exchange_name.to_owned())
}

async fn declare_bound_queue(
    queue_name: &str,
    exchange_name: &str,
    channel: &lapin::Channel,
) -> Result<()> {
    // Ref https://www.rabbitmq.com/amqp-0-9-1-quickref.html#queue.declare
    let opts = QueueDeclareOptions {
        // If the queue already exists with the same configuration, we want the server to respond w/OK
        // Alternatively, if the queue exists with a _different_ configuration, we want this to fail
        passive: false,
        nowait: false,

        // We want to support multiple consumers per queue
        exclusive: false,

        // We want the queue to survive rust-primary restarts
        durable: true,
        auto_delete: false,
    };

    // Refs https://www.rabbitmq.com/maxlength.html#definition-using-x-args and https://www.rabbitmq.com/dlx.html#using-optional-queue-arguments
    // We may want to figure out what the queue length enforcement looks like and dead letter queueing at a later point in time
    let args = FieldTable::default();
    channel.queue_declare(queue_name.into(), opts, args).await?;

    let routing_key = queue_name;

    channel
        .queue_bind(
            queue_name.into(),
            exchange_name.into(),
            routing_key.into(),
            QueueBindOptions { nowait: false },
            FieldTable::default(),
        )
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use futures::StreamExt as _;
    use lapin::options::{BasicConsumeOptions, BasicQosOptions};
    use svix_ksuid::{KsuidLike as _, KsuidMs};
    use tokio::{
        io::copy_bidirectional,
        net::{TcpListener, TcpStream},
        sync::oneshot,
        task::JoinSet,
        time::{sleep, timeout},
    };
    use url::Url;

    use crate::{cfg, queue::QueueTask};

    #[tokio::test]
    // Run with the RabbitMQ service in testing-docker-compose.yml.
    #[ignore]
    async fn test_existing_rabbitmq_queue_recovers_after_connection_loss() {
        let config = cfg::load().expect("error loading configuration");
        let cfg::QueueBackend::RabbitMq(dsn) = config.queue_backend() else {
            panic!("the RabbitMQ backend must be enabled");
        };

        let mut proxy_dsn = Url::parse(dsn).unwrap();
        let upstream = (
            proxy_dsn.host_str().unwrap().to_owned(),
            proxy_dsn.port().unwrap_or(5672),
        );
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        proxy_dsn.set_host(Some("127.0.0.1")).unwrap();
        proxy_dsn
            .set_port(Some(listener.local_addr().unwrap().port()))
            .unwrap();

        let (disconnect, mut disconnect_requested) = oneshot::channel();
        let (disconnected, disconnect_complete) = oneshot::channel();
        let (reconnected, reconnect_complete) = oneshot::channel();
        let proxy = tokio::spawn(async move {
            let mut connections = JoinSet::new();
            let mut disconnected = Some(disconnected);
            let mut reconnected = Some(reconnected);
            loop {
                tokio::select! {
                    accepted = listener.accept() => {
                        let (mut client, _) = accepted.unwrap();
                        if let Some(reconnected) = reconnected.take_if(|_| disconnected.is_none()) {
                            reconnected.send(()).unwrap();
                        }
                        let upstream = upstream.clone();
                        connections.spawn(async move {
                            let mut broker = TcpStream::connect((upstream.0.as_str(), upstream.1))
                                .await
                                .unwrap();
                            let _ = copy_bidirectional(&mut client, &mut broker).await;
                        });
                    }
                    _ = connections.join_next(), if !connections.is_empty() => {}
                    _ = &mut disconnect_requested, if disconnected.is_some() => {
                        connections.shutdown().await;
                        disconnected.take().unwrap().send(()).unwrap();
                    }
                }
            }
        });

        let queue_name = format!("test_rabbitmq_recovery_{}", KsuidMs::now(None));
        let (producer, mut consumer) = super::new_pair(proxy_dsn.as_str(), queue_name, 1)
            .await
            .unwrap();
        producer.send(&QueueTask::HealthCheck, None).await.unwrap();
        let delivery = consumer
            .receive_all(Duration::from_secs(5))
            .await
            .unwrap()
            .pop()
            .expect("initial delivery");
        delivery.ack().await.unwrap();

        disconnect.send(()).unwrap();
        disconnect_complete.await.unwrap();

        timeout(Duration::from_secs(20), async {
            // A publish can report success on the old socket before Lapin notices the disconnect.
            reconnect_complete.await.unwrap();
            // Use the same producer and consumer that held the disconnected sockets.
            while producer.send(&QueueTask::HealthCheck, None).await.is_err() {
                sleep(Duration::from_millis(100)).await;
            }
            loop {
                let delivery = consumer
                    .receive_all(Duration::from_millis(200))
                    .await
                    .ok()
                    .and_then(|deliveries| deliveries.into_iter().next());
                if let Some(delivery) = delivery {
                    delivery.ack().await.unwrap();
                    break;
                }
                sleep(Duration::from_millis(100)).await;
            }
        })
        .await
        .expect("existing producer and consumer should deliver after the connection drops");
        proxy.abort();
    }

    #[tokio::test]
    // run with `cargo test -- --ignored rabbitmq` only when rabbitmq is up and configured
    #[ignore]
    async fn test_messages_have_ids() {
        const QUEUE_NAME: &str = "test_messages_have_ids_q";

        let cfg = cfg::load().expect("Error loading configuration");
        let cfg::QueueBackend::RabbitMq(dsn) = cfg.queue_backend() else {
            panic!("This test must only run when the rabbitmq backend is enabled");
        };
        let prefetch_size = cfg.rabbit_consumer_prefetch_size.unwrap_or(1);

        // Send message with omniqueue
        {
            let (producer, _) = super::new_pair(dsn, QUEUE_NAME.to_owned(), prefetch_size)
                .await
                .unwrap();

            producer.send(&QueueTask::HealthCheck, None).await.unwrap();
        }

        // Receive with lapin consumer
        {
            let conn = lapin::Connection::connect(dsn, lapin::ConnectionProperties::default())
                .await
                .unwrap();
            let channel = conn.create_channel().await.unwrap();

            let consumer_tag = format!("{QUEUE_NAME}-consumer-{}", KsuidMs::now(None));

            let opts = BasicConsumeOptions {
                no_local: false,
                no_ack: false,
                exclusive: false,
                nowait: false,
            };

            channel
                .basic_qos(prefetch_size, BasicQosOptions { global: false })
                .await
                .unwrap();

            let mut consumer = channel
                .basic_consume(
                    QUEUE_NAME.into(),
                    consumer_tag.into(),
                    opts,
                    Default::default(),
                )
                .await
                .unwrap();

            let delivery = consumer.next().await.unwrap().unwrap();

            // ... to assert that there is a message ID
            delivery.properties.message_id().as_ref().unwrap();
        }
    }
}
