// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.MaybeUnset
import kotlinx.serialization.Serializable

@Serializable
data class AzureServiceBusConfigPatch(
    val namespace: MaybeUnset<String> = MaybeUnset.Unset,
    val queueOrTopic: String? = null,
    val auth: AzureServiceBusAuthIn? = null,
    val endpointUrl: MaybeUnset<String> = MaybeUnset.Unset,
)
