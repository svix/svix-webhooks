// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.MaybeUnset
import kotlinx.serialization.Serializable

@Serializable
data class EndpointPatch(
    val description: String? = null,
    /**
     * Maximum messages per second to send to this endpoint.
     *
     * Outgoing messages will be throttled to this rate.
     */
    val throttleRate: MaybeUnset<UShort> = MaybeUnset.Unset,
    /** The Endpoint's UID. */
    val uid: MaybeUnset<String> = MaybeUnset.Unset,
    val url: String? = null,
    val disabled: Boolean? = null,
    val eventTypes: MaybeUnset<Set<String>> = MaybeUnset.Unset,
    /**
     * List of message channels this endpoint listens to (omit for all).
     *
     * Mutually exclusive with `channels_query`.
     */
    val channels: MaybeUnset<Set<String>> = MaybeUnset.Unset,
    /**
     * Array value filter for message channels this endpoint listens to.
     *
     * Mutually exclusive with `channels`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val channelsQuery: MaybeUnset<String> = MaybeUnset.Unset,
    val metadata: Map<String, String>? = null,
)
