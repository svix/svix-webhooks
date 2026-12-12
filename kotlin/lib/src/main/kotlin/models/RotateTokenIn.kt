// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.Serializable

@Serializable
data class RotateTokenIn(
    /**
     * How long the old token will be valid for, in seconds.
     *
     * Valid values are between 0 (immediate expiry) and 7 days. The default is 24 hours.
     */
    val gracePeriodSeconds: UInt? = null
)
