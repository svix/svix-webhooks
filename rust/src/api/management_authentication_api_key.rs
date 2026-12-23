// this file is @generated
use crate::{error::Result, models::*, Configuration};

#[derive(Default)]
pub struct ManagementAuthenticationApiKeyExpireOptions {
    pub idempotency_key: Option<String>,
}

#[derive(Default)]
pub struct ManagementAuthenticationApiKeyListOptions {
    /// Limit the number of returned items
    pub limit: Option<u64>,

    /// The iterator returned from a prior invocation
    pub iterator: Option<String>,

    /// The sorting order of the returned items
    pub order: Option<Ordering>,
}

#[derive(Default)]
pub struct ManagementAuthenticationApiKeyCreateOptions {
    pub idempotency_key: Option<String>,
}

pub struct ManagementAuthenticationApiKey<'a> {
    cfg: &'a Configuration,
}

impl<'a> ManagementAuthenticationApiKey<'a> {
    pub(super) fn new(cfg: &'a Configuration) -> Self {
        Self { cfg }
    }

    /// Expire the selected API key.
    pub async fn expire(
        &self,
        env_id: String,
        key_id: String,
        api_key_expire_in: ApiKeyExpireIn,
        options: Option<ManagementAuthenticationApiKeyExpireOptions>,
    ) -> Result<()> {
        let ManagementAuthenticationApiKeyExpireOptions { idempotency_key } =
            options.unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v1/management/authentication/{env_id}/api-key/{key_id}/expire",
        )
        .with_path_param("env_id", env_id)
        .with_path_param("key_id", key_id)
        .with_optional_header_param("idempotency-key", idempotency_key)
        .with_body_param(api_key_expire_in)
        .returns_nothing()
        .execute(self.cfg)
        .await
    }

    /// Get an API key.
    pub async fn get(&self, env_id: String, key_id: String) -> Result<ApiKeyCensoredOut> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
        )
        .with_path_param("env_id", env_id)
        .with_path_param("key_id", key_id)
        .execute(self.cfg)
        .await
    }

    /// Update an API key.
    pub async fn update(
        &self,
        env_id: String,
        key_id: String,
        api_key_update: ApiKeyUpdate,
    ) -> Result<ApiKeyCensoredOut> {
        crate::request::Request::new(
            http::Method::PUT,
            "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
        )
        .with_path_param("env_id", env_id)
        .with_path_param("key_id", key_id)
        .with_body_param(api_key_update)
        .execute(self.cfg)
        .await
    }

    /// Patch an API key.
    pub async fn patch(
        &self,
        env_id: String,
        key_id: String,
        api_key_patch: ApiKeyPatch,
    ) -> Result<ApiKeyCensoredOut> {
        crate::request::Request::new(
            http::Method::PATCH,
            "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
        )
        .with_path_param("env_id", env_id)
        .with_path_param("key_id", key_id)
        .with_body_param(api_key_patch)
        .execute(self.cfg)
        .await
    }

    /// List all API keys.
    pub async fn list(
        &self,
        env_id: String,
        options: Option<ManagementAuthenticationApiKeyListOptions>,
    ) -> Result<ListResponseApiKeyCensoredOut> {
        let ManagementAuthenticationApiKeyListOptions {
            limit,
            iterator,
            order,
        } = options.unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v1/management/authentication/{env_id}/api-key",
        )
        .with_path_param("env_id", env_id)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("iterator", iterator)
        .with_optional_query_param("order", order)
        .execute(self.cfg)
        .await
    }

    /// Create a new API key.
    pub async fn create(
        &self,
        env_id: String,
        api_key_in: ApiKeyIn,
        options: Option<ManagementAuthenticationApiKeyCreateOptions>,
    ) -> Result<ApiKeyOut> {
        let ManagementAuthenticationApiKeyCreateOptions { idempotency_key } =
            options.unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v1/management/authentication/{env_id}/api-key",
        )
        .with_path_param("env_id", env_id)
        .with_optional_header_param("idempotency-key", idempotency_key)
        .with_body_param(api_key_in)
        .execute(self.cfg)
        .await
    }
}
