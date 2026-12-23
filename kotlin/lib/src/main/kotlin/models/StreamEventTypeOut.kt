// This file is @generated
package com.svix.kotlin.models

import kotlin.time.Instant
import kotlinx.serialization.Serializable

@Serializable
data class StreamEventTypeOut(
    /** The event type's name */
    val name: String,
    val description: String? = null,
    val createdAt: Instant,
    val updatedAt: Instant,
    val deprecated: Boolean,
    val archived: Boolean,
    val featureFlags: Set<String>? = null,
    /**
     * Array value filter for feature flags.
     *
     * Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val featureFlagsQuery: String? = null,
)
