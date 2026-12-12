// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class AzureServiceBusConfigOut(
    val namespace: String? = null,
    val queueOrTopic: String,
    val auth: AzureServiceBusAuthOut,
    val endpointUrl: String? = null,
)
