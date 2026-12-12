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

import java.net.URI;
import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class EndpointPatch {
    @JsonProperty private String description;
    @JsonProperty private MaybeUnset<Short> throttleRate;
    @JsonProperty private MaybeUnset<String> uid;
    @JsonProperty private URI url;
    @JsonProperty private Boolean disabled;
    @JsonProperty private MaybeUnset<Set<String>> eventTypes;
    @JsonProperty private MaybeUnset<Set<String>> channels;
    @JsonProperty private MaybeUnset<String> channelsQuery;
    @JsonProperty private Map<String, String> metadata;

    public EndpointPatch() {}

    public EndpointPatch description(String description) {
        this.description = description;
        return this;
    }

    /**
     * Get description
     *
     * @return description
     */
    @javax.annotation.Nullable
    public String getDescription() {
        return description;
    }

    public void setDescription(String description) {
        this.description = description;
    }

    public EndpointPatch throttleRate(Short throttleRate) {
        this.throttleRate = new MaybeUnset<>(throttleRate);
        return this;
    }

    /**
     * Maximum messages per second to send to this endpoint.
     *
     * <p>Outgoing messages will be throttled to this rate.
     *
     * @return throttleRate
     */
    @javax.annotation.Nullable
    public Short getThrottleRate() {
        if (throttleRate == null) {
            return null;
        }
        return throttleRate.getValue();
    }

    public void setThrottleRate(Short throttleRate) {
        this.throttleRate = new MaybeUnset<>(throttleRate);
    }

    public EndpointPatch uid(String uid) {
        this.uid = new MaybeUnset<>(uid);
        return this;
    }

    /**
     * The Endpoint's UID.
     *
     * @return uid
     */
    @javax.annotation.Nullable
    public String getUid() {
        if (uid == null) {
            return null;
        }
        return uid.getValue();
    }

    public void setUid(String uid) {
        this.uid = new MaybeUnset<>(uid);
    }

    public EndpointPatch url(URI url) {
        this.url = url;
        return this;
    }

    /**
     * Get url
     *
     * @return url
     */
    @javax.annotation.Nullable
    public URI getUrl() {
        return url;
    }

    public void setUrl(URI url) {
        this.url = url;
    }

    public EndpointPatch disabled(Boolean disabled) {
        this.disabled = disabled;
        return this;
    }

    /**
     * Get disabled
     *
     * @return disabled
     */
    @javax.annotation.Nullable
    public Boolean getDisabled() {
        return disabled;
    }

    public void setDisabled(Boolean disabled) {
        this.disabled = disabled;
    }

    public EndpointPatch eventTypes(Set<String> eventTypes) {
        this.eventTypes = new MaybeUnset<>(eventTypes);
        return this;
    }

    public EndpointPatch addEventTypesItem(String eventTypesItem) {
        if (this.eventTypes == null) {
            this.eventTypes = new MaybeUnset<>(new LinkedHashSet<>());
        }
        this.eventTypes.getValue().add(eventTypesItem);

        return this;
    }

    /**
     * Get eventTypes
     *
     * @return eventTypes
     */
    @javax.annotation.Nullable
    public Set<String> getEventTypes() {
        if (eventTypes == null) {
            return null;
        }
        return eventTypes.getValue();
    }

    public void setEventTypes(Set<String> eventTypes) {
        this.eventTypes = new MaybeUnset<>(eventTypes);
    }

    public EndpointPatch channels(Set<String> channels) {
        this.channels = new MaybeUnset<>(channels);
        return this;
    }

    public EndpointPatch addChannelsItem(String channelsItem) {
        if (this.channels == null) {
            this.channels = new MaybeUnset<>(new LinkedHashSet<>());
        }
        this.channels.getValue().add(channelsItem);

        return this;
    }

    /**
     * List of message channels this endpoint listens to (omit for all).
     *
     * <p>Mutually exclusive with `channels_query`.
     *
     * @return channels
     */
    @javax.annotation.Nullable
    public Set<String> getChannels() {
        if (channels == null) {
            return null;
        }
        return channels.getValue();
    }

    public void setChannels(Set<String> channels) {
        this.channels = new MaybeUnset<>(channels);
    }

    public EndpointPatch channelsQuery(String channelsQuery) {
        this.channelsQuery = new MaybeUnset<>(channelsQuery);
        return this;
    }

    /**
     * Array value filter for message channels this endpoint listens to.
     *
     * <p>Mutually exclusive with `channels`. See [docs] for the filter syntax.
     *
     * <p>[docs]: https://docs.svix.com/array-value-filters
     *
     * @return channelsQuery
     */
    @javax.annotation.Nullable
    public String getChannelsQuery() {
        if (channelsQuery == null) {
            return null;
        }
        return channelsQuery.getValue();
    }

    public void setChannelsQuery(String channelsQuery) {
        this.channelsQuery = new MaybeUnset<>(channelsQuery);
    }

    public EndpointPatch metadata(Map<String, String> metadata) {
        this.metadata = metadata;
        return this;
    }

    public EndpointPatch putMetadataItem(String key, String metadataItem) {
        if (this.metadata == null) {
            this.metadata = new HashMap<>();
        }
        this.metadata.put(key, metadataItem);

        return this;
    }

    /**
     * Get metadata
     *
     * @return metadata
     */
    @javax.annotation.Nullable
    public Map<String, String> getMetadata() {
        return metadata;
    }

    public void setMetadata(Map<String, String> metadata) {
        this.metadata = metadata;
    }

    /**
     * Create an instance of EndpointPatch given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of EndpointPatch
     * @throws JsonProcessingException if the JSON string is invalid with respect to EndpointPatch
     */
    public static EndpointPatch fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, EndpointPatch.class);
    }

    /**
     * Convert an instance of EndpointPatch to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
