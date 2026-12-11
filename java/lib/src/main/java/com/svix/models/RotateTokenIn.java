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
public class RotateTokenIn {
    @JsonProperty private Integer gracePeriodSeconds;

    public RotateTokenIn() {}

    public RotateTokenIn gracePeriodSeconds(Integer gracePeriodSeconds) {
        this.gracePeriodSeconds = gracePeriodSeconds;
        return this;
    }

    /**
     * How long the old token will be valid for, in seconds.
     *
     * <p>Valid values are between 0 (immediate expiry) and 7 days. The default is 24 hours.
     *
     * @return gracePeriodSeconds
     */
    @javax.annotation.Nullable
    public Integer getGracePeriodSeconds() {
        return gracePeriodSeconds;
    }

    public void setGracePeriodSeconds(Integer gracePeriodSeconds) {
        this.gracePeriodSeconds = gracePeriodSeconds;
    }

    /**
     * Create an instance of RotateTokenIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of RotateTokenIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to RotateTokenIn
     */
    public static RotateTokenIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, RotateTokenIn.class);
    }

    /**
     * Convert an instance of RotateTokenIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
