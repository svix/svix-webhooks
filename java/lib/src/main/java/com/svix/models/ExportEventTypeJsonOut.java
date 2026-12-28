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
public class ExportEventTypeJsonOut {
    @JsonProperty private Object openapiSchema;
    @JsonProperty private Boolean truncated;

    public ExportEventTypeJsonOut() {}

    public ExportEventTypeJsonOut openapiSchema(Object openapiSchema) {
        this.openapiSchema = openapiSchema;
        return this;
    }

    /**
     * The OpenAPI 3.x schema
     *
     * @return openapiSchema
     */
    @javax.annotation.Nonnull
    public Object getOpenapiSchema() {
        return openapiSchema;
    }

    public void setOpenapiSchema(Object openapiSchema) {
        this.openapiSchema = openapiSchema;
    }

    public ExportEventTypeJsonOut truncated(Boolean truncated) {
        this.truncated = truncated;
        return this;
    }

    /**
     * Was this result truncated due to the limit
     *
     * @return truncated
     */
    @javax.annotation.Nonnull
    public Boolean getTruncated() {
        return truncated;
    }

    public void setTruncated(Boolean truncated) {
        this.truncated = truncated;
    }

    /**
     * Create an instance of ExportEventTypeJsonOut given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of ExportEventTypeJsonOut
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     ExportEventTypeJsonOut
     */
    public static ExportEventTypeJsonOut fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, ExportEventTypeJsonOut.class);
    }

    /**
     * Convert an instance of ExportEventTypeJsonOut to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
