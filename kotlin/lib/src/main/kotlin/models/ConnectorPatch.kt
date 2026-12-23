// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.MaybeUnset
import kotlinx.serialization.Serializable

@Serializable
data class ConnectorPatch(
    val name: String? = null,
    val logo: MaybeUnset<String> = MaybeUnset.Unset,
    val description: String? = null,
    val kind: ConnectorKind? = null,
    val instructions: String? = null,
    val allowedEventTypes: MaybeUnset<Set<String>> = MaybeUnset.Unset,
    val transformation: String? = null,
    val featureFlags: MaybeUnset<Set<String>> = MaybeUnset.Unset,
    /**
     * Array value filter for feature flags.
     *
     * Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val featureFlagsQuery: MaybeUnset<String> = MaybeUnset.Unset,
)
