// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.StringAnyMapSerializer
import kotlin.time.Instant
import kotlinx.serialization.Serializable

@Serializable
data class EventTypeOut(
    /** The event type's name */
    val name: String,
    val description: String,
    /** Translated descriptions keyed by BCP 47 language tag. */
    val descriptionTranslations: Map<String, String>? = null,
    val archived: Boolean? = null,
    val deprecated: Boolean,
    @Serializable(with = StringAnyMapSerializer::class)
    /** The schema for the event type for a specific version as a JSON schema. */
    val schemas: Map<String, Any>? = null,
    val createdAt: Instant,
    val updatedAt: Instant,
    /** The event type group's name */
    val groupName: String? = null,
    val featureFlags: Set<String>? = null,
    val featureFlag: String? = null,
    /**
     * Array value filter for feature flags.
     *
     * Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val featureFlagsQuery: String? = null,
)
