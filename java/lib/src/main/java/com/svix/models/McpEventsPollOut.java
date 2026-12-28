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
public class McpEventsPollOut {
    @JsonProperty private String id;
    @JsonProperty private List<McpEventOccurrenceOut> events;
    @JsonProperty private String cursor;
    @JsonProperty private Boolean truncated;
    @JsonProperty private Boolean hasMore;
    @JsonProperty private Long nextPollMs;

    public McpEventsPollOut() {}

    public McpEventsPollOut id(String id) {
        this.id = id;
        return this;
    }

    /**
     * The subscription's ID, which is also the UID of its polling endpoint.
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

    public McpEventsPollOut events(List<McpEventOccurrenceOut> events) {
        this.events = events;
        return this;
    }

    public McpEventsPollOut addEventsItem(McpEventOccurrenceOut eventsItem) {
        if (this.events == null) {
            this.events = new ArrayList<>();
        }
        this.events.add(eventsItem);

        return this;
    }

    /**
     * Get events
     *
     * @return events
     */
    @javax.annotation.Nonnull
    public List<McpEventOccurrenceOut> getEvents() {
        return events;
    }

    public void setEvents(List<McpEventOccurrenceOut> events) {
        this.events = events;
    }

    public McpEventsPollOut cursor(String cursor) {
        this.cursor = cursor;
        return this;
    }

    /**
     * Send this as `cursor` in the next poll. It can be different from the request's cursor, also
     * if the response has no events.
     *
     * @return cursor
     */
    @javax.annotation.Nonnull
    public String getCursor() {
        return cursor;
    }

    public void setCursor(String cursor) {
        this.cursor = cursor;
    }

    public McpEventsPollOut truncated(Boolean truncated) {
        this.truncated = truncated;
        return this;
    }

    /**
     * Whether Svix skipped events after the request's cursor. The causes are: `maxAgeMs`, an
     * expired or deleted subscription, an event whose payload was deleted, or events that Svix no
     * longer keeps. If Svix can't know whether it skipped events, this is also `true`.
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

    public McpEventsPollOut hasMore(Boolean hasMore) {
        this.hasMore = hasMore;
        return this;
    }

    /**
     * Whether more events are available now. If `true`, poll again at once.
     *
     * @return hasMore
     */
    @javax.annotation.Nonnull
    public Boolean getHasMore() {
        return hasMore;
    }

    public void setHasMore(Boolean hasMore) {
        this.hasMore = hasMore;
    }

    public McpEventsPollOut nextPollMs(Long nextPollMs) {
        this.nextPollMs = nextPollMs;
        return this;
    }

    /**
     * How long to wait before the next poll, in milliseconds, if `hasMore` is `false`.
     *
     * @return nextPollMs
     */
    @javax.annotation.Nonnull
    public Long getNextPollMs() {
        return nextPollMs;
    }

    public void setNextPollMs(Long nextPollMs) {
        this.nextPollMs = nextPollMs;
    }

    /**
     * Create an instance of McpEventsPollOut given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of McpEventsPollOut
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     McpEventsPollOut
     */
    public static McpEventsPollOut fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, McpEventsPollOut.class);
    }

    /**
     * Convert an instance of McpEventsPollOut to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
