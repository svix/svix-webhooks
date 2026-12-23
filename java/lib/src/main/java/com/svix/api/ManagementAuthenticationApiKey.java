// this file is @generated
package com.svix.api;

import com.svix.SvixHttpClient;
import com.svix.Utils;
import com.svix.exceptions.ApiException;
import com.svix.models.ApiKeyCensoredOut;
import com.svix.models.ApiKeyExpireIn;
import com.svix.models.ApiKeyIn;
import com.svix.models.ApiKeyOut;
import com.svix.models.ApiKeyPatch;
import com.svix.models.ApiKeyUpdate;
import com.svix.models.ListResponseApiKeyCensoredOut;

import okhttp3.Headers;
import okhttp3.HttpUrl;

import java.io.IOException;
import java.util.HashMap;
import java.util.Map;

public class ManagementAuthenticationApiKey {
    private final SvixHttpClient client;

    public ManagementAuthenticationApiKey(SvixHttpClient client) {
        this.client = client;
    }

    /** Expire the selected API key. */
    public void expire(final String envId, final String keyId, final ApiKeyExpireIn apiKeyExpireIn)
            throws IOException, ApiException {
        this.expire(
                envId, keyId, apiKeyExpireIn, new ManagementAuthenticationApiKeyExpireOptions());
    }

    /** Expire the selected API key. */
    public void expire(
            final String envId,
            final String keyId,
            final ApiKeyExpireIn apiKeyExpireIn,
            final ManagementAuthenticationApiKeyExpireOptions options)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(
                                String.format(
                                        "/api/v1/management/authentication/%s/api-key/%s/expire",
                                        envId, keyId));
        Map<String, String> headers = new HashMap<>();
        if (options.idempotencyKey != null) {
            headers.put("idempotency-key", options.idempotencyKey);
        }
        this.client.executeRequest("POST", url.build(), Headers.of(headers), apiKeyExpireIn, null);
    }

    /** Get an API key. */
    public ApiKeyCensoredOut get(final String envId, final String keyId)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(
                                String.format(
                                        "/api/v1/management/authentication/%s/api-key/%s",
                                        envId, keyId));
        return this.client.executeRequest("GET", url.build(), null, null, ApiKeyCensoredOut.class);
    }

    /** Update an API key. */
    public ApiKeyCensoredOut update(
            final String envId, final String keyId, final ApiKeyUpdate apiKeyUpdate)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(
                                String.format(
                                        "/api/v1/management/authentication/%s/api-key/%s",
                                        envId, keyId));
        return this.client.executeRequest(
                "PUT", url.build(), null, apiKeyUpdate, ApiKeyCensoredOut.class);
    }

    /** Patch an API key. */
    public ApiKeyCensoredOut patch(
            final String envId, final String keyId, final ApiKeyPatch apiKeyPatch)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(
                                String.format(
                                        "/api/v1/management/authentication/%s/api-key/%s",
                                        envId, keyId));
        return this.client.executeRequest(
                "PATCH", url.build(), null, apiKeyPatch, ApiKeyCensoredOut.class);
    }

    /** List all API keys. */
    public ListResponseApiKeyCensoredOut list(final String envId) throws IOException, ApiException {
        return this.list(envId, new ManagementAuthenticationApiKeyListOptions());
    }

    /** List all API keys. */
    public ListResponseApiKeyCensoredOut list(
            final String envId, final ManagementAuthenticationApiKeyListOptions options)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(
                                String.format(
                                        "/api/v1/management/authentication/%s/api-key", envId));
        if (options.limit != null) {
            url.addQueryParameter("limit", Utils.serializeQueryParam(options.limit));
        }
        if (options.iterator != null) {
            url.addQueryParameter("iterator", options.iterator);
        }
        if (options.order != null) {
            url.addQueryParameter("order", Utils.serializeQueryParam(options.order));
        }
        return this.client.executeRequest(
                "GET", url.build(), null, null, ListResponseApiKeyCensoredOut.class);
    }

    /** Create a new API key. */
    public ApiKeyOut create(final String envId, final ApiKeyIn apiKeyIn)
            throws IOException, ApiException {
        return this.create(envId, apiKeyIn, new ManagementAuthenticationApiKeyCreateOptions());
    }

    /** Create a new API key. */
    public ApiKeyOut create(
            final String envId,
            final ApiKeyIn apiKeyIn,
            final ManagementAuthenticationApiKeyCreateOptions options)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(
                                String.format(
                                        "/api/v1/management/authentication/%s/api-key", envId));
        Map<String, String> headers = new HashMap<>();
        if (options.idempotencyKey != null) {
            headers.put("idempotency-key", options.idempotencyKey);
        }
        return this.client.executeRequest(
                "POST", url.build(), Headers.of(headers), apiKeyIn, ApiKeyOut.class);
    }
}
