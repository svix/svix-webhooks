// This file is @generated
package com.svix.kotlin.models

import kotlin.time.Instant
import kotlinx.serialization.Serializable

@Serializable
data class MessageEndpointOut(
    /** The Endpoint's ID. */
    val id: String,
    val status: MessageStatus,
    val statusText: MessageStatusText,
    val nextAttempt: Instant? = null,
    val url: String,
    val description: String,
    /**
     * Maximum messages per second to send to this endpoint.
     *
     * Outgoing messages will be throttled to this rate.
     */
    val throttleRate: UShort? = null,
    /** Optional unique identifier for the endpoint. */
    val uid: String? = null,
    val disabled: Boolean? = null,
    val eventTypes: Set<String>? = null,
    /** List of message channels this endpoint listens to (omit for all). */
    val channels: Set<String>? = null,
    /**
     * Array value filter for message channels this endpoint listens to.
     *
     * Mutually exclusive with `channels`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val channelsQuery: String? = null,
    val createdAt: Instant,
    val updatedAt: Instant,
    /**
     * When the endpoint expires, if ever.
     *
     * No messages are sent to the endpoint after this time.
     */
    val expiry: Instant? = null,
)
