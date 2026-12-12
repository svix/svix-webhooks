// This file is @generated
package com.svix.models;

import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.JsonGenerator;
import com.fasterxml.jackson.core.JsonParser;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.DeserializationContext;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.SerializerProvider;
import com.fasterxml.jackson.databind.annotation.JsonDeserialize;
import com.fasterxml.jackson.databind.annotation.JsonSerialize;
import com.fasterxml.jackson.databind.deser.std.StdDeserializer;
import com.fasterxml.jackson.databind.ser.std.StdSerializer;
import com.svix.Utils;

import lombok.AllArgsConstructor;
import lombok.EqualsAndHashCode;
import lombok.Getter;
import lombok.NoArgsConstructor;
import lombok.Setter;
import lombok.ToString;

import java.io.IOException;

@Setter
@Getter
@ToString
@NoArgsConstructor
@EqualsAndHashCode
@AllArgsConstructor
@JsonSerialize(using = AzureServiceBusAuthInSerializer.class)
@JsonDeserialize(using = AzureServiceBusAuthInDeserializer.class)
public class AzureServiceBusAuthIn {
    private AzureServiceBusAuthInConfig config;

    public AzureServiceBusAuthIn config(AzureServiceBusAuthInConfig config) {
        this.config = config;
        return this;
    }

    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }

    public static AzureServiceBusAuthIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, AzureServiceBusAuthIn.class);
    }
}

@Getter
@NoArgsConstructor
class AzureServiceBusAuthInSurrogate {
    @JsonProperty("type")
    String type;

    @JsonProperty("config")
    JsonNode config;

    AzureServiceBusAuthInSurrogate(AzureServiceBusAuthIn o, String type, JsonNode config) {
        this.type = type;
        this.config = config;
    }
}

class AzureServiceBusAuthInSerializer extends StdSerializer<AzureServiceBusAuthIn> {
    public AzureServiceBusAuthInSerializer() {
        this(null);
    }

    public AzureServiceBusAuthInSerializer(Class<AzureServiceBusAuthIn> t) {
        super(t);
    }

    @Override
    public void serialize(
            AzureServiceBusAuthIn value, JsonGenerator gen, SerializerProvider provider)
            throws IOException {
        AzureServiceBusAuthInSurrogate surrogate =
                new AzureServiceBusAuthInSurrogate(
                        value, value.getConfig().getVariantName(), value.getConfig().toJsonNode());
        gen.writeObject(surrogate);
    }
}

class AzureServiceBusAuthInDeserializer extends StdDeserializer<AzureServiceBusAuthIn> {
    public AzureServiceBusAuthInDeserializer() {
        this(null);
    }

    public AzureServiceBusAuthInDeserializer(Class<?> vc) {
        super(vc);
    }

    @Override
    public AzureServiceBusAuthIn deserialize(JsonParser p, DeserializationContext ctxt)
            throws IOException {
        AzureServiceBusAuthInSurrogate surrogate =
                p.getCodec().readValue(p, AzureServiceBusAuthInSurrogate.class);
        String type = surrogate.getType();
        JsonNode config = surrogate.getConfig();
        AzureServiceBusAuthInConfig sourceType =
                AzureServiceBusAuthInConfig.fromTypeAndConfig(type, config);
        return new AzureServiceBusAuthIn(sourceType);
    }
}
