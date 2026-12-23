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

import java.time.OffsetDateTime;
import java.util.ArrayList;
import java.util.List;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class ApiKeyCensoredOut {
    @JsonProperty private String censoredToken;
    @JsonProperty private String id;
    @JsonProperty private String name;
    @JsonProperty private OffsetDateTime createdAt;
    @JsonProperty private OffsetDateTime expiresAt;
    @JsonProperty private List<String> scopes;

    public ApiKeyCensoredOut() {}

    public ApiKeyCensoredOut censoredToken(String censoredToken) {
        this.censoredToken = censoredToken;
        return this;
    }

    /**
     * A censored copy of the API key.
     *
     * @return censoredToken
     */
    @javax.annotation.Nonnull
    public String getCensoredToken() {
        return censoredToken;
    }

    public void setCensoredToken(String censoredToken) {
        this.censoredToken = censoredToken;
    }

    public ApiKeyCensoredOut id(String id) {
        this.id = id;
        return this;
    }

    /**
     * The API key's ID.
     *
     * @return id
     */
    @javax.annotation.Nonnull
    public String getId() {
        return id;
    }

    public void setId(String id) {
        this.id = id;
    }

    public ApiKeyCensoredOut name(String name) {
        this.name = name;
        return this;
    }

    /**
     * The API key's name.
     *
     * @return name
     */
    @javax.annotation.Nullable
    public String getName() {
        return name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public ApiKeyCensoredOut createdAt(OffsetDateTime createdAt) {
        this.createdAt = createdAt;
        return this;
    }

    /**
     * When the API key was created.
     *
     * @return createdAt
     */
    @javax.annotation.Nonnull
    public OffsetDateTime getCreatedAt() {
        return createdAt;
    }

    public void setCreatedAt(OffsetDateTime createdAt) {
        this.createdAt = createdAt;
    }

    public ApiKeyCensoredOut expiresAt(OffsetDateTime expiresAt) {
        this.expiresAt = expiresAt;
        return this;
    }

    /**
     * When the API key expires. Null means it does not expire.
     *
     * @return expiresAt
     */
    @javax.annotation.Nullable
    public OffsetDateTime getExpiresAt() {
        return expiresAt;
    }

    public void setExpiresAt(OffsetDateTime expiresAt) {
        this.expiresAt = expiresAt;
    }

    public ApiKeyCensoredOut scopes(List<String> scopes) {
        this.scopes = scopes;
        return this;
    }

    public ApiKeyCensoredOut addScopesItem(String scopesItem) {
        if (this.scopes == null) {
            this.scopes = new ArrayList<>();
        }
        this.scopes.add(scopesItem);

        return this;
    }

    /**
     * The scopes assigned to this API key. Each scope is a `resource:Action` pair, such as
     * `message:Read`. Null means the key is unrestricted.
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
     * Create an instance of ApiKeyCensoredOut given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of ApiKeyCensoredOut
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     ApiKeyCensoredOut
     */
    public static ApiKeyCensoredOut fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, ApiKeyCensoredOut.class);
    }

    /**
     * Convert an instance of ApiKeyCensoredOut to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
