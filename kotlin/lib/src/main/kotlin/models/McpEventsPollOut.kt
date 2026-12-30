// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class McpEventsPollOut(
    /** The subscription's ID, which is also the UID of its polling endpoint. */
    val id: String,
    val events: List<McpEventOccurrenceOut>,
    /**
     * Send this as `cursor` in the next poll. It can be different from the request's cursor, also
     * if the response has no events.
     */
    val cursor: String,
    /**
     * Whether Svix skipped events after the request's cursor. The causes are: `maxAgeMs`, an
     * expired or deleted subscription, an event whose payload was deleted, or events that Svix no
     * longer keeps. If Svix can't know whether it skipped events, this is also `true`.
     */
    val truncated: Boolean,
    /** Whether more events are available now. If `true`, poll again at once. */
    val hasMore: Boolean,
    /** How long to wait before the next poll, in milliseconds, if `hasMore` is `false`. */
    val nextPollMs: ULong,
)
