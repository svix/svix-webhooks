// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class ApiKeyIn(
    /** The API key's name. */
    val name: String,
    /**
     * Limits what the API key can do. Each entry is a `resource:Action` scope, such as
     * `message:Read`. Omit this field or set it to null for unrestricted access.
     */
    val scopes: List<String>? = null,
)
