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
public class AzureServiceBusConfigIn {
    @JsonProperty private String namespace;
    @JsonProperty private String queueOrTopic;
    @JsonProperty private AzureServiceBusAuthIn auth;
    @JsonProperty private URI endpointUrl;

    public AzureServiceBusConfigIn() {}

    public AzureServiceBusConfigIn namespace(String namespace) {
        this.namespace = namespace;
        return this;
    }

    /**
     * The Service Bus namespace name, e.g. `my-namespace` for
     * `my-namespace.servicebus.windows.net`.
     *
     * <p>Exactly one of `namespace` and `endpointUrl` must be set.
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

    public AzureServiceBusConfigIn queueOrTopic(String queueOrTopic) {
        this.queueOrTopic = queueOrTopic;
        return this;
    }

    /**
     * The name of the queue or topic to send messages to, without a trailing `/messages`.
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

    public AzureServiceBusConfigIn auth(AzureServiceBusAuthIn auth) {
        this.auth = auth;
        return this;
    }

    /**
     * How to authenticate with Service Bus.
     *
     * @return auth
     */
    @javax.annotation.Nonnull
    public AzureServiceBusAuthIn getAuth() {
        return auth;
    }

    public void setAuth(AzureServiceBusAuthIn auth) {
        this.auth = auth;
    }

    public AzureServiceBusConfigIn endpointUrl(URI endpointUrl) {
        this.endpointUrl = endpointUrl;
        return this;
    }

    /**
     * The URL of the namespace, for namespaces not at `https://{namespace}.servicebus.windows.net`,
     * e.g. in national clouds.
     *
     * <p>Exactly one of `namespace` and `endpointUrl` must be set.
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
     * Create an instance of AzureServiceBusConfigIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of AzureServiceBusConfigIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     AzureServiceBusConfigIn
     */
    public static AzureServiceBusConfigIn fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, AzureServiceBusConfigIn.class);
    }

    /**
     * Convert an instance of AzureServiceBusConfigIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
