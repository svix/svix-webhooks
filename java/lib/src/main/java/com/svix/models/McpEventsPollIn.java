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

import java.util.LinkedHashSet;
import java.util.Set;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class McpEventsPollIn {
    @JsonProperty private String name;
    @JsonProperty private Object arguments;
    @JsonProperty private String cursor;
    @JsonProperty private Long maxAgeMs;
    @JsonProperty private Short maxEvents;
    @JsonProperty private String subscriber;
    @JsonProperty private Long ttlMs;
    @JsonProperty private Set<String> channels;

    public McpEventsPollIn() {}

    public McpEventsPollIn name(String name) {
        this.name = name;
        return this;
    }

    /**
     * The event to poll. It must be an existing event type.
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

    public McpEventsPollIn arguments(Object arguments) {
        this.arguments = arguments;
        return this;
    }

    /**
     * The filter arguments of the `events/poll` request, as described by the event's `inputSchema`.
     * Together with `name` and `subscriber` they identify the subscription.
     *
     * <p>They're stored in the polling endpoint's `mcpEventArguments` metadata, but aren't used to
     * filter messages; use `channels` for that.
     *
     * @return arguments
     */
    @javax.annotation.Nullable
    public Object getArguments() {
        return arguments;
    }

    public void setArguments(Object arguments) {
        this.arguments = arguments;
    }

    public McpEventsPollIn cursor(String cursor) {
        this.cursor = cursor;
        return this;
    }

    /**
     * The `cursor` of the previous poll's response. Omit it or set it to `null` on the first poll.
     *
     * <p>Without a cursor, the poll returns no events. The cursor of its response starts with the
     * next event. Send the cursor of each response in the next poll. If a response is lost, poll
     * again with the previous cursor to get the same events.
     *
     * <p>If Svix didn't return the cursor for this subscription, the poll starts with the next
     * event and sets `truncated` in the response. Such a cursor is, for example, a cursor of a
     * deleted subscription.
     *
     * @return cursor
     */
    @javax.annotation.Nullable
    public String getCursor() {
        return cursor;
    }

    public void setCursor(String cursor) {
        this.cursor = cursor;
    }

    public McpEventsPollIn maxAgeMs(Long maxAgeMs) {
        this.maxAgeMs = maxAgeMs;
        return this;
    }

    /**
     * Only return events that are at most this old, in milliseconds. The age of a scheduled message
     * starts at its `deliverAt`. This has no effect without a cursor.
     *
     * @return maxAgeMs
     */
    @javax.annotation.Nullable
    public Long getMaxAgeMs() {
        return maxAgeMs;
    }

    public void setMaxAgeMs(Long maxAgeMs) {
        this.maxAgeMs = maxAgeMs;
    }

    public McpEventsPollIn maxEvents(Short maxEvents) {
        this.maxEvents = maxEvents;
        return this;
    }

    /**
     * The maximum number of events to return. The default is 50.
     *
     * @return maxEvents
     */
    @javax.annotation.Nullable
    public Short getMaxEvents() {
        return maxEvents;
    }

    public void setMaxEvents(Short maxEvents) {
        this.maxEvents = maxEvents;
    }

    public McpEventsPollIn subscriber(String subscriber) {
        this.subscriber = subscriber;
        return this;
    }

    /**
     * Identifies the subscriber, for example the principal of the MCP client. Subscribers that poll
     * the same event with the same arguments each get all events.
     *
     * @return subscriber
     */
    @javax.annotation.Nullable
    public String getSubscriber() {
        return subscriber;
    }

    public void setSubscriber(String subscriber) {
        this.subscriber = subscriber;
    }

    public McpEventsPollIn ttlMs(Long ttlMs) {
        this.ttlMs = ttlMs;
        return this;
    }

    /**
     * How long the subscription lasts after the last poll, in milliseconds. Omit for the default of
     * 7 days, or set to `null` for a subscription that never expires. Svix doesn't keep events for
     * a subscription that expired.
     *
     * <p>A poll never makes the lifetime of a subscription shorter. If polls send different values,
     * the subscription lasts until the latest expiry. After a poll sends `null`, only an
     * unsubscribe ends the subscription.
     *
     * @return ttlMs
     */
    @javax.annotation.Nullable
    public Long getTtlMs() {
        return ttlMs;
    }

    public void setTtlMs(Long ttlMs) {
        this.ttlMs = ttlMs;
    }

    public McpEventsPollIn channels(Set<String> channels) {
        this.channels = channels;
        return this;
    }

    public McpEventsPollIn addChannelsItem(String channelsItem) {
        if (this.channels == null) {
            this.channels = new LinkedHashSet<>();
        }
        this.channels.add(channelsItem);

        return this;
    }

    /**
     * Only return messages with one of these channels, for example ones derived from `arguments`.
     * Omit to return all messages of the event type.
     *
     * <p>The channels of a subscription can't change. Each poll of a subscription must send the
     * channels of its first poll.
     *
     * @return channels
     */
    @javax.annotation.Nullable
    public Set<String> getChannels() {
        return channels;
    }

    public void setChannels(Set<String> channels) {
        this.channels = channels;
    }

    /**
     * Create an instance of McpEventsPollIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of McpEventsPollIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to McpEventsPollIn
     */
    public static McpEventsPollIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, McpEventsPollIn.class);
    }

    /**
     * Convert an instance of McpEventsPollIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
