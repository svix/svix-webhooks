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
public class McpEventsErrorIn {
    @JsonProperty private Long code;
    @JsonProperty private String message;
    @JsonProperty private Object data;

    public McpEventsErrorIn() {}

    public McpEventsErrorIn code(Long code) {
        this.code = code;
        return this;
    }

    /**
     * The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's access was revoked.
     *
     * @return code
     */
    @javax.annotation.Nonnull
    public Long getCode() {
        return code;
    }

    public void setCode(Long code) {
        this.code = code;
    }

    public McpEventsErrorIn message(String message) {
        this.message = message;
        return this;
    }

    /**
     * The error's message, e.g. `Forbidden`.
     *
     * @return message
     */
    @javax.annotation.Nonnull
    public String getMessage() {
        return message;
    }

    public void setMessage(String message) {
        this.message = message;
    }

    public McpEventsErrorIn data(Object data) {
        this.data = data;
        return this;
    }

    /**
     * More information about the error, e.g. `{"reason": "Access revoked"}`. Its JSON serialization
     * must not be larger than 4096 bytes.
     *
     * @return data
     */
    @javax.annotation.Nullable
    public Object getData() {
        return data;
    }

    public void setData(Object data) {
        this.data = data;
    }

    /**
     * Create an instance of McpEventsErrorIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of McpEventsErrorIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     McpEventsErrorIn
     */
    public static McpEventsErrorIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, McpEventsErrorIn.class);
    }

    /**
     * Convert an instance of McpEventsErrorIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
