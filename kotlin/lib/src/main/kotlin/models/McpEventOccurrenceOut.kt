// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.StringAnyMapSerializer
import kotlin.time.Instant
import kotlinx.serialization.Serializable

@Serializable
data class McpEventOccurrenceOut(
    /** The `eventId` of the message, or the message's ID if it has none. */
    val eventId: String,
    /** The event type's name */
    val name: String,
    val timestamp: Instant,
    @Serializable(with = StringAnyMapSerializer::class)
    /** The payload of the message. */
    val data: Map<String, Any>,
)
