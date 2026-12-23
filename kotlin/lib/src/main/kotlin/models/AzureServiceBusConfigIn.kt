// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class AzureServiceBusConfigIn(
    /**
     * The Service Bus namespace name, e.g. `my-namespace` for
     * `my-namespace.servicebus.windows.net`.
     *
     * Exactly one of `namespace` and `endpointUrl` must be set.
     */
    val namespace: String? = null,
    /** The name of the queue or topic to send messages to, without a trailing `/messages`. */
    val queueOrTopic: String,
    /** How to authenticate with Service Bus. */
    val auth: AzureServiceBusAuthIn,
    /**
     * The URL of the namespace, for namespaces not at `https://{namespace}.servicebus.windows.net`,
     * e.g. in national clouds.
     *
     * Exactly one of `namespace` and `endpointUrl` must be set.
     */
    val endpointUrl: String? = null,
)
