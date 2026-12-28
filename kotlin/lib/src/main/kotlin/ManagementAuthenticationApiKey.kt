// this file is @generated
package com.svix.kotlin

import com.svix.kotlin.models.ApiKeyCensoredOut
import com.svix.kotlin.models.ApiKeyExpireIn
import com.svix.kotlin.models.ApiKeyIn
import com.svix.kotlin.models.ApiKeyOut
import com.svix.kotlin.models.ApiKeyPatch
import com.svix.kotlin.models.ApiKeyUpdate
import com.svix.kotlin.models.ListResponseApiKeyCensoredOut
import com.svix.kotlin.models.Ordering
import okhttp3.Headers

data class ManagementAuthenticationApiKeyExpireOptions(val idempotencyKey: String? = null)

data class ManagementAuthenticationApiKeyListOptions(
    /** Limit the number of returned items */
    val limit: ULong? = null,
    /** The iterator returned from a prior invocation */
    val iterator: String? = null,
    /** The sorting order of the returned items */
    val order: Ordering? = null,
)

data class ManagementAuthenticationApiKeyCreateOptions(val idempotencyKey: String? = null)

class ManagementAuthenticationApiKey(private val client: SvixHttpClient) {
    /** Expire the selected API key. */
    suspend fun expire(
        envId: String,
        keyId: String,
        apiKeyExpireIn: ApiKeyExpireIn,
        options: ManagementAuthenticationApiKeyExpireOptions =
            ManagementAuthenticationApiKeyExpireOptions(),
    ) {
        val url =
            client
                .newUrlBuilder()
                .encodedPath("/api/v1/management/authentication/$envId/api-key/$keyId/expire")
        val headers = Headers.Builder()
        options.idempotencyKey?.let { headers.add("idempotency-key", it) }

        client.executeRequest<ApiKeyExpireIn, Boolean>(
            "POST",
            url.build(),
            headers = headers.build(),
            reqBody = apiKeyExpireIn,
        )
    }

    /** Get an API key. */
    suspend fun get(envId: String, keyId: String): ApiKeyCensoredOut {
        val url =
            client
                .newUrlBuilder()
                .encodedPath("/api/v1/management/authentication/$envId/api-key/$keyId")
        return client.executeRequest<Any, ApiKeyCensoredOut>("GET", url.build())
    }

    /** Update an API key. */
    suspend fun update(
        envId: String,
        keyId: String,
        apiKeyUpdate: ApiKeyUpdate,
    ): ApiKeyCensoredOut {
        val url =
            client
                .newUrlBuilder()
                .encodedPath("/api/v1/management/authentication/$envId/api-key/$keyId")

        return client.executeRequest<ApiKeyUpdate, ApiKeyCensoredOut>(
            "PUT",
            url.build(),
            reqBody = apiKeyUpdate,
        )
    }

    /** Patch an API key. */
    suspend fun patch(envId: String, keyId: String, apiKeyPatch: ApiKeyPatch): ApiKeyCensoredOut {
        val url =
            client
                .newUrlBuilder()
                .encodedPath("/api/v1/management/authentication/$envId/api-key/$keyId")

        return client.executeRequest<ApiKeyPatch, ApiKeyCensoredOut>(
            "PATCH",
            url.build(),
            reqBody = apiKeyPatch,
        )
    }

    /** List all API keys. */
    suspend fun list(
        envId: String,
        options: ManagementAuthenticationApiKeyListOptions =
            ManagementAuthenticationApiKeyListOptions(),
    ): ListResponseApiKeyCensoredOut {
        val url =
            client.newUrlBuilder().encodedPath("/api/v1/management/authentication/$envId/api-key")
        options.limit?.let { url.addQueryParameter("limit", serializeQueryParam(it)) }
        options.iterator?.let { url.addQueryParameter("iterator", it) }
        options.order?.let { url.addQueryParameter("order", serializeQueryParam(it)) }
        return client.executeRequest<Any, ListResponseApiKeyCensoredOut>("GET", url.build())
    }

    /** Create a new API key. */
    suspend fun create(
        envId: String,
        apiKeyIn: ApiKeyIn,
        options: ManagementAuthenticationApiKeyCreateOptions =
            ManagementAuthenticationApiKeyCreateOptions(),
    ): ApiKeyOut {
        val url =
            client.newUrlBuilder().encodedPath("/api/v1/management/authentication/$envId/api-key")
        val headers = Headers.Builder()
        options.idempotencyKey?.let { headers.add("idempotency-key", it) }

        return client.executeRequest<ApiKeyIn, ApiKeyOut>(
            "POST",
            url.build(),
            headers = headers.build(),
            reqBody = apiKeyIn,
        )
    }
}
