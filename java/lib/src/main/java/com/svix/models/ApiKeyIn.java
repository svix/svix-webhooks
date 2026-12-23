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

import java.util.ArrayList;
import java.util.List;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class ApiKeyIn {
    @JsonProperty private String name;
    @JsonProperty private List<String> scopes;

    public ApiKeyIn() {}

    public ApiKeyIn name(String name) {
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

    public ApiKeyIn scopes(List<String> scopes) {
        this.scopes = scopes;
        return this;
    }

    public ApiKeyIn addScopesItem(String scopesItem) {
        if (this.scopes == null) {
            this.scopes = new ArrayList<>();
        }
        this.scopes.add(scopesItem);

        return this;
    }

    /**
     * Limits what the API key can do. Each entry is a `resource:Action` scope, such as
     * `message:Read`. Omit this field or set it to null for unrestricted access.
     *
     * @return scopes
     */
    @javax.annotation.Nullable
    public List<String> getScopes() {
        return scopes;
    }

    public void setScopes(List<String> scopes) {
        this.scopes = scopes;
    }

    /**
     * Create an instance of ApiKeyIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of ApiKeyIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to ApiKeyIn
     */
    public static ApiKeyIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, ApiKeyIn.class);
    }

    /**
     * Convert an instance of ApiKeyIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
