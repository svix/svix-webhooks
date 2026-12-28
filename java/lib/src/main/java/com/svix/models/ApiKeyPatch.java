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

import java.util.ArrayList;
import java.util.List;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class ApiKeyPatch {
    @JsonProperty private MaybeUnset<String> name;
    @JsonProperty private MaybeUnset<List<String>> scopes;

    public ApiKeyPatch() {}

    public ApiKeyPatch name(String name) {
        this.name = new MaybeUnset<>(name);
        return this;
    }

    /**
     * The API key's name. Omit to leave the current name unchanged.
     *
     * @return name
     */
    @javax.annotation.Nullable
    public String getName() {
        if (name == null) {
            return null;
        }
        return name.getValue();
    }

    public void setName(String name) {
        this.name = new MaybeUnset<>(name);
    }

    public ApiKeyPatch scopes(List<String> scopes) {
        this.scopes = new MaybeUnset<>(scopes);
        return this;
    }

    public ApiKeyPatch addScopesItem(String scopesItem) {
        if (this.scopes == null) {
            this.scopes = new MaybeUnset<>(new ArrayList<>());
        }
        this.scopes.getValue().add(scopesItem);

        return this;
    }

    /**
     * Limits what the API key can do. Each entry is a `resource:Action` scope, such as
     * `message:Read`. Set to null to make the key unrestricted. Omit to leave the current scopes
     * unchanged.
     *
     * @return scopes
     */
    @javax.annotation.Nullable
    public List<String> getScopes() {
        if (scopes == null) {
            return null;
        }
        return scopes.getValue();
    }

    public void setScopes(List<String> scopes) {
        this.scopes = new MaybeUnset<>(scopes);
    }

    /**
     * Create an instance of ApiKeyPatch given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of ApiKeyPatch
     * @throws JsonProcessingException if the JSON string is invalid with respect to ApiKeyPatch
     */
    public static ApiKeyPatch fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, ApiKeyPatch.class);
    }

    /**
     * Convert an instance of ApiKeyPatch to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
