// This file is @generated
package com.svix.kotlin.models

import kotlinx.serialization.KSerializer
import kotlinx.serialization.Serializable
import kotlinx.serialization.SerializationException
import kotlinx.serialization.descriptors.SerialDescriptor
import kotlinx.serialization.encoding.Decoder
import kotlinx.serialization.encoding.Encoder
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.buildJsonObject

@Serializable(with = AzureServiceBusAuthInSerializer::class)
data class AzureServiceBusAuthIn(val config: AzureServiceBusAuthInConfig)

@Serializable
sealed class AzureServiceBusAuthInConfig {
    val variantName: String
        get() = this::class.annotations.filterIsInstance<VariantName>().first().name

    abstract fun toJsonElement(): JsonElement

    @VariantName("sas")
    data class Sas(val sas: AzureServiceBusSasAuthIn) : AzureServiceBusAuthInConfig() {
        override fun toJsonElement() =
            Json.encodeToJsonElement(AzureServiceBusSasAuthIn.serializer(), sas)
    }

    companion object {
        private val typeMap =
            mapOf<String, (JsonElement) -> AzureServiceBusAuthInConfig>(
                "sas" to
                    { config ->
                        Sas(
                            Json.decodeFromJsonElement(
                                AzureServiceBusSasAuthIn.serializer(),
                                config,
                            )
                        )
                    }
            )

        fun fromTypeAndConfig(type: String, config: JsonElement): AzureServiceBusAuthInConfig {
            return typeMap[type]?.invoke(config)
                ?: throw SerializationException("Unknown type: $type")
        }
    }
}

class AzureServiceBusAuthInSerializer : KSerializer<AzureServiceBusAuthIn> {
    @Serializable
    private data class AzureServiceBusAuthInSurrogate(
        val type: String,
        val config: JsonElement = buildJsonObject {},
    )

    override val descriptor: SerialDescriptor =
        AzureServiceBusAuthInSurrogate.serializer().descriptor

    override fun serialize(encoder: Encoder, value: AzureServiceBusAuthIn) {
        val surrogate =
            AzureServiceBusAuthInSurrogate(
                type = value.config.variantName,
                config = value.config.toJsonElement(),
            )
        encoder.encodeSerializableValue(AzureServiceBusAuthInSurrogate.serializer(), surrogate)
    }

    override fun deserialize(decoder: Decoder): AzureServiceBusAuthIn {
        val surrogate = decoder.decodeSerializableValue(AzureServiceBusAuthInSurrogate.serializer())
        return AzureServiceBusAuthIn(
            config = AzureServiceBusAuthInConfig.fromTypeAndConfig(surrogate.type, surrogate.config)
        )
    }
}
