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
@JsonSerialize(using = AzureServiceBusAuthOutSerializer.class)
@JsonDeserialize(using = AzureServiceBusAuthOutDeserializer.class)
public class AzureServiceBusAuthOut {
    private AzureServiceBusAuthOutConfig config;

    public AzureServiceBusAuthOut config(AzureServiceBusAuthOutConfig config) {
        this.config = config;
        return this;
    }

    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }

    public static AzureServiceBusAuthOut fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, AzureServiceBusAuthOut.class);
    }
}

@Getter
@NoArgsConstructor
class AzureServiceBusAuthOutSurrogate {
    @JsonProperty("type")
    String type;

    @JsonProperty("config")
    JsonNode config;

    AzureServiceBusAuthOutSurrogate(AzureServiceBusAuthOut o, String type, JsonNode config) {
        this.type = type;
        this.config = config;
    }
}

class AzureServiceBusAuthOutSerializer extends StdSerializer<AzureServiceBusAuthOut> {
    public AzureServiceBusAuthOutSerializer() {
        this(null);
    }

    public AzureServiceBusAuthOutSerializer(Class<AzureServiceBusAuthOut> t) {
        super(t);
    }

    @Override
    public void serialize(
            AzureServiceBusAuthOut value, JsonGenerator gen, SerializerProvider provider)
            throws IOException {
        AzureServiceBusAuthOutSurrogate surrogate =
                new AzureServiceBusAuthOutSurrogate(
                        value, value.getConfig().getVariantName(), value.getConfig().toJsonNode());
        gen.writeObject(surrogate);
    }
}

class AzureServiceBusAuthOutDeserializer extends StdDeserializer<AzureServiceBusAuthOut> {
    public AzureServiceBusAuthOutDeserializer() {
        this(null);
    }

    public AzureServiceBusAuthOutDeserializer(Class<?> vc) {
        super(vc);
    }

    @Override
    public AzureServiceBusAuthOut deserialize(JsonParser p, DeserializationContext ctxt)
            throws IOException {
        AzureServiceBusAuthOutSurrogate surrogate =
                p.getCodec().readValue(p, AzureServiceBusAuthOutSurrogate.class);
        String type = surrogate.getType();
        JsonNode config = surrogate.getConfig();
        AzureServiceBusAuthOutConfig sourceType =
                AzureServiceBusAuthOutConfig.fromTypeAndConfig(type, config);
        return new AzureServiceBusAuthOut(sourceType);
    }
}
