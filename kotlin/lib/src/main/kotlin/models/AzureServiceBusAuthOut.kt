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

@Serializable(with = AzureServiceBusAuthOutSerializer::class)
data class AzureServiceBusAuthOut(val config: AzureServiceBusAuthOutConfig)

@Serializable
sealed class AzureServiceBusAuthOutConfig {
    val variantName: String
        get() = this::class.annotations.filterIsInstance<VariantName>().first().name

    abstract fun toJsonElement(): JsonElement

    @VariantName("sas")
    data class Sas(val sas: AzureServiceBusSasAuthOut) : AzureServiceBusAuthOutConfig() {
        override fun toJsonElement() =
            Json.encodeToJsonElement(AzureServiceBusSasAuthOut.serializer(), sas)
    }

    companion object {
        private val typeMap =
            mapOf<String, (JsonElement) -> AzureServiceBusAuthOutConfig>(
                "sas" to
                    { config ->
                        Sas(
                            Json.decodeFromJsonElement(
                                AzureServiceBusSasAuthOut.serializer(),
                                config,
                            )
                        )
                    }
            )

        fun fromTypeAndConfig(type: String, config: JsonElement): AzureServiceBusAuthOutConfig {
            return typeMap[type]?.invoke(config)
                ?: throw SerializationException("Unknown type: $type")
        }
    }
}

class AzureServiceBusAuthOutSerializer : KSerializer<AzureServiceBusAuthOut> {
    @Serializable
    private data class AzureServiceBusAuthOutSurrogate(
        val type: String,
        val config: JsonElement = buildJsonObject {},
    )

    override val descriptor: SerialDescriptor =
        AzureServiceBusAuthOutSurrogate.serializer().descriptor

    override fun serialize(encoder: Encoder, value: AzureServiceBusAuthOut) {
        val surrogate =
            AzureServiceBusAuthOutSurrogate(
                type = value.config.variantName,
                config = value.config.toJsonElement(),
            )
        encoder.encodeSerializableValue(AzureServiceBusAuthOutSurrogate.serializer(), surrogate)
    }

    override fun deserialize(decoder: Decoder): AzureServiceBusAuthOut {
        val surrogate =
            decoder.decodeSerializableValue(AzureServiceBusAuthOutSurrogate.serializer())
        return AzureServiceBusAuthOut(
            config =
                AzureServiceBusAuthOutConfig.fromTypeAndConfig(surrogate.type, surrogate.config)
        )
    }
}
