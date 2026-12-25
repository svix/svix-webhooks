// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class EndpointIn(
    val url: String,
    val description: String? = null,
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
    /**
     * List of message channels this endpoint listens to (omit for all).
     *
     * Mutually exclusive with `channels_query`.
     */
    val channels: Set<String>? = null,
    /**
     * Array value filter for message channels this endpoint listens to.
     *
     * Mutually exclusive with `channels`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val channelsQuery: String? = null,
    /**
     * The endpoint's verification secret.
     *
     * Format: `base64` encoded random bytes optionally prefixed with `whsec_`. It is recommended to
     * not set this and let the server generate the secret.
     */
    val secret: String? = null,
    val metadata: Map<String, String>? = null,
    val headers: Map<String, String>? = null,
)
