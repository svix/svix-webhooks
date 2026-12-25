// SPDX-FileCopyrightText: © 2022 Svix Authors
// SPDX-Licensepub(crate) -Identifier: MIT

use std::{
    num::NonZeroU16,
    sync::{
        Arc, LazyLock,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
    time::Duration,
};

use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{DateTime, TimeDelta, Utc};
use futures::future;
use http::{
    HeaderMap, HeaderName, HeaderValue, StatusCode, Version,
    header::{CONTENT_TYPE, RETRY_AFTER, USER_AGENT},
};
use itertools::Itertools;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
    prelude::DateTimeUtc,
};
use serde::{Deserialize, Serialize};
use tokio::time::sleep;
use tracing::Instrument;

use crate::{
    cfg::Configuration,
    core::{
        cache::{Cache, CacheBehavior, CacheKey, CacheValue, kv_def},
        cryptography::Encryption,
        message_app::{CreateMessageApp, CreateMessageEndpoint},
        operational_webhooks::{
            EndpointDisabledEventData, MessageAttemptEvent, OperationalWebhook,
            OperationalWebhookSender,
        },
        types::{
            ApplicationId, ApplicationUid, BaseId, CasePreservingHeaderMap, EndpointHeaders,
            EndpointId, EndpointSecretInternal, EndpointSecretType, MessageAttemptId,
            MessageAttemptTriggerType, MessageId, MessageStatus, MessageUid, OrganizationId,
        },
        webhook_http_client::{Error as WebhookClientError, RequestBuilder, WebhookClient},
    },
    db::models::{endpoint, message, messageattempt, messagecontent, messagedestination},
    error::{Error, Result},
    queue::{MessageTask, QueueTask, TaskQueueConsumer, TaskQueueProducer},
    v1::utils::get_unix_timestamp,
};

// The maximum variation from the retry schedule when applying jitter to a resent webhook event in
// percent deviation
const JITTER_DELTA: f32 = 0.2;
const OVERLOAD_PENALTY_SECS: u64 = 60;

const OUR_USER_AGENT: HeaderValue =
    HeaderValue::from_static(concat!("Svix-Webhooks/", env!("CARGO_PKG_VERSION")));
const APPLICATION_JSON: HeaderValue = HeaderValue::from_static("application/json");

pub const WEBHOOK_ID: HeaderName = HeaderName::from_static("webhook-id");
pub const WEBHOOK_TIMESTAMP: HeaderName = HeaderName::from_static("webhook-timestamp");
pub const WEBHOOK_SIGNATURE: HeaderName = HeaderName::from_static("webhook-signature");

pub const SVIX_ID: HeaderName = HeaderName::from_static("svix-id");
pub const SVIX_TIMESTAMP: HeaderName = HeaderName::from_static("svix-timestamp");
pub const SVIX_SIGNATURE: HeaderName = HeaderName::from_static("svix-signature");

/// Send the MessageAttemptFailingEvent after exceeding this number of failed attempts
const OP_WEBHOOKS_SEND_FAILING_EVENT_AFTER: usize = 4;

const RESPONSE_MAX_SIZE: usize = 20000;

/// A simple struct noting the context of the wrapped [`DateTimeUtc`]. This struct is returned when
/// you are to disable disable an endpoint. This is optionally returned by [`process_failure_cache`]
/// which is to be called after all retry events are exhausted.
#[repr(transparent)]
struct EndpointDisableInfo {
    first_failure_at: DateTimeUtc,
}

/// The first_failure_at time is only stored in Postgres after the endpoint has been disabled.
/// Otherwise, it is stored in the cache with an expiration.
#[derive(Deserialize, Serialize)]
pub struct FailureCacheValue {
    pub first_failure_at: DateTimeUtc,
}

kv_def!(FailureCacheKey, FailureCacheValue);

impl FailureCacheKey {
    pub fn new(
        org_id: &OrganizationId,
        app_id: &ApplicationId,
        endp_id: &EndpointId,
    ) -> FailureCacheKey {
        FailureCacheKey(format!("SVIX_FAILURE_CACHE_{org_id}_{app_id}_{endp_id}"))
    }
}

/// Called upon the successful dispatch of an endpoint. Simply clears the cache of a
/// [`FailureCacheKey`]/[`FailureCacheValue`] pair associated with a given endpoint. This is such
/// that an endpoint that was previously not responding is not disabled after responding again.
///
/// If the key value pair does not already exist in the cache, indicating that the endpoint never
/// stopped responding, no operation is performed.
#[tracing::instrument(skip_all)]
async fn process_endpoint_success(
    cache: &Cache,
    app_id: &ApplicationId,
    org_id: &OrganizationId,
    endp: &CreateMessageEndpoint,
) -> Result<()> {
    let key = FailureCacheKey::new(org_id, app_id, &endp.id);

    cache.delete(&key).await.map_err(Error::cache)
}

/// Called upon endpoint failure. Returns whether to disable the endpoint based on the time of first
/// failure stored in the cache.
///
/// If no failure has previously been reported, then now is cached as the time of first failure and
/// the endpoint is not disabled.
///
/// If there has been a  previous failure, then it is compared to the configured grace period, where
/// if there have been only failures within the grace period, then the endpoint is disabled.
///
/// All cache values are set with an expiration time greater that the grace period, so occasional
/// failures will not cause an endpoint to be disabled.
#[tracing::instrument(skip_all)]
async fn process_endpoint_failure(
    cache: &Cache,
    app_id: &ApplicationId,
    org_id: &OrganizationId,
    endp: &CreateMessageEndpoint,
    disable_in: Duration,
) -> Result<Option<EndpointDisableInfo>> {
    let key = FailureCacheKey::new(org_id, app_id, &endp.id);
    let now = Utc::now();

    // If it already exists in the cache, see if the grace period has already elapsed
    if let Some(FailureCacheValue { first_failure_at }) = cache
        .get::<FailureCacheValue>(&key)
        .await
        .map_err(Error::generic)?
    {
        if now - first_failure_at
            > TimeDelta::from_std(disable_in).expect("Given `disable_in` is too large")
        {
            Ok(Some(EndpointDisableInfo { first_failure_at }))
        } else {
            Ok(None)
        }
    }
    // If it does not yet exist in the cache, set the first_failure_at value to now
    else {
        cache
            .set(
                &key,
                &FailureCacheValue {
                    first_failure_at: now,
                },
                // Failures are forgiven after double the `disable_in` `Duration` with the expiry of
                // the Redis key
                disable_in * 2,
            )
            .await
            .map_err(Error::generic)?;

        Ok(None)
    }
}

/// Sign a message
fn sign_msg(
    main_secret: &Encryption,
    timestamp: i64,
    body: &str,
    msg_id: &MessageId,
    endpoint_signing_keys: &[&EndpointSecretInternal],
) -> String {
    let to_sign = format!("{msg_id}.{timestamp}.{body}");

    endpoint_signing_keys
        .iter()
        .format_with(" ", |x, f| {
            let sig = x.sign(main_secret, to_sign.as_bytes());
            let version = match x.type_() {
                EndpointSecretType::Hmac256 => "v1",
                EndpointSecretType::Ed25519 => "v1a",
            };

            f(&format_args!("{version},{}", STANDARD.encode(sig)))
        })
        .to_string()
}

/// Generates a set of headers for any one webhook event
fn generate_msg_headers(
    timestamp: i64,
    msg_id: &MessageId,
    signatures: String,
    whitelabel_headers: bool,
    configured_headers: Option<&EndpointHeaders>,
    _endpoint_url: &str,
) -> Result<CasePreservingHeaderMap> {
    let mut headers = CasePreservingHeaderMap::new();
    let id_hdr = msg_id
        .0
        .parse()
        .map_err(|e| Error::generic(format_args!("Error parsing message id: {e:?}")))?;
    let timestamp = timestamp
        .to_string()
        .parse()
        .map_err(|e| Error::generic(format_args!("Error parsing message timestamp: {e:?}")))?;
    let signatures_str = signatures
        .parse()
        .map_err(|e| Error::generic(format_args!("Error parsing message signatures: {e:?}")))?;
    if whitelabel_headers {
        headers.insert(WEBHOOK_ID, id_hdr);
        headers.insert(WEBHOOK_TIMESTAMP, timestamp);
        headers.insert(WEBHOOK_SIGNATURE, signatures_str);
    } else {
        headers.insert(SVIX_ID, id_hdr);
        headers.insert(SVIX_TIMESTAMP, timestamp);
        headers.insert(SVIX_SIGNATURE, signatures_str);
    }
    headers.insert(USER_AGENT, OUR_USER_AGENT);
    headers.insert(CONTENT_TYPE, APPLICATION_JSON);
    if let Some(configured_headers) = configured_headers {
        for (k, v) in &configured_headers.0 {
            match v.parse() {
                Ok(v) => {
                    if let Err(e) = headers.try_insert(k, v) {
                        tracing::error!("Invalid HeaderName {}: {}", k, e);
                    }
                }
                Err(e) => {
                    tracing::error!("Invalid HeaderValue {}: {}", v, e);
                }
            }
        }
    }

    Ok(headers)
}

#[derive(Clone)]
struct WorkerContext<'a> {
    cfg: &'a Configuration,
    cache: &'a Cache,
    db: &'a DatabaseConnection,
    queue_tx: &'a TaskQueueProducer,
    op_webhook_sender: &'a OperationalWebhookSender,
    webhook_client: &'a WebhookClient,
}

struct FailedDispatch {
    attempt: messageattempt::ActiveModel,
    err: WebhookClientError,
    retry_after: Option<DateTime<Utc>>,
}

struct SuccessfulDispatch(messageattempt::ActiveModel);

#[allow(clippy::large_enum_variant)]
enum IncompleteDispatch {
    Pending(PendingDispatch),
    #[allow(dead_code)]
    Failed(FailedDispatch),
}

struct PendingDispatch {
    method: http::Method,
    url: String,
    headers: CasePreservingHeaderMap,
    payload: String,
    request_timeout: Duration,
    created_at: DateTimeUtc,
}

// Clippy fails to compute the first variant's size, stating it as
// "at least 0 bytes". They're actually very similar in size.
#[allow(clippy::large_enum_variant)]
enum CompletedDispatch {
    Failed(FailedDispatch),
    Successful(SuccessfulDispatch),
}

#[tracing::instrument(skip_all)]
async fn prepare_dispatch(
    WorkerContext { cfg, .. }: &WorkerContext<'_>,
    DispatchContext {
        msg_task,
        payload,
        endp,
        ..
    }: DispatchContext<'_>,
) -> Result<IncompleteDispatch> {
    let attempt_created_at = Utc::now();

    let headers = {
        let keys = endp.valid_signing_keys();

        let signatures = sign_msg(
            &cfg.encryption,
            attempt_created_at.timestamp(),
            payload,
            &msg_task.msg_id,
            &keys,
        );

        generate_msg_headers(
            attempt_created_at.timestamp(),
            &msg_task.msg_id,
            signatures,
            cfg.whitelabel_headers,
            endp.headers.as_ref(),
            &endp.url,
        )?
    };

    Ok(IncompleteDispatch::Pending(PendingDispatch {
        method: http::Method::POST,
        url: endp.url.clone(),
        headers,
        payload: payload.to_owned(),
        request_timeout: *cfg.worker_request_timeout,
        created_at: attempt_created_at,
    }))
}

#[tracing::instrument(skip_all)]
async fn make_http_call(
    DispatchContext {
        msg_task,
        endp,
        db_attempt_number,
        ..
    }: DispatchContext<'_>,
    PendingDispatch {
        method,
        url,
        headers,
        payload,
        request_timeout,
        created_at,
    }: PendingDispatch,
    client: &WebhookClient,
) -> Result<CompletedDispatch> {
    let req = RequestBuilder::new(request_timeout)
        .method(method)
        .uri_str(&url)
        .map_err(|e| Error::validation(format_args!("URL is invalid: {e:?}")))?
        .headers(headers)
        .body(payload, HeaderValue::from_static("application/json"))
        .version(Version::HTTP_11)
        .build()
        .map_err(Error::generic)?;

    let attempt = messageattempt::ActiveModel {
        // Set both ID and created_at to the same timestamp
        id: Set(MessageAttemptId::new(created_at.into(), None)),
        created_at: Set(created_at.into()),
        msg_id: Set(msg_task.msg_id.clone()),
        endp_id: Set(endp.id.clone()),
        msg_dest_id: Set(None),
        url: Set(endp.url.clone()),
        ended_at: Set(Some(Utc::now().into())),
        trigger_type: Set(msg_task.trigger_type),
        response_duration_ms: Set(0), // Default to 0, will be updated after the request
        attempt_number: Set(db_attempt_number),
        ..Default::default()
    };

    match client.execute(req, RESPONSE_MAX_SIZE).await {
        Ok(res) => {
            // Calculate the duration in milliseconds
            let duration_ms = (Utc::now() - created_at).num_milliseconds();

            let status_code = res.status().as_u16() as i16;
            let status = if res.status().is_success() {
                MessageStatus::Success
            } else {
                MessageStatus::Fail
            };

            let http_error = if !res.status().is_success() {
                Some(WebhookClientError::FailureStatus(res.status()))
            } else {
                None
            };

            let attempt = messageattempt::ActiveModel {
                response_status_code: Set(status_code),
                response: Set(bytes_to_string(res.body)),
                status: Set(status),
                response_duration_ms: Set(duration_ms),
                ..attempt
            };

            match http_error {
                Some(err) => {
                    let retry_after = retry_after(&res.headers, Utc::now());
                    Ok(CompletedDispatch::Failed(FailedDispatch {
                        attempt,
                        err,
                        retry_after,
                    }))
                }
                None => Ok(CompletedDispatch::Successful(SuccessfulDispatch(attempt))),
            }
        }
        Err(err) => {
            // For errors, we still calculate the duration
            let duration_ms = (Utc::now() - created_at).num_milliseconds();

            Ok(CompletedDispatch::Failed(FailedDispatch {
                attempt: messageattempt::ActiveModel {
                    response_status_code: Set(0),
                    response: Set(err.to_string()),
                    status: Set(MessageStatus::Fail),
                    response_duration_ms: Set(duration_ms),
                    ..attempt
                },
                err,
                retry_after: None,
            }))
        }
    }
}

#[tracing::instrument(skip_all, fields(response_code))]
async fn handle_successful_dispatch(
    WorkerContext {
        cache,
        db,
        op_webhook_sender,
        ..
    }: &WorkerContext<'_>,
    DispatchContext {
        org_id,
        endp,
        app_id,
        app_uid,
        msg_task,
        msg_uid,
        ..
    }: DispatchContext<'_>,
    SuccessfulDispatch(mut attempt): SuccessfulDispatch,
) -> Result<()> {
    attempt.ended_at = Set(Some(Utc::now().into()));
    attempt.next_attempt = Set(None);
    let attempt = attempt.insert(*db).await?;

    process_endpoint_success(cache, app_id, org_id, endp).await?;

    tracing::Span::current().record("response_code", attempt.response_status_code);
    tracing::info!("Webhook success.");

    if msg_task.attempt_count as usize >= OP_WEBHOOKS_SEND_FAILING_EVENT_AFTER {
        if let Err(e) = op_webhook_sender
            .send_operational_webhook(
                org_id,
                OperationalWebhook::MessageAttemptRecovered(MessageAttemptEvent {
                    app_id: app_id.clone(),
                    app_uid: app_uid.cloned(),
                    endpoint_id: msg_task.endpoint_id.clone(),
                    msg_id: msg_task.msg_id.clone(),
                    msg_event_id: msg_uid.cloned(),
                    last_attempt: attempt.into(),
                }),
            )
            .await
        {
            tracing::error!(
                "Failed sending MessageAttemptRecovered Operational Webhook: {}",
                e
            );
        }
    }

    Ok(())
}

const MAX_RETRY_AFTER: TimeDelta = TimeDelta::days(7);

fn retry_after_inner(
    retry_after_str: &str,
    now: DateTime<Utc>,
    upper_bound: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    if let Ok(date) = DateTime::parse_from_rfc2822(retry_after_str) {
        return Some(date.with_timezone(&Utc));
    }

    if let Ok(date) = DateTime::parse_from_rfc3339(retry_after_str) {
        return Some(date.with_timezone(&Utc));
    }

    if let Ok(seconds_f64) = retry_after_str.parse::<f64>() {
        let seconds = seconds_f64.ceil() as i64;
        if seconds < 0 {
            tracing::debug!(retry_after_str, seconds, "ignoring negative retry-after");
            return None;
        }
        let duration = chrono::TimeDelta::try_seconds(seconds).unwrap_or(MAX_RETRY_AFTER);
        return Some(now.checked_add_signed(duration).unwrap_or_else(|| {
            tracing::warn!(retry_after_str, "unreasonably long value for retry-after");
            upper_bound
        }));
    }

    tracing::debug!("Failed to parse retry-after header: {}", retry_after_str);
    None
}

/// Parse the Retry-After header
///
/// This supports both RFC2822 and RFC3339 absolute date-times, as well as integer/floating-point
/// numbers of seconds. The returned value is clamped to not more than [`MAX_RETRY_AFTER`] in the
/// future
pub fn retry_after(hdr_map: &HeaderMap, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let retry_after = hdr_map.get(RETRY_AFTER)?;
    let retry_after_str = retry_after.to_str().ok()?;

    let upper_bound = now + MAX_RETRY_AFTER;

    retry_after_inner(retry_after_str, now, upper_bound).map(|v| v.clamp(now, upper_bound))
}

fn limit_retry_delay(base: Duration, retry_after: Duration) -> Duration {
    retry_after.clamp(base, base * 2)
}

fn calculate_retry_delay(
    duration: Duration,
    err: &WebhookClientError,
    retry_after: Option<DateTime<Utc>>,
) -> Duration {
    let duration = match err {
        WebhookClientError::TimedOut
        | WebhookClientError::FailureStatus(StatusCode::TOO_MANY_REQUESTS) => {
            std::cmp::max(duration, Duration::from_secs(OVERLOAD_PENALTY_SECS))
        }
        _ => duration,
    };

    let duration = if let Some(retry_after) = retry_after {
        let retry_after = (retry_after - Utc::now())
            .to_std()
            .unwrap_or(Duration::from_secs(0));
        limit_retry_delay(duration, retry_after)
    } else {
        duration
    };

    // Apply jitter with a maximum variation of JITTER_DELTA
    rand::random_range(duration.mul_f32(1.0 - JITTER_DELTA)..=duration.mul_f32(1.0 + JITTER_DELTA))
}

#[tracing::instrument(skip_all, fields(response_code))]
async fn handle_failed_dispatch(
    WorkerContext {
        db,
        cache,
        op_webhook_sender,
        cfg,
        queue_tx,
        ..
    }: &WorkerContext<'_>,
    DispatchContext {
        org_id,
        app_id,
        app_uid,
        msg_uid,
        endp,
        msg_task,
        ..
    }: DispatchContext<'_>,
    FailedDispatch {
        mut attempt,
        err,
        retry_after,
    }: FailedDispatch,
) -> Result<()> {
    attempt.ended_at = Set(Some(Utc::now().into()));

    tracing::Span::current().record("response_code", attempt.response_status_code.try_as_ref());
    tracing::info!("Webhook failure.");

    let retry_schedule = &cfg.retry_schedule;

    let attempt_count = msg_task.attempt_count as usize;
    if msg_task.trigger_type == MessageAttemptTriggerType::Manual {
        tracing::debug!("Manual retry failed");
        attempt.next_attempt = Set(None);
        attempt.insert(*db).await?;
        Ok(())
    } else if attempt_count < retry_schedule.len() {
        let retry_delay = calculate_retry_delay(retry_schedule[attempt_count], &err, retry_after);
        let next_attempt_time =
            Utc::now() + TimeDelta::from_std(retry_delay).expect("Error parsing duration");

        attempt.next_attempt = Set(Some(next_attempt_time.into()));
        let attempt = attempt.insert(*db).await?;

        tracing::debug!(
            retry_delay = retry_delay.as_secs(),
            "Worker failure retrying for attempt {}: {} {} {}",
            attempt_count,
            err,
            &attempt.id,
            &endp.id
        );

        if attempt_count == (OP_WEBHOOKS_SEND_FAILING_EVENT_AFTER - 1) {
            if let Err(e) = op_webhook_sender
                .send_operational_webhook(
                    org_id,
                    OperationalWebhook::MessageAttemptFailing(MessageAttemptEvent {
                        app_id: app_id.clone(),
                        app_uid: app_uid.cloned(),
                        endpoint_id: msg_task.endpoint_id.clone(),
                        msg_id: msg_task.msg_id.clone(),
                        msg_event_id: msg_uid.cloned(),
                        last_attempt: attempt.into(),
                    }),
                )
                .await
            {
                tracing::error!(
                    "Failed sending MessageAttemptFailing Operational Webhook: {}",
                    e
                );
            }
        }
        queue_tx
            .send(
                &QueueTask::MessageV1(MessageTask {
                    attempt_count: msg_task.attempt_count + 1,
                    ..msg_task.clone()
                }),
                Some(retry_delay),
            )
            .await?;

        Ok(())
    } else {
        attempt.next_attempt = Set(None);
        let attempt = attempt.insert(*db).await?;

        tracing::debug!(
            "Worker failure attempts exhausted: {} {} {}",
            err,
            &attempt.id,
            &endp.id
        );

        // Send common operational webhook
        op_webhook_sender
            .send_operational_webhook(
                org_id,
                OperationalWebhook::MessageAttemptExhausted(MessageAttemptEvent {
                    app_id: app_id.clone(),
                    app_uid: app_uid.cloned(),
                    endpoint_id: msg_task.endpoint_id.clone(),
                    msg_id: msg_task.msg_id.clone(),
                    msg_event_id: msg_uid.cloned(),
                    last_attempt: attempt.into(),
                }),
            )
            .await?;

        match process_endpoint_failure(
            cache,
            app_id,
            org_id,
            endp,
            cfg.endpoint_failure_disable_after,
        )
        .await?
        {
            None => Ok(()),

            Some(EndpointDisableInfo { first_failure_at }) => {
                let endp = endpoint::Entity::secure_find_by_id(
                    msg_task.app_id.clone(),
                    msg_task.endpoint_id.clone(),
                )
                .one(*db)
                .await?
                .ok_or_else(|| {
                    Error::generic(format_args!(
                        "Endpoint not found {app_id} {}",
                        msg_task.endpoint_id
                    ))
                })?;

                let endp = endpoint::ActiveModel {
                    disabled: Set(true),
                    first_failure_at: Set(Some(first_failure_at.into())),
                    ..endp.into()
                };
                let _endp = endp.update(*db).await?;

                // Send operational webhooks
                op_webhook_sender
                    .send_operational_webhook(
                        org_id,
                        OperationalWebhook::EndpointDisabled(EndpointDisabledEventData {
                            app_id: app_id.clone(),
                            app_uid: app_uid.cloned(),
                            endpoint_id: msg_task.endpoint_id.clone(),
                            // TODO:
                            endpoint_uid: None,
                            fail_since: first_failure_at,
                        }),
                    )
                    .await
            }
        }
    }
}

#[derive(Clone)]
struct DispatchContext<'a> {
    msg_task: &'a MessageTask,
    payload: &'a str,
    endp: &'a CreateMessageEndpoint,
    org_id: &'a OrganizationId,
    app_id: &'a ApplicationId,
    app_uid: Option<&'a ApplicationUid>,
    msg_uid: Option<&'a MessageUid>,
    // Like 'attempt_number' from the task, but adjusted to -1 for `MessageAttemptTriggerType::Manual`.
    db_attempt_number: i16,
}

/// Dispatches one webhook
#[tracing::instrument(
    skip_all,
    level = "error",
    fields(
        endp_id = msg_task.endpoint_id.0.as_str(),
    )
)]
async fn dispatch_message_task(
    worker_context: &WorkerContext<'_>,
    msg: &message::Model,
    app: &CreateMessageApp,
    msg_task: MessageTask,
    payload: &str,
    endp: CreateMessageEndpoint,
    status: MessageStatus,
) -> Result<()> {
    let WorkerContext { webhook_client, .. } = worker_context;

    tracing::trace!("Dispatch start");

    if (status != MessageStatus::Pending && status != MessageStatus::Sending)
        && (msg_task.trigger_type != MessageAttemptTriggerType::Manual)
    {
        // TODO: it happens when this message destination is "resent". This leads to 2 queue tasks with the same message destination
        tracing::debug!(
            id = msg_task.msg_id.0,
            "MessageDestination is not pending (it's {:?}).",
            status,
        );
        return Ok(());
    }

    let db_attempt_number = match msg_task.trigger_type {
        MessageAttemptTriggerType::Manual => -1,
        MessageAttemptTriggerType::Scheduled => msg_task.attempt_count as _,
    };

    let dispatch_context = DispatchContext {
        msg_task: &msg_task,
        payload,
        endp: &endp,
        org_id: &app.org_id,
        app_id: &app.id,
        app_uid: app.uid.as_ref(),
        msg_uid: msg.uid.as_ref(),
        db_attempt_number,
    };

    let dispatch = prepare_dispatch(worker_context, dispatch_context.clone()).await?;
    let completed = match dispatch {
        IncompleteDispatch::Pending(pending) => {
            make_http_call(dispatch_context.clone(), pending, webhook_client).await?
        }
        IncompleteDispatch::Failed(failed) => CompletedDispatch::Failed(failed),
    };

    match completed {
        CompletedDispatch::Successful(success) => {
            handle_successful_dispatch(worker_context, dispatch_context, success).await
        }
        CompletedDispatch::Failed(failed) => {
            handle_failed_dispatch(worker_context, dispatch_context, failed).await
        }
    }
}

fn bytes_to_string(bytes: bytes::Bytes) -> String {
    match std::str::from_utf8(&bytes) {
        // PostgreSQL text cannot store NUL, even in valid UTF-8.
        Ok(v) if !v.contains('\0') => v.to_owned(),
        _ => STANDARD.encode(&bytes),
    }
}

/// Manages preparation and execution of a QueueTask type
#[tracing::instrument(
    skip_all,
    level = "error",
    fields(msg_id, app_id, org_id, instance_id, task_type = queue_task.task_type())
)]
async fn process_queue_task(
    worker_context: WorkerContext<'_>,
    queue_task: QueueTask,
) -> Result<()> {
    process_queue_task_inner(worker_context, queue_task)
        .await
        .map_err(|e| {
            tracing::error!("{e}");
            e
        })
}

/// Manages preparation and execution of a QueueTask type
async fn process_queue_task_inner(
    worker_context: WorkerContext<'_>,
    queue_task: QueueTask,
) -> Result<()> {
    let WorkerContext { db, cache, .. }: WorkerContext<'_> = worker_context;
    let span = tracing::Span::current();

    let (mut msg, msg_content, force_endpoint, trigger_type, attempt_count, status) =
        match queue_task {
            QueueTask::HealthCheck => return Ok(()),
            QueueTask::MessageV1(task) => {
                let (msg, msg_content) = message::Entity::find_by_id(task.msg_id.clone())
                    .find_also_related(messagecontent::Entity)
                    .one(db)
                    .await?
                    .ok_or_else(|| {
                        Error::generic(format_args!(
                            "Unexpected: message doesn't exist {}",
                            task.msg_id
                        ))
                    })?;

                let latest_attempt = messageattempt::Entity::secure_find_by_msg(msg.id.clone())
                    .filter(messageattempt::Column::EndpId.eq(task.endpoint_id.clone()))
                    .order_by_desc(messageattempt::Column::Id)
                    .one(db)
                    .await?;

                let status = match latest_attempt {
                    Some(attempt) => {
                        match attempt.next_attempt {
                            Some(_) => MessageStatus::Sending,
                            // If here then we're processing old tasks from before
                            // messagedest was removed, so we'll need to query messagedestination
                            None if attempt.msg_dest_id.is_some() => {
                                messagedestination::Entity::secure_find_by_msg(task.msg_id.clone())
                                    .filter(
                                        messagedestination::Column::EndpId
                                            .eq(task.endpoint_id.clone()),
                                    )
                                    .one(db)
                                    .await?
                                    .ok_or_else(|| {
                                        Error::generic(format!(
                                            "MessageDestination not found for message {}",
                                            task.msg_id
                                        ))
                                    })?
                                    .status
                            }
                            None => MessageStatus::Fail,
                        }
                    }
                    None => MessageStatus::Sending,
                };

                (
                    msg,
                    msg_content,
                    Some(task.endpoint_id),
                    task.trigger_type,
                    task.attempt_count,
                    status,
                )
            }
            QueueTask::MessageBatch(task) => {
                let (msg, msg_content) = message::Entity::find_by_id(task.msg_id.clone())
                    .find_also_related(messagecontent::Entity)
                    .one(db)
                    .await?
                    .ok_or_else(|| {
                        Error::generic(format_args!(
                            "Unexpected: message doesn't exist {}",
                            task.msg_id
                        ))
                    })?;
                (
                    msg,
                    msg_content,
                    task.force_endpoint,
                    task.trigger_type,
                    0,
                    MessageStatus::Sending,
                )
            }
        };

    span.record("msg_id", &msg.id.0);
    span.record("app_id", &msg.app_id.0);
    span.record("org_id", &msg.org_id.0);

    let payload = msg_content
        .and_then(|m| String::from_utf8(m.payload).ok())
        .or_else(|| {
            msg.legacy_payload
                .take()
                .and_then(|m| serde_json::to_string(&m).ok())
        });

    let Some(payload) = payload else {
        tracing::warn!("Message payload is NULL; payload has most likely expired");
        return Ok(());
    };

    let Some(create_message_app) = CreateMessageApp::layered_fetch(
        cache,
        db,
        None,
        msg.org_id.clone(),
        msg.app_id.clone(),
        Duration::from_secs(30),
    )
    .await?
    else {
        tracing::info!("Application doesn't exist: {}", &msg.app_id);
        return Ok(());
    };

    let endpoints: Vec<CreateMessageEndpoint> = create_message_app
        .filtered_endpoints(trigger_type, &msg.event_type, msg.channels.as_ref())
        .iter()
        .filter(|endpoint| match force_endpoint.as_ref() {
            Some(endp_id) => endp_id == &endpoint.id,
            None => true,
        })
        .cloned()
        .collect();

    let futures = endpoints.into_iter().map(|endpoint| {
        let task = MessageTask {
            msg_id: msg.id.clone(),
            app_id: create_message_app.id.clone(),
            endpoint_id: endpoint.id.clone(),
            attempt_count,
            trigger_type,
        };

        dispatch_message_task(
            &worker_context,
            &msg,
            &create_message_app,
            task,
            &payload,
            endpoint,
            status,
        )
    });

    let join = future::join_all(futures).await;

    let errs: Vec<_> = join.iter().filter(|x| x.is_err()).collect();
    if !errs.is_empty() {
        return Err(Error::generic(format_args!(
            "Some dispatches failed unexpectedly: {errs:?}",
        )));
    }

    Ok(())
}

pub static LAST_QUEUE_POLL: LazyLock<AtomicU64> = LazyLock::new(|| get_unix_timestamp().into());

async fn update_last_poll_time() {
    LAST_QUEUE_POLL.swap(get_unix_timestamp(), Ordering::Relaxed);
}

struct WorkerConcurrencyGuard {
    num_workers: Arc<AtomicUsize>,
}

impl Drop for WorkerConcurrencyGuard {
    fn drop(&mut self) {
        self.num_workers.fetch_sub(1, Ordering::Release);
    }
}

#[derive(Clone)]
struct WorkerConcurrencyLimiter {
    num_workers: Arc<AtomicUsize>,
    limit: Option<NonZeroU16>,
}

impl WorkerConcurrencyLimiter {
    fn new(task_limit: u16) -> Self {
        let limit = if let Some(limit) = NonZeroU16::new(task_limit) {
            tracing::info!("Worker concurrent task limit: {}", task_limit);
            Some(limit)
        } else {
            tracing::info!("Worker concurrent task limit: unlimited");
            None
        };
        Self {
            num_workers: Arc::new(AtomicUsize::new(0)),
            limit,
        }
    }

    fn has_capacity(&self) -> bool {
        if let Some(limit) = self.limit {
            // this is intentionally racy; we're allowed to burst above
            // num_workers
            let current = self.num_workers.load(Ordering::Acquire);
            current < (limit.get() as usize)
        } else {
            true
        }
    }

    fn start(&self) -> WorkerConcurrencyGuard {
        self.num_workers.fetch_add(1, Ordering::Release);
        WorkerConcurrencyGuard {
            num_workers: Arc::clone(&self.num_workers),
        }
    }

    async fn wait_for_shutdown(self) {
        let mut timer = tokio::time::interval(Duration::from_millis(500));
        loop {
            timer.tick().await;
            let num_workers = self.count();
            if num_workers > 0 {
                tracing::info!(
                    "{} active workers, waiting to shut down worker.",
                    num_workers
                );
            } else {
                tracing::info!("No active workers, shutting down worker.");
                return;
            }
        }
    }

    fn count(&self) -> usize {
        self.num_workers.load(Ordering::Relaxed)
    }
}

/// Listens on the message queue for new tasks
#[allow(clippy::too_many_arguments)]
pub async fn queue_handler(
    cfg: &Configuration,
    cache: Cache,
    db: DatabaseConnection,
    queue_tx: TaskQueueProducer,
    mut queue_rx: TaskQueueConsumer,
    op_webhook_sender: OperationalWebhookSender,
) -> Result<()> {
    let recv_deadline = Duration::from_secs(cfg.queue_max_poll_secs.into());

    let workers = WorkerConcurrencyLimiter::new(cfg.worker_max_tasks);

    let webhook_client = WebhookClient::new(
        cfg.whitelist_subnets.clone(),
        cfg.whitelist_names.clone(),
        cfg.dangerous_disable_tls_verification,
        cfg.proxy_config.as_ref(),
    );

    tokio::spawn({
        let workers = workers.clone();
        async move {
            let mut interval = tokio::time::interval(Duration::from_millis(500));
            loop {
                interval.tick().await;
                let num_workers = workers.count();
                if num_workers > 0 {
                    tracing::info!("{} active workers", num_workers);
                }
            }
        }
        .instrument(tracing::error_span!(
            "worker_monitor",
            instance_id = tracing::field::Empty
        ))
    });

    loop {
        if crate::is_shutting_down() {
            workers.wait_for_shutdown().await;
            break;
        }

        if !workers.has_capacity() {
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };

        match queue_rx.receive_all(recv_deadline).await {
            Ok(batch) => {
                for delivery in batch {
                    let cfg = cfg.clone();
                    let cache = cache.clone();
                    let db = db.clone();
                    let queue_tx = queue_tx.clone();
                    let queue_task = delivery.task.clone();
                    let op_webhook_sender = op_webhook_sender.clone();
                    let webhook_client = webhook_client.clone();

                    let guard = workers.start();

                    tokio::spawn(async move {
                        let worker_context = WorkerContext {
                            cfg: &cfg,
                            db: &db,
                            cache: &cache,
                            op_webhook_sender: &op_webhook_sender,
                            queue_tx: &queue_tx,
                            webhook_client: &webhook_client,
                        };

                        let queue_task =
                            Arc::try_unwrap(queue_task).unwrap_or_else(|arc| (*arc).clone());
                        if process_queue_task(worker_context, queue_task)
                            .await
                            .is_err()
                        {
                            if let Err(err) = delivery.nack().await {
                                tracing::error!(
                                    "Error sending 'nack' to Redis after task execution error: {}",
                                    err
                                );
                            }
                        } else if let Err(err) = delivery.ack().await {
                            tracing::error!(
                                "Error sending 'ack' to Redis after successful task execution: {}",
                                err
                            );
                        }

                        drop(guard); // make sure the guard is moved into the spawned task
                    });
                }
            }
            Err(err) => {
                tracing::error!("Error receiving task: {:?}", err);
                sleep(tokio::time::Duration::from_millis(10)).await;
            }
        }

        update_last_poll_time().await;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, sync::Arc, time::Duration};

    use assert_matches::assert_matches;
    use base64::{Engine, engine::general_purpose::STANDARD};
    use bytes::Bytes;
    use chrono::{DateTime, TimeDelta, Utc};
    use ed25519_compact::Signature;
    use http::HeaderMap;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

    use super::{
        CasePreservingHeaderMap, CompletedDispatch, DispatchContext, JITTER_DELTA,
        OVERLOAD_PENALTY_SECS, PendingDispatch, SVIX_SIGNATURE, bytes_to_string,
        calculate_retry_delay, generate_msg_headers, make_http_call, retry_after, sign_msg,
    };
    use crate::{
        core::{
            cryptography::{AsymmetricKey, Encryption},
            message_app::CreateMessageEndpoint,
            types::{
                ApplicationId, BaseId, EndpointHeaders, EndpointId, EndpointSecret,
                EndpointSecretInternal, MessageAttemptTriggerType, MessageId, OrganizationId,
            },
            webhook_http_client::WebhookClient,
        },
        db::models::endpoint,
        queue::MessageTask,
    };

    // [`generate_msg_headers`] tests
    const TIMESTAMP: i64 = 1;
    const WHITELABEL_HEADERS: bool = false;
    const BODY: &str = "{\"test\": \"body\"}";
    const ENDPOINT_SIGNING_KEYS: &[&EndpointSecretInternal] = &[];
    const ENDPOINT_URL: &str = "http://localhost:8071";

    /// Utility function that returns the default set of headers before configurable header are
    /// accounted for
    fn mock_headers() -> (CasePreservingHeaderMap, MessageId) {
        let id = MessageId::new(None, None);

        let signatures = sign_msg(
            &Encryption::new_noop(),
            TIMESTAMP,
            BODY,
            &id,
            ENDPOINT_SIGNING_KEYS,
        );

        (
            generate_msg_headers(
                TIMESTAMP,
                &id,
                signatures,
                WHITELABEL_HEADERS,
                None,
                ENDPOINT_URL,
            )
            .unwrap(),
            id,
        )
    }

    #[test]
    fn test_generate_msg_headers() {
        // The headers to be given to [`generate_msg_headers`]
        let mut headers = HashMap::new();
        headers.insert("test_key".to_owned(), "value".to_owned());

        // The invalid key should be skipped over so it is not included in the expected
        let (mut expected, id) = mock_headers();
        expected
            .try_insert("test_key".to_owned(), "value".parse().unwrap())
            .unwrap();

        let signatures = sign_msg(
            &Encryption::new_noop(),
            TIMESTAMP,
            BODY,
            &id,
            ENDPOINT_SIGNING_KEYS,
        );

        let actual = generate_msg_headers(
            TIMESTAMP,
            &id,
            signatures,
            WHITELABEL_HEADERS,
            Some(&EndpointHeaders(headers)),
            ENDPOINT_URL,
        )
        .unwrap();

        assert_eq!(expected, actual);
    }

    // Tests endpoint signing keys -- expected values are fetched from the Svix documentation for a
    // direct comparison to the current implementation.
    #[test]
    fn test_generate_msg_headers_with_signing_key() {
        let test_timestamp = 1614265330;
        let test_body = "{\"test\": 2432232314}";
        let test_key = EndpointSecretInternal::from_endpoint_secret(
            EndpointSecret::Symmetric(STANDARD.decode("MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw").unwrap()),
            &Encryption::new_noop(),
        )
        .unwrap();
        let test_message_id = MessageId("msg_p5jXN8AQM9LWM0D4loKWxJek".to_owned());

        let expected_signature_str = "v1,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=";

        let signatures = sign_msg(
            &Encryption::new_noop(),
            test_timestamp,
            test_body,
            &test_message_id,
            &[&test_key],
        );

        let actual = generate_msg_headers(
            test_timestamp,
            &test_message_id,
            signatures,
            WHITELABEL_HEADERS,
            None,
            ENDPOINT_URL,
        )
        .unwrap();

        assert_eq!(actual[&SVIX_SIGNATURE], expected_signature_str);
    }

    // Tests asymmetric signing keys
    #[test]
    fn test_asymmetric_key_signing() {
        let timestamp = 1614265330;
        let body = "{\"test\": 2432232314}";
        let asym_key = AsymmetricKey::from_base64("6Xb/dCcHpPea21PS1N9VY/NZW723CEc77N4rJCubMbfVKIDij2HKpMKkioLlX0dRqSKJp4AJ6p9lMicMFs6Kvg==").unwrap();
        let test_key = EndpointSecretInternal::from_endpoint_secret(
            EndpointSecret::Asymmetric(asym_key.clone()),
            &Encryption::new_noop(),
        )
        .unwrap();
        let msg_id = MessageId("msg_p5jXN8AQM9LWM0D4loKWxJek".to_owned());

        let signatures = sign_msg(
            &Encryption::new_noop(),
            timestamp,
            body,
            &msg_id,
            &[&test_key],
        );

        let to_sign = format!("{msg_id}.{timestamp}.{body}");
        assert!(signatures.starts_with("v1a,"));
        let sig: Signature = Signature::from_slice(
            STANDARD
                .decode(&signatures["v1a,".len()..])
                .unwrap()
                .as_slice(),
        )
        .unwrap();
        asym_key.0.pk.verify(to_sign.as_bytes(), &sig).unwrap();
        assert_eq!(
            signatures,
            "v1a,hnO3f9T8Ytu9HwrXslvumlUpqtNVqkhqw/enGzPCXe5BdqzCInXqYXFymVJaA7AZdpXwVLPo3mNl8EM+m7TBAg=="
        );
    }

    #[test]
    fn test_bytes_to_string() {
        let b = Bytes::from_static(b"Hello, world.");
        assert_eq!(bytes_to_string(b), "Hello, world.");
    }

    #[test]
    fn test_bytes_to_string_encodes_embedded_nul() {
        let body = b"not\0found";
        assert_eq!(
            bytes_to_string(Bytes::from_static(body)),
            STANDARD.encode(body)
        );
    }

    #[test]
    fn test_bytes_to_string_encodes_invalid_utf8() {
        assert_eq!(bytes_to_string(Bytes::from_static(b"\xff")), "/w==");
    }

    #[test]
    fn test_retry_after() {
        let mut headers = HeaderMap::new();

        let now: DateTime<Utc> = DateTime::parse_from_rfc3339("2025-10-20T07:00:00Z")
            .unwrap()
            .with_timezone(&Utc);

        // valid absolute timestamp (RFC 2822)
        headers.insert(
            "retry-after",
            "Wed, 22 Oct 2025 07:28:00 GMT".parse().unwrap(),
        );
        let result = retry_after(&headers, now).unwrap();
        assert_eq!(
            result,
            DateTime::parse_from_rfc3339("2025-10-22T07:28:00Z")
                .unwrap()
                .with_timezone(&Utc)
        );

        // invalid absolute timestamp (RFC 2822)
        headers.insert(
            "retry-after",
            "Wed, 22 Oct 2025 07:28:00 YOUR MOM".parse().unwrap(),
        );
        let result = retry_after(&headers, now);
        assert_matches!(result, None);

        // valid absolute timestamp (ISO8601 / RFC3339)
        headers.insert("retry-after", "2025-10-22T07:28:00Z".parse().unwrap());
        let result = retry_after(&headers, now).unwrap();
        assert_eq!(
            result,
            DateTime::parse_from_rfc3339("2025-10-22T07:28:00Z")
                .unwrap()
                .with_timezone(&Utc)
        );

        // past is clamped to now
        headers.insert(
            "retry-after",
            "Wed, 20 Oct 1999 07:28:00 GMT".parse().unwrap(),
        );
        let result = retry_after(&headers, now).unwrap();
        assert_eq!(
            result,
            DateTime::parse_from_rfc3339("2025-10-20T07:00:00Z")
                .unwrap()
                .with_timezone(&Utc)
        );

        // future is clamped to 7 days from now
        headers.insert(
            "retry-after",
            "Wed, 20 Oct 9999 07:28:00 GMT".parse().unwrap(),
        );
        let result = retry_after(&headers, now).unwrap();
        assert_eq!(
            result,
            DateTime::parse_from_rfc3339("2025-10-27T07:00:00Z")
                .unwrap()
                .with_timezone(&Utc)
        );

        headers.insert("retry-after", "120".parse().unwrap());
        let result = retry_after(&headers, now).unwrap();
        let expected = now + TimeDelta::seconds(120);
        assert_eq!(result, expected);

        headers.insert("retry-after", "120.1".parse().unwrap());
        let result = retry_after(&headers, now).unwrap();
        let expected = now + TimeDelta::seconds(121);
        assert_eq!(result, expected);

        headers.insert("retry-after", "120.6".parse().unwrap());
        let result = retry_after(&headers, now).unwrap();
        let expected = now + TimeDelta::seconds(121);
        assert_eq!(result, expected);

        headers.insert("retry-after", "120.0".parse().unwrap());
        let result = retry_after(&headers, now).unwrap();
        let expected = now + TimeDelta::seconds(120);
        assert_eq!(result, expected);

        // negative times are ignored
        headers.insert("retry-after", "-120.0".parse().unwrap());
        let result = retry_after(&headers, now);
        assert_matches!(result, None);

        // huge times are clamped to 7 days from now
        headers.insert("retry-after", "9223372036854776".parse().unwrap());
        let result = retry_after(&headers, now).unwrap();
        let expected = now + TimeDelta::days(7);
        assert_eq!(result, expected);

        // yeah, that includes exponential notation
        headers.insert("retry-after", "1e999".parse().unwrap());
        let result = retry_after(&headers, now).unwrap();
        let expected = now + TimeDelta::days(7);
        assert_eq!(result, expected);

        // sure we just ignore total garbage
        headers.clear();
        headers.insert("retry-after", "invalid".parse().unwrap());
        assert_matches!(retry_after(&headers, now), None);

        // and we handle no header at all, obvs
        headers.clear();
        assert_matches!(retry_after(&headers, now), None);
    }

    /// Returns the delay before the next attempt when an endpoint with a scheduled delay of 5
    /// seconds answers with the given response.
    async fn retry_delay_for(response: ResponseTemplate) -> Duration {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(response)
            .mount(&server)
            .await;

        let app_id = ApplicationId::new(None, None);
        let now: DateTime<Utc> = Utc::now();
        let endp: CreateMessageEndpoint = endpoint::Model {
            id: EndpointId::new(None, None),
            created_at: now.into(),
            updated_at: now.into(),
            app_id: app_id.clone(),
            description: String::new(),
            rate_limit: None,
            url: server.uri(),
            version: 1,
            disabled: false,
            first_failure_at: None,
            key: EndpointSecretInternal::generate_symmetric(&Encryption::new_noop()).unwrap(),
            event_types_ids: None,
            uid: None,
            old_keys: None,
            deleted: false,
            channels: None,
            headers: None,
        }
        .try_into()
        .unwrap();
        let org_id = OrganizationId::new(None, None);
        let msg_task = MessageTask {
            msg_id: MessageId::new(None, None),
            app_id: app_id.clone(),
            endpoint_id: endp.id.clone(),
            trigger_type: MessageAttemptTriggerType::Scheduled,
            attempt_count: 0,
        };

        let localhost = Arc::new(vec!["127.0.0.1/32".parse().unwrap()]);
        let completed = make_http_call(
            DispatchContext {
                msg_task: &msg_task,
                payload: "{}",
                endp: &endp,
                org_id: &org_id,
                app_id: &app_id,
                app_uid: None,
                msg_uid: None,
                db_attempt_number: 0,
            },
            PendingDispatch {
                method: http::Method::POST,
                url: endp.url.clone(),
                headers: CasePreservingHeaderMap::new(),
                payload: "{}".to_owned(),
                request_timeout: Duration::from_secs(1),
                created_at: now,
            },
            &WebhookClient::new(Some(localhost), None, false, None),
        )
        .await
        .unwrap();

        match completed {
            CompletedDispatch::Failed(failed) => {
                calculate_retry_delay(Duration::from_secs(5), &failed.err, failed.retry_after)
            }
            CompletedDispatch::Successful(_) => panic!("expected a failed dispatch"),
        }
    }

    #[tokio::test]
    async fn test_retry_delay_overload_penalty() {
        let with_jitter = |secs| {
            let delay = Duration::from_secs(secs);
            delay.mul_f32(1.0 - JITTER_DELTA)..=delay.mul_f32(1.0 + JITTER_DELTA)
        };

        let delay = retry_delay_for(ResponseTemplate::new(500)).await;
        assert!(with_jitter(5).contains(&delay), "500: {delay:?}");

        let timed_out = ResponseTemplate::new(200).set_delay(Duration::from_secs(3));
        let delay = retry_delay_for(timed_out).await;
        assert!(
            with_jitter(OVERLOAD_PENALTY_SECS).contains(&delay),
            "timeout: {delay:?}"
        );

        let delay = retry_delay_for(ResponseTemplate::new(429)).await;
        assert!(
            with_jitter(OVERLOAD_PENALTY_SECS).contains(&delay),
            "429: {delay:?}"
        );
    }

    #[tokio::test]
    async fn test_retry_delay_too_many_requests_with_retry_after() {
        let response = ResponseTemplate::new(429).insert_header("retry-after", "120");
        let delay = retry_delay_for(response).await;
        // Slightly less than 120 seconds are left by the time the delay is calculated
        assert!(delay > Duration::from_secs(95), "{delay:?}");
        assert!(delay <= Duration::from_secs(144), "{delay:?}");
    }
}
