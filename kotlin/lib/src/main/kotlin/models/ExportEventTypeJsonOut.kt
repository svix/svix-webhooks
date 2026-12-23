// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.StringAnyMapSerializer
import kotlinx.serialization.Serializable

@Serializable
data class ExportEventTypeJsonOut(
    @Serializable(with = StringAnyMapSerializer::class)
    /** The OpenAPI 3.x schema */
    val openapiSchema: Map<String, Any>,
    /** Was this result truncated due to the limit */
    val truncated: Boolean,
)
