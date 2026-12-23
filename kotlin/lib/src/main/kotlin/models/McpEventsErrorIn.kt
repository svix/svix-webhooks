// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.StringAnyMapSerializer
import kotlinx.serialization.Serializable

@Serializable
data class McpEventsErrorIn(
    /** The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's access was revoked. */
    val code: Long,
    /** The error's message, e.g. `Forbidden`. */
    val message: String,
    @Serializable(with = StringAnyMapSerializer::class)
    /**
     * More information about the error, e.g. `{"reason": "Access revoked"}`. Its JSON serialization
     * must not be larger than 4096 bytes.
     */
    val data: Map<String, Any>? = null,
)
