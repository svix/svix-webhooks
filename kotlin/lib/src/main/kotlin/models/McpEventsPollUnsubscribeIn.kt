// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.StringAnyMapSerializer
import kotlinx.serialization.Serializable

@Serializable
data class McpEventsPollUnsubscribeIn(
    /** The event that the polls were made for. */
    val name: String,
    @Serializable(with = StringAnyMapSerializer::class)
    /** The filter arguments that the polls were made with. */
    val arguments: Map<String, Any>? = null,
    /** The `subscriber` that the polls were made with. Omit it if the polls didn't have one. */
    val subscriber: String? = null,
)
