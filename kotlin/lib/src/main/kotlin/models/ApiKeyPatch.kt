// This file is @generated
package com.svix.kotlin.models

import com.svix.kotlin.MaybeUnset
import kotlinx.serialization.Serializable

@Serializable
data class ApiKeyPatch(
    /** The API key's name. Omit to leave the current name unchanged. */
    val name: MaybeUnset<String> = MaybeUnset.Unset,
    /**
     * Limits what the API key can do. Each entry is a `resource:Action` scope, such as
     * `message:Read`. Set to null to make the key unrestricted. Omit to leave the current scopes
     * unchanged.
     */
    val scopes: MaybeUnset<List<String>> = MaybeUnset.Unset,
)
