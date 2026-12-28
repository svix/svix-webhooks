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

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class McpEventOccurrenceOut {
    @JsonProperty private String eventId;
    @JsonProperty private String name;
    @JsonProperty private OffsetDateTime timestamp;
    @JsonProperty private Object data;

    public McpEventOccurrenceOut() {}

    public McpEventOccurrenceOut eventId(String eventId) {
        this.eventId = eventId;
        return this;
    }

    /**
     * The `eventId` of the message, or the message's ID if it has none.
     *
     * @return eventId
     */
    @javax.annotation.Nonnull
    public String getEventId() {
        return eventId;
    }

    public void setEventId(String eventId) {
        this.eventId = eventId;
    }

    public McpEventOccurrenceOut name(String name) {
        this.name = name;
        return this;
    }

    /**
     * The event type's name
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

    public McpEventOccurrenceOut timestamp(OffsetDateTime timestamp) {
        this.timestamp = timestamp;
        return this;
    }

    /**
     * Get timestamp
     *
     * @return timestamp
     */
    @javax.annotation.Nonnull
    public OffsetDateTime getTimestamp() {
        return timestamp;
    }

    public void setTimestamp(OffsetDateTime timestamp) {
        this.timestamp = timestamp;
    }

    public McpEventOccurrenceOut data(Object data) {
        this.data = data;
        return this;
    }

    /**
     * The payload of the message.
     *
     * @return data
     */
    @javax.annotation.Nonnull
    public Object getData() {
        return data;
    }

    public void setData(Object data) {
        this.data = data;
    }

    /**
     * Create an instance of McpEventOccurrenceOut given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of McpEventOccurrenceOut
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     McpEventOccurrenceOut
     */
    public static McpEventOccurrenceOut fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, McpEventOccurrenceOut.class);
    }

    /**
     * Convert an instance of McpEventOccurrenceOut to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
