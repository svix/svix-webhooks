// SPDX-FileCopyrightText: © 2022 Svix Authors
// SPDX-License-Identifier: MIT

//! Webhook verification, built on the [Standard Webhooks] library.
//!
//! [Standard Webhooks]: https://github.com/standard-webhooks/standard-webhooks

use base64::{engine::general_purpose::STANDARD as BASE64_STANDARD, Engine};
use http::{HeaderMap, HeaderName};
use standardwebhooks::{
    WebhookError as StdWebhookError, HEADER_WEBHOOK_ID, HEADER_WEBHOOK_SIGNATURE,
    HEADER_WEBHOOK_TIMESTAMP,
};

#[derive(thiserror::Error, Debug)]
pub enum WebhookError {
    #[error("failed to parse timestamp")]
    InvalidTimestamp,

    #[error("invalid secret")]
    InvalidSecret(#[from] base64::DecodeError),

    #[error("secret may not be blank")]
    EmptySecret,

    #[error("invalid header {0}")]
    InvalidHeader(&'static str),

    #[error("signature timestamp too old")]
    TimestampTooOldError,

    #[error("signature timestamp too far in future")]
    FutureTimestampError,

    #[error("missing header {0}")]
    MissingHeader(&'static str),

    #[error("signature invalid")]
    InvalidSignature,

    #[error("payload invalid")]
    InvalidPayload,
}

impl From<StdWebhookError> for WebhookError {
    fn from(err: StdWebhookError) -> Self {
        match err {
            StdWebhookError::InvalidTimestamp => Self::InvalidTimestamp,
            // Secrets are decoded here (with our own `base64` version, which is
            // part of our public API) and passed on as raw bytes, so this is
            // never returned in practice.
            StdWebhookError::InvalidSecret(_) => {
                Self::InvalidSecret(base64::DecodeError::InvalidPadding)
            }
            StdWebhookError::EmptySecret => Self::EmptySecret,
            StdWebhookError::InvalidHeader(name) => Self::InvalidHeader(name),
            StdWebhookError::TimestampTooOldError => Self::TimestampTooOldError,
            StdWebhookError::FutureTimestampError => Self::FutureTimestampError,
            StdWebhookError::MissingHeader(name) => Self::MissingHeader(name),
            StdWebhookError::InvalidSignature => Self::InvalidSignature,
            StdWebhookError::InvalidPayload => Self::InvalidPayload,
        }
    }
}

pub struct Webhook {
    inner: standardwebhooks::Webhook,
}

impl std::fmt::Debug for Webhook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Webhook {{ key: [redacted] }}")
    }
}

const PREFIX: &str = "whsec_";
const SVIX_MSG_ID_KEY: &str = "svix-id";
const SVIX_MSG_SIGNATURE_KEY: &str = "svix-signature";
const SVIX_MSG_TIMESTAMP_KEY: &str = "svix-timestamp";
const UNBRANDED_MSG_ID_KEY: &str = HEADER_WEBHOOK_ID;
const UNBRANDED_MSG_SIGNATURE_KEY: &str = HEADER_WEBHOOK_SIGNATURE;
const UNBRANDED_MSG_TIMESTAMP_KEY: &str = HEADER_WEBHOOK_TIMESTAMP;
#[cfg(test)]
const TOLERANCE_IN_SECONDS: u64 = 5 * 60;

impl Webhook {
    pub fn new(secret: &str) -> Result<Self, WebhookError> {
        let secret = secret.strip_prefix(PREFIX).unwrap_or(secret);
        let key = BASE64_STANDARD.decode(secret)?;
        Self::from_bytes(key)
    }

    pub fn from_bytes(secret: Vec<u8>) -> Result<Self, WebhookError> {
        Ok(Webhook {
            inner: standardwebhooks::Webhook::from_bytes(secret)?,
        })
    }

    pub fn verify(&self, payload: &[u8], headers: &HeaderMap) -> Result<(), WebhookError> {
        Ok(self
            .inner
            .verify(payload, &Self::standard_headers(headers))?)
    }

    pub fn verify_ignoring_timestamp(
        &self,
        payload: &[u8],
        headers: &HeaderMap,
    ) -> Result<(), WebhookError> {
        let headers = Self::standard_headers(headers);
        // Verifying "as of" the message's own timestamp disables the tolerance
        // check. If the header is missing or malformed, any `now` will do: the
        // library reports that error before looking at the time.
        let now = headers
            .get(HEADER_WEBHOOK_TIMESTAMP)
            .and_then(|ts| ts.to_str().ok())
            .and_then(|ts| ts.parse::<i64>().ok())
            .unwrap_or_default();
        Ok(self.inner.verify_with_timestamp(payload, &headers, now)?)
    }

    pub fn sign(
        &self,
        msg_id: &str,
        timestamp: i64,
        payload: &[u8],
    ) -> Result<String, WebhookError> {
        Ok(self.inner.sign(msg_id, timestamp, payload)?)
    }

    /// Returns the signature headers under their unbranded `webhook-*` names,
    /// preferring the `svix-*` header for each one when present.
    fn standard_headers(headers: &HeaderMap) -> HeaderMap {
        let mut out = HeaderMap::with_capacity(3);
        for (svix_hdr, unbranded_hdr) in [
            (SVIX_MSG_ID_KEY, UNBRANDED_MSG_ID_KEY),
            (SVIX_MSG_SIGNATURE_KEY, UNBRANDED_MSG_SIGNATURE_KEY),
            (SVIX_MSG_TIMESTAMP_KEY, UNBRANDED_MSG_TIMESTAMP_KEY),
        ] {
            if let Some(value) = headers.get(svix_hdr).or_else(|| headers.get(unbranded_hdr)) {
                out.insert(HeaderName::from_static(unbranded_hdr), value.clone());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use http::HeaderMap;

    use super::{
        Webhook, SVIX_MSG_ID_KEY, SVIX_MSG_SIGNATURE_KEY, SVIX_MSG_TIMESTAMP_KEY,
        UNBRANDED_MSG_ID_KEY, UNBRANDED_MSG_SIGNATURE_KEY, UNBRANDED_MSG_TIMESTAMP_KEY,
    };

    fn now() -> i64 {
        std::time::UNIX_EPOCH.elapsed().unwrap().as_secs() as _
    }

    fn get_svix_headers(msg_id: &str, signature: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(SVIX_MSG_ID_KEY, msg_id.parse().unwrap());
        headers.insert(SVIX_MSG_SIGNATURE_KEY, signature.parse().unwrap());
        headers.insert(SVIX_MSG_TIMESTAMP_KEY, now().to_string().parse().unwrap());
        headers
    }

    fn get_unbranded_headers(msg_id: &str, signature: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(UNBRANDED_MSG_ID_KEY, msg_id.parse().unwrap());
        headers.insert(UNBRANDED_MSG_SIGNATURE_KEY, signature.parse().unwrap());
        headers.insert(
            UNBRANDED_MSG_TIMESTAMP_KEY,
            now().to_string().parse().unwrap(),
        );
        headers
    }

    #[test]
    fn test_sign() {
        let wh = Webhook::new("whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD").unwrap();
        assert_eq!(
            "v1,tZ1I4/hDygAJgO5TYxiSd6Sd0kDW6hPenDe+bTa3Kkw=".to_owned(),
            wh.sign(
                "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk",
                1649367553,
                br#"{"email":"test@example.com","username":"test_user"}"#
            )
            .unwrap()
        );
    }

    #[test]
    fn test_verify() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        let signature = wh.sign(msg_id, now(), payload).unwrap();
        for headers in [
            get_svix_headers(msg_id, &signature),
            get_unbranded_headers(msg_id, &signature),
        ] {
            wh.verify(payload, &headers).unwrap();
        }
    }

    #[test]
    fn test_no_verify() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        let signature = "v1,R3PTzyfHASBKHH98a7yexTwaJ4yNIcGhFQc1yuN+BPU=".to_owned();
        for headers in [
            get_svix_headers(msg_id, &signature),
            get_unbranded_headers(msg_id, &signature),
        ] {
            assert!(wh.verify(payload, &headers).is_err());
        }
    }

    #[test]
    fn test_verify_partial_signature() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        let signature = wh.sign(msg_id, now(), payload).unwrap();

        // Just `v1,`
        for mut headers in [
            get_svix_headers(msg_id, &signature),
            get_unbranded_headers(msg_id, &signature),
        ] {
            let partial = format!(
                "{},",
                signature.split(',').collect::<Vec<&str>>().first().unwrap()
            );
            headers.insert(SVIX_MSG_SIGNATURE_KEY, partial.parse().unwrap());
            headers.insert(UNBRANDED_MSG_SIGNATURE_KEY, partial.parse().unwrap());
            assert!(wh.verify(payload, &headers).is_err());
        }

        // Non-empty but still partial signature (first few bytes)
        for mut headers in [
            get_svix_headers(msg_id, &signature),
            get_unbranded_headers(msg_id, &signature),
        ] {
            let partial = &signature[0..8];
            headers.insert(SVIX_MSG_SIGNATURE_KEY, partial.parse().unwrap());
            headers.insert(UNBRANDED_MSG_SIGNATURE_KEY, partial.parse().unwrap());
            assert!(wh.verify(payload, &headers).is_err());
        }
    }

    #[test]
    fn test_verify_incorrect_timestamp() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        // Checks that timestamps that are in the future or too old are rejected
        // by `verify` but okay for `verify_ignoring_timestamp`.
        for ts in [
            now() - (super::TOLERANCE_IN_SECONDS as i64 + 1),
            now() + (super::TOLERANCE_IN_SECONDS as i64 + 1),
        ] {
            let signature = wh.sign(msg_id, ts, payload).unwrap();
            let mut headers = get_svix_headers(msg_id, &signature);
            headers.insert(
                super::SVIX_MSG_TIMESTAMP_KEY,
                ts.to_string().parse().unwrap(),
            );

            assert!(wh.verify(payload, &headers,).is_err());
            // Timestamp tolerance is not considered in this case.
            assert!(wh.verify_ignoring_timestamp(payload, &headers,).is_ok());
        }

        let ts = now();
        let signature = wh.sign(msg_id, ts, payload).unwrap();
        let mut headers = get_svix_headers(msg_id, &signature);
        headers.insert(
            super::SVIX_MSG_TIMESTAMP_KEY,
            // Timestamp mismatch!
            (ts + 1).to_string().parse().unwrap(),
        );

        // Both versions should reject the timestamp if it's not the same one
        // used to produce the signature.
        assert!(wh.verify(payload, &headers,).is_err());
        assert!(wh.verify_ignoring_timestamp(payload, &headers,).is_err());
    }

    #[test]
    fn test_verify_out_of_bounds_timestamp() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        let ts = -1;
        let signature = wh.sign(msg_id, ts, payload).unwrap();
        let mut headers = get_svix_headers(msg_id, &signature);
        headers.insert(
            super::SVIX_MSG_TIMESTAMP_KEY,
            ts.to_string().parse().unwrap(),
        );

        wh.verify(payload, &headers)
            .expect_err("negative timestamp should not be allowed");
        assert!(wh.verify_ignoring_timestamp(payload, &headers,).is_ok());
    }

    #[test]
    fn test_verify_with_multiple_signatures() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        let signature = wh.sign(msg_id, now(), payload).unwrap();

        let multi_sig = format!(
            "{} {} {} {}",
            "v1,tFtCZ5RDCPxzWQRWXWPgrCgE2frDBe9gjpbWQxnVfsQ=",
            "v1,Mm7xgUVICxZfQ3bgf0h0Dof65L/IFx+PnZvnDWPCX6Q=",
            signature,
            "v1,9DfC1c3eeOrXB6w/5dIDydLNQaEyww5KalE5jLBZucE=",
        );

        let headers = get_svix_headers(msg_id, &multi_sig);

        wh.verify(payload, &headers).unwrap();
    }

    #[test]
    fn test_no_verify_with_multiple_signatures() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        let missing_sig = format!(
            "{} {} {}",
            "v1,tFtCZ5RDCPxzWQRWXWPgrCgE2frDBe9gjpbWQxnVfsQ=",
            "v1,Mm7xgUVICxZfQ3bgf0h0Dof65L/IFx+PnZvnDWPCX6Q=",
            "v1,9DfC1c3eeOrXB6w/5dIDydLNQaEyww5KalE5jLBZucE=",
        );

        let headers = get_svix_headers(msg_id, &missing_sig);

        assert!(wh.verify(payload, &headers).is_err());
    }

    #[test]
    fn test_missing_headers() {
        let secret = "whsec_C2FVsBQIhrscChlQIMV+b5sSYspob7oD".to_owned();
        let msg_id = "msg_27UH4WbU6Z5A5EzD8u03UvzRbpk";
        let payload = br#"{"email":"test@example.com","username":"test_user"}"#;
        let wh = Webhook::new(&secret).unwrap();

        let signature = wh.sign(msg_id, now(), payload).unwrap();
        for (mut hdr_map, hdrs) in [
            (
                get_svix_headers(msg_id, &signature),
                [
                    SVIX_MSG_ID_KEY,
                    SVIX_MSG_SIGNATURE_KEY,
                    SVIX_MSG_TIMESTAMP_KEY,
                ],
            ),
            (
                get_unbranded_headers(msg_id, &signature),
                [
                    UNBRANDED_MSG_ID_KEY,
                    UNBRANDED_MSG_SIGNATURE_KEY,
                    UNBRANDED_MSG_TIMESTAMP_KEY,
                ],
            ),
        ] {
            for hdr in hdrs {
                hdr_map.remove(hdr);
                assert!(wh.verify(payload, &hdr_map).is_err());
            }
        }
    }

    #[test]
    fn test_new_rejects_empty_secret() {
        let secret = "".to_owned();
        Webhook::new(&secret).expect_err("should fail for empty secret");
        let secret = "whsec_".to_owned();
        Webhook::new(&secret).expect_err("should fail for whsec_-prefixed empty secret");
    }

    #[test]
    fn test_from_bytes_rejects_empty_secret() {
        Webhook::from_bytes(vec![]).expect_err("should fail for empty secret");
    }
}
