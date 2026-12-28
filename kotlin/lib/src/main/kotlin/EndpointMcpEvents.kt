// this file is @generated
package com.svix.kotlin

import com.svix.kotlin.models.McpEventsPollIn
import com.svix.kotlin.models.McpEventsPollOut
import com.svix.kotlin.models.McpEventsPollUnsubscribeIn
import com.svix.kotlin.models.McpEventsSubscribeIn
import com.svix.kotlin.models.McpEventsSubscribeOut
import com.svix.kotlin.models.McpEventsUnsubscribeIn
import com.svix.kotlin.models.McpEventsUnsubscribeOut
import okhttp3.Headers

data class EndpointMcpEventsSubscribeOptions(val idempotencyKey: String? = null)

data class EndpointMcpEventsUnsubscribeOptions(val idempotencyKey: String? = null)

data class EndpointMcpEventsPollUnsubscribeOptions(val idempotencyKey: String? = null)

data class EndpointMcpEventsPollOptions(val idempotencyKey: String? = null)

class EndpointMcpEvents(private val client: SvixHttpClient) {
    /** Create or refresh an MCP Events subscription. */
    suspend fun subscribe(
        appId: String,
        mcpEventsSubscribeIn: McpEventsSubscribeIn,
        options: EndpointMcpEventsSubscribeOptions = EndpointMcpEventsSubscribeOptions(),
    ): McpEventsSubscribeOut {
        val url = client.newUrlBuilder().encodedPath("/api/v1/app/$appId/mcp-events/subscribe")
        val headers = Headers.Builder()
        options.idempotencyKey?.let { headers.add("idempotency-key", it) }

        return client.executeRequest<McpEventsSubscribeIn, McpEventsSubscribeOut>(
            "POST",
            url.build(),
            headers = headers.build(),
            reqBody = mcpEventsSubscribeIn,
        )
    }

    /**
     * Stop an MCP Events subscription.
     *
     * Forward an MCP server's `events/unsubscribe` requests here. The subscription's endpoint is
     * deleted. Unsubscribing from a subscription that doesn't exist succeeds, so this can be
     * repeated.
     *
     * To end a subscription on the server's side, e.g. when a user removes it, set `terminate` to
     * also tell the subscriber that it ended. The response's `terminatedDelivered` says whether the
     * subscriber acknowledged it.
     */
    suspend fun unsubscribe(
        appId: String,
        mcpEventsUnsubscribeIn: McpEventsUnsubscribeIn,
        options: EndpointMcpEventsUnsubscribeOptions = EndpointMcpEventsUnsubscribeOptions(),
    ): McpEventsUnsubscribeOut {
        val url = client.newUrlBuilder().encodedPath("/api/v1/app/$appId/mcp-events/unsubscribe")
        val headers = Headers.Builder()
        options.idempotencyKey?.let { headers.add("idempotency-key", it) }

        return client.executeRequest<McpEventsUnsubscribeIn, McpEventsUnsubscribeOut>(
            "POST",
            url.build(),
            headers = headers.build(),
            reqBody = mcpEventsUnsubscribeIn,
        )
    }

    /**
     * Stop an MCP Events poll subscription.
     *
     * The polling endpoint of the subscription is deleted, and Svix no longer keeps events for it.
     * A later poll with the same `name`, `arguments` and `subscriber` makes a new subscription.
     *
     * The request succeeds if the subscription doesn't exist, so it can be repeated.
     */
    suspend fun pollUnsubscribe(
        appId: String,
        mcpEventsPollUnsubscribeIn: McpEventsPollUnsubscribeIn,
        options: EndpointMcpEventsPollUnsubscribeOptions = EndpointMcpEventsPollUnsubscribeOptions(),
    ) {
        val url =
            client.newUrlBuilder().encodedPath("/api/v1/app/$appId/mcp-events/poll/unsubscribe")
        val headers = Headers.Builder()
        options.idempotencyKey?.let { headers.add("idempotency-key", it) }

        client.executeRequest<McpEventsPollUnsubscribeIn, Boolean>(
            "POST",
            url.build(),
            headers = headers.build(),
            reqBody = mcpEventsPollUnsubscribeIn,
        )
    }

    /**
     * Poll an MCP Events subscription.
     *
     * Forward an MCP server's `events/poll` requests here, and return the response's `events`,
     * `cursor`, `truncated`, `hasMore`, and `nextPollMs` as the `events/poll` result.
     *
     * The first poll makes the subscription, which receives events from then on. Each poll keeps
     * the subscription for `ttlMs` more. A poll of an expired subscription makes a new one.
     *
     * A poll doesn't enable a subscription whose polling endpoint is disabled. Such a subscription
     * gets no new events until the polling endpoint is enabled.
     */
    suspend fun poll(
        appId: String,
        mcpEventsPollIn: McpEventsPollIn,
        options: EndpointMcpEventsPollOptions = EndpointMcpEventsPollOptions(),
    ): McpEventsPollOut {
        val url = client.newUrlBuilder().encodedPath("/api/v1/app/$appId/mcp-events/poll")
        val headers = Headers.Builder()
        options.idempotencyKey?.let { headers.add("idempotency-key", it) }

        return client.executeRequest<McpEventsPollIn, McpEventsPollOut>(
            "POST",
            url.build(),
            headers = headers.build(),
            reqBody = mcpEventsPollIn,
        )
    }
}
