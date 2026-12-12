// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.StringAnyMapSerializer
import kotlinx.serialization.Serializable

@Serializable
data class McpEventsUnsubscribeIn(
    /** The event the subscription was made for. */
    val name: String,
    @Serializable(with = StringAnyMapSerializer::class)
    /**
     * The filter arguments the subscription was made with, as given to `events/subscribe`. See
     * [Stop a subscription](https://developers.openai.com/plugins/build/mcp-events#stop-a-subscription)
     * in OpenAI's MCP Events docs.
     */
    val arguments: Map<String, Any>? = null,
    val delivery: McpEventsUnsubscribeDeliveryIn,
    /**
     * Tells the subscriber that its subscription ended, for subscriptions that end on the server's
     * side, e.g. because a user removed it or its access was revoked. Omit it when forwarding an
     * `events/unsubscribe` request, since the subscriber ended the subscription itself.
     *
     * The subscription is deleted, then a signed `{"type": "terminated", "error": ...}` envelope
     * with this error is sent to its callback URL. See
     * [Subscription termination](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/3415-events-extension.md#subscription-termination)
     */
    val terminate: McpEventsErrorIn? = null,
)
