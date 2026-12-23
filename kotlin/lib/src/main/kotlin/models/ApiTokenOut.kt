// This file is @generated
package com.svix.kotlin.models

import kotlin.time.Instant
import kotlinx.serialization.Serializable

@Serializable
data class ApiTokenOut(
    /** The API key secret. This is only returned when the key is created. */
    val token: String,
    /** The API key's ID. */
    val id: String,
    /** The API key's name. */
    val name: String? = null,
    /** When the API key was created. */
    val createdAt: Instant,
    /** When the API key expires. Null means it does not expire. */
    val expiresAt: Instant? = null,
    /**
     * The scopes assigned to this API key. Each scope is a `resource:Action` pair, such as
     * `message:Read`. Null means the key is unrestricted.
     */
    val scopes: List<String>? = null,
)
