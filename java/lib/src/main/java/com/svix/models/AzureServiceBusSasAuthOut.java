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
public class AzureServiceBusSasAuthOut {
    @JsonProperty private String sharedAccessKeyName;

    public AzureServiceBusSasAuthOut() {}

    public AzureServiceBusSasAuthOut sharedAccessKeyName(String sharedAccessKeyName) {
        this.sharedAccessKeyName = sharedAccessKeyName;
        return this;
    }

    /**
     * Get sharedAccessKeyName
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

    /**
     * Create an instance of AzureServiceBusSasAuthOut given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of AzureServiceBusSasAuthOut
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     AzureServiceBusSasAuthOut
     */
    public static AzureServiceBusSasAuthOut fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, AzureServiceBusSasAuthOut.class);
    }

    /**
     * Convert an instance of AzureServiceBusSasAuthOut to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
