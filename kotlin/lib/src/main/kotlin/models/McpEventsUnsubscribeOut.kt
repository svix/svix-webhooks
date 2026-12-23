// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class McpEventsUnsubscribeOut(
    /**
     * Whether the subscriber acknowledged the `terminated` envelope with a 2xx response. Always
     * `false` if `terminate` wasn't set or the subscription doesn't exist.
     */
    val terminatedDelivered: Boolean? = null
)
