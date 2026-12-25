// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class AzureServiceBusSasAuthIn(
    /** The name of the Shared Access policy. The policy must have the `Send` claim. */
    val sharedAccessKeyName: String,
    /** The primary or secondary key of the Shared Access policy. */
    val sharedAccessKey: String,
)
