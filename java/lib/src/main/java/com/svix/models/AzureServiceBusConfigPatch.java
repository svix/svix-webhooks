// This file is @generated
package com.svix.models;

import com.fasterxml.jackson.annotation.JsonAutoDetect;
import com.fasterxml.jackson.annotation.JsonAutoDetect.Visibility;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.svix.MaybeUnset;
import com.svix.Utils;

import lombok.EqualsAndHashCode;
import lombok.ToString;

import java.net.URI;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class AzureServiceBusConfigPatch {
    @JsonProperty private MaybeUnset<String> namespace;
    @JsonProperty private String queueOrTopic;
    @JsonProperty private AzureServiceBusAuthIn auth;
    @JsonProperty private MaybeUnset<URI> endpointUrl;

    public AzureServiceBusConfigPatch() {}

    public AzureServiceBusConfigPatch namespace(String namespace) {
        this.namespace = new MaybeUnset<>(namespace);
        return this;
    }

    /**
     * Get namespace
     *
     * @return namespace
     */
    @javax.annotation.Nullable
    public String getNamespace() {
        if (namespace == null) {
            return null;
        }
        return namespace.getValue();
    }

    public void setNamespace(String namespace) {
        this.namespace = new MaybeUnset<>(namespace);
    }

    public AzureServiceBusConfigPatch queueOrTopic(String queueOrTopic) {
        this.queueOrTopic = queueOrTopic;
        return this;
    }

    /**
     * Get queueOrTopic
     *
     * @return queueOrTopic
     */
    @javax.annotation.Nullable
    public String getQueueOrTopic() {
        return queueOrTopic;
    }

    public void setQueueOrTopic(String queueOrTopic) {
        this.queueOrTopic = queueOrTopic;
    }

    public AzureServiceBusConfigPatch auth(AzureServiceBusAuthIn auth) {
        this.auth = auth;
        return this;
    }

    /**
     * Get auth
     *
     * @return auth
     */
    @javax.annotation.Nullable
    public AzureServiceBusAuthIn getAuth() {
        return auth;
    }

    public void setAuth(AzureServiceBusAuthIn auth) {
        this.auth = auth;
    }

    public AzureServiceBusConfigPatch endpointUrl(URI endpointUrl) {
        this.endpointUrl = new MaybeUnset<>(endpointUrl);
        return this;
    }

    /**
     * Get endpointUrl
     *
     * @return endpointUrl
     */
    @javax.annotation.Nullable
    public URI getEndpointUrl() {
        if (endpointUrl == null) {
            return null;
        }
        return endpointUrl.getValue();
    }

    public void setEndpointUrl(URI endpointUrl) {
        this.endpointUrl = new MaybeUnset<>(endpointUrl);
    }

    /**
     * Create an instance of AzureServiceBusConfigPatch given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of AzureServiceBusConfigPatch
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     AzureServiceBusConfigPatch
     */
    public static AzureServiceBusConfigPatch fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, AzureServiceBusConfigPatch.class);
    }

    /**
     * Convert an instance of AzureServiceBusConfigPatch to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
