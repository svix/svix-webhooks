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
public class AzureServiceBusSasAuthIn {
    @JsonProperty private String sharedAccessKeyName;
    @JsonProperty private String sharedAccessKey;

    public AzureServiceBusSasAuthIn() {}

    public AzureServiceBusSasAuthIn sharedAccessKeyName(String sharedAccessKeyName) {
        this.sharedAccessKeyName = sharedAccessKeyName;
        return this;
    }

    /**
     * The name of the Shared Access policy. The policy must have the `Send` claim.
     *
     * @return sharedAccessKeyName
     */
    @javax.annotation.Nonnull
    public String getSharedAccessKeyName() {
        return sharedAccessKeyName;
    }

    public void setSharedAccessKeyName(String sharedAccessKeyName) {
        this.sharedAccessKeyName = sharedAccessKeyName;
    }

    public AzureServiceBusSasAuthIn sharedAccessKey(String sharedAccessKey) {
        this.sharedAccessKey = sharedAccessKey;
        return this;
    }

    /**
     * The primary or secondary key of the Shared Access policy.
     *
     * @return sharedAccessKey
     */
    @javax.annotation.Nonnull
    public String getSharedAccessKey() {
        return sharedAccessKey;
    }

    public void setSharedAccessKey(String sharedAccessKey) {
        this.sharedAccessKey = sharedAccessKey;
    }

    /**
     * Create an instance of AzureServiceBusSasAuthIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of AzureServiceBusSasAuthIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     AzureServiceBusSasAuthIn
     */
    public static AzureServiceBusSasAuthIn fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, AzureServiceBusSasAuthIn.class);
    }

    /**
     * Convert an instance of AzureServiceBusSasAuthIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
