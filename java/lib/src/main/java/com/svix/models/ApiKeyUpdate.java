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
public class ApiKeyUpdate {
    @JsonProperty private String name;

    public ApiKeyUpdate() {}

    public ApiKeyUpdate name(String name) {
        this.name = name;
        return this;
    }

    /**
     * The API key's name.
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

    /**
     * Create an instance of ApiKeyUpdate given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of ApiKeyUpdate
     * @throws JsonProcessingException if the JSON string is invalid with respect to ApiKeyUpdate
     */
    public static ApiKeyUpdate fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, ApiKeyUpdate.class);
    }

    /**
     * Convert an instance of ApiKeyUpdate to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
