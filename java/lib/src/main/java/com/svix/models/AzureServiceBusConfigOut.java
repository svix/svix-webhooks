// This file is @generated
package com.svix.models;

import com.fasterxml.jackson.annotation.JsonAutoDetect;
import com.fasterxml.jackson.annotation.JsonAutoDetect.Visibility;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.svix.Utils;

import lombok.EqualsAndHashCode;
import lombok.ToString;

import java.net.URI;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class AzureServiceBusConfigOut {
    @JsonProperty private String namespace;
    @JsonProperty private String queueOrTopic;
    @JsonProperty private AzureServiceBusAuthOut auth;
    @JsonProperty private URI endpointUrl;

    public AzureServiceBusConfigOut() {}

    public AzureServiceBusConfigOut namespace(String namespace) {
        this.namespace = namespace;
        return this;
    }

    /**
     * Get namespace
     *
     * @return namespace
     */
    @javax.annotation.Nullable
    public String getNamespace() {
        return namespace;
    }

    public void setNamespace(String namespace) {
        this.namespace = namespace;
    }

    public AzureServiceBusConfigOut queueOrTopic(String queueOrTopic) {
        this.queueOrTopic = queueOrTopic;
        return this;
    }

    /**
     * Get queueOrTopic
     *
     * @return queueOrTopic
     */
    @javax.annotation.Nonnull
    public String getQueueOrTopic() {
        return queueOrTopic;
    }

    public void setQueueOrTopic(String queueOrTopic) {
        this.queueOrTopic = queueOrTopic;
    }

    public AzureServiceBusConfigOut auth(AzureServiceBusAuthOut auth) {
        this.auth = auth;
        return this;
    }

    /**
     * Get auth
     *
     * @return auth
     */
    @javax.annotation.Nonnull
    public AzureServiceBusAuthOut getAuth() {
        return auth;
    }

    public void setAuth(AzureServiceBusAuthOut auth) {
        this.auth = auth;
    }

    public AzureServiceBusConfigOut endpointUrl(URI endpointUrl) {
        this.endpointUrl = endpointUrl;
        return this;
    }

    /**
     * Get endpointUrl
     *
     * @return endpointUrl
     */
    @javax.annotation.Nullable
    public URI getEndpointUrl() {
        return endpointUrl;
    }

    public void setEndpointUrl(URI endpointUrl) {
        this.endpointUrl = endpointUrl;
    }

    /**
     * Create an instance of AzureServiceBusConfigOut given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of AzureServiceBusConfigOut
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     AzureServiceBusConfigOut
     */
    public static AzureServiceBusConfigOut fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, AzureServiceBusConfigOut.class);
    }

    /**
     * Convert an instance of AzureServiceBusConfigOut to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
