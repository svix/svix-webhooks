// this file is @generated
package com.svix.api;

import com.svix.SvixHttpClient;
import com.svix.exceptions.ApiException;
import com.svix.models.McpEventsPollIn;
import com.svix.models.McpEventsPollOut;
import com.svix.models.McpEventsPollUnsubscribeIn;
import com.svix.models.McpEventsSubscribeIn;
import com.svix.models.McpEventsSubscribeOut;
import com.svix.models.McpEventsUnsubscribeIn;
import com.svix.models.McpEventsUnsubscribeOut;

import okhttp3.Headers;
import okhttp3.HttpUrl;

import java.io.IOException;
import java.util.HashMap;
import java.util.Map;

public class EndpointMcpEvents {
    private final SvixHttpClient client;

    public EndpointMcpEvents(SvixHttpClient client) {
        this.client = client;
    }

    /** Create or refresh an MCP Events subscription. */
    public McpEventsSubscribeOut subscribe(
            final String appId, final McpEventsSubscribeIn mcpEventsSubscribeIn)
            throws IOException, ApiException {
        return this.subscribe(appId, mcpEventsSubscribeIn, new EndpointMcpEventsSubscribeOptions());
    }

    /** Create or refresh an MCP Events subscription. */
    public McpEventsSubscribeOut subscribe(
            final String appId,
            final McpEventsSubscribeIn mcpEventsSubscribeIn,
            final EndpointMcpEventsSubscribeOptions options)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(String.format("/api/v1/app/%s/mcp-events/subscribe", appId));
        Map<String, String> headers = new HashMap<>();
        if (options.idempotencyKey != null) {
            headers.put("idempotency-key", options.idempotencyKey);
        }
        return this.client.executeRequest(
                "POST",
                url.build(),
                Headers.of(headers),
                mcpEventsSubscribeIn,
                McpEventsSubscribeOut.class);
    }

    /**
     * Stop an MCP Events subscription.
     *
     * <p>Forward an MCP server's `events/unsubscribe` requests here. The subscription's endpoint is
     * deleted. Unsubscribing from a subscription that doesn't exist succeeds, so this can be
     * repeated.
     *
     * <p>To end a subscription on the server's side, e.g. when a user removes it, set `terminate`
     * to also tell the subscriber that it ended. The response's `terminatedDelivered` says whether
     * the subscriber acknowledged it.
     */
    public McpEventsUnsubscribeOut unsubscribe(
            final String appId, final McpEventsUnsubscribeIn mcpEventsUnsubscribeIn)
            throws IOException, ApiException {
        return this.unsubscribe(
                appId, mcpEventsUnsubscribeIn, new EndpointMcpEventsUnsubscribeOptions());
    }

    /**
     * Stop an MCP Events subscription.
     *
     * <p>Forward an MCP server's `events/unsubscribe` requests here. The subscription's endpoint is
     * deleted. Unsubscribing from a subscription that doesn't exist succeeds, so this can be
     * repeated.
     *
     * <p>To end a subscription on the server's side, e.g. when a user removes it, set `terminate`
     * to also tell the subscriber that it ended. The response's `terminatedDelivered` says whether
     * the subscriber acknowledged it.
     */
    public McpEventsUnsubscribeOut unsubscribe(
            final String appId,
            final McpEventsUnsubscribeIn mcpEventsUnsubscribeIn,
            final EndpointMcpEventsUnsubscribeOptions options)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(String.format("/api/v1/app/%s/mcp-events/unsubscribe", appId));
        Map<String, String> headers = new HashMap<>();
        if (options.idempotencyKey != null) {
            headers.put("idempotency-key", options.idempotencyKey);
        }
        return this.client.executeRequest(
                "POST",
                url.build(),
                Headers.of(headers),
                mcpEventsUnsubscribeIn,
                McpEventsUnsubscribeOut.class);
    }

    /**
     * Stop an MCP Events poll subscription.
     *
     * <p>The polling endpoint of the subscription is deleted, and Svix no longer keeps events for
     * it. A later poll with the same `name`, `arguments` and `subscriber` makes a new subscription.
     *
     * <p>The request succeeds if the subscription doesn't exist, so it can be repeated.
     */
    public void pollUnsubscribe(
            final String appId, final McpEventsPollUnsubscribeIn mcpEventsPollUnsubscribeIn)
            throws IOException, ApiException {
        this.pollUnsubscribe(
                appId, mcpEventsPollUnsubscribeIn, new EndpointMcpEventsPollUnsubscribeOptions());
    }

    /**
     * Stop an MCP Events poll subscription.
     *
     * <p>The polling endpoint of the subscription is deleted, and Svix no longer keeps events for
     * it. A later poll with the same `name`, `arguments` and `subscriber` makes a new subscription.
     *
     * <p>The request succeeds if the subscription doesn't exist, so it can be repeated.
     */
    public void pollUnsubscribe(
            final String appId,
            final McpEventsPollUnsubscribeIn mcpEventsPollUnsubscribeIn,
            final EndpointMcpEventsPollUnsubscribeOptions options)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(
                                String.format("/api/v1/app/%s/mcp-events/poll/unsubscribe", appId));
        Map<String, String> headers = new HashMap<>();
        if (options.idempotencyKey != null) {
            headers.put("idempotency-key", options.idempotencyKey);
        }
        this.client.executeRequest(
                "POST", url.build(), Headers.of(headers), mcpEventsPollUnsubscribeIn, null);
    }

    /**
     * Poll an MCP Events subscription.
     *
     * <p>Forward an MCP server's `events/poll` requests here, and return the response's `events`,
     * `cursor`, `truncated`, `hasMore`, and `nextPollMs` as the `events/poll` result.
     *
     * <p>The first poll makes the subscription, which receives events from then on. Each poll keeps
     * the subscription for `ttlMs` more. A poll of an expired subscription makes a new one.
     *
     * <p>A poll doesn't enable a subscription whose polling endpoint is disabled. Such a
     * subscription gets no new events until the polling endpoint is enabled.
     */
    public McpEventsPollOut poll(final String appId, final McpEventsPollIn mcpEventsPollIn)
            throws IOException, ApiException {
        return this.poll(appId, mcpEventsPollIn, new EndpointMcpEventsPollOptions());
    }

    /**
     * Poll an MCP Events subscription.
     *
     * <p>Forward an MCP server's `events/poll` requests here, and return the response's `events`,
     * `cursor`, `truncated`, `hasMore`, and `nextPollMs` as the `events/poll` result.
     *
     * <p>The first poll makes the subscription, which receives events from then on. Each poll keeps
     * the subscription for `ttlMs` more. A poll of an expired subscription makes a new one.
     *
     * <p>A poll doesn't enable a subscription whose polling endpoint is disabled. Such a
     * subscription gets no new events until the polling endpoint is enabled.
     */
    public McpEventsPollOut poll(
            final String appId,
            final McpEventsPollIn mcpEventsPollIn,
            final EndpointMcpEventsPollOptions options)
            throws IOException, ApiException {
        HttpUrl.Builder url =
                this.client
                        .newUrlBuilder()
                        .encodedPath(String.format("/api/v1/app/%s/mcp-events/poll", appId));
        Map<String, String> headers = new HashMap<>();
        if (options.idempotencyKey != null) {
            headers.put("idempotency-key", options.idempotencyKey);
        }
        return this.client.executeRequest(
                "POST", url.build(), Headers.of(headers), mcpEventsPollIn, McpEventsPollOut.class);
    }
}
