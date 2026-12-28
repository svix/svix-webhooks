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

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class McpEventsPollUnsubscribeIn {
    @JsonProperty private String name;
    @JsonProperty private Object arguments;
    @JsonProperty private String subscriber;

    public McpEventsPollUnsubscribeIn() {}

    public McpEventsPollUnsubscribeIn name(String name) {
        this.name = name;
        return this;
    }

    /**
     * The event that the polls were made for.
     *
     * @return name
     */
    @javax.annotation.Nonnull
    public String getName() {
        return name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public McpEventsPollUnsubscribeIn arguments(Object arguments) {
        this.arguments = arguments;
        return this;
    }

    /**
     * The filter arguments that the polls were made with.
     *
     * @return arguments
     */
    @javax.annotation.Nullable
    public Object getArguments() {
        return arguments;
    }

    public void setArguments(Object arguments) {
        this.arguments = arguments;
    }

    public McpEventsPollUnsubscribeIn subscriber(String subscriber) {
        this.subscriber = subscriber;
        return this;
    }

    /**
     * The `subscriber` that the polls were made with. Omit it if the polls didn't have one.
     *
     * @return subscriber
     */
    @javax.annotation.Nullable
    public String getSubscriber() {
        return subscriber;
    }

    public void setSubscriber(String subscriber) {
        this.subscriber = subscriber;
    }

    /**
     * Create an instance of McpEventsPollUnsubscribeIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of McpEventsPollUnsubscribeIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     McpEventsPollUnsubscribeIn
     */
    public static McpEventsPollUnsubscribeIn fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, McpEventsPollUnsubscribeIn.class);
    }

    /**
     * Convert an instance of McpEventsPollUnsubscribeIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
