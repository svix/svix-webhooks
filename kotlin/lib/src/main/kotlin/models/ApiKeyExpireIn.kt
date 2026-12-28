// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class ApiKeyExpireIn(
    /** How many seconds until the API key is expired. Set to 0 to expire it immediately. */
    val expiry: Int? = null
)
