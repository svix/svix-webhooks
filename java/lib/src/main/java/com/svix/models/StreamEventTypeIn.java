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
public class StreamEventTypeIn {
    @JsonProperty private String name;
    @JsonProperty private String description;
    @JsonProperty private Set<String> featureFlags;
    @JsonProperty private String featureFlagsQuery;
    @JsonProperty private Boolean deprecated;
    @JsonProperty private Boolean archived;

    public StreamEventTypeIn() {}

    public StreamEventTypeIn name(String name) {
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

    public StreamEventTypeIn description(String description) {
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

    public StreamEventTypeIn featureFlags(Set<String> featureFlags) {
        this.featureFlags = featureFlags;
        return this;
    }

    public StreamEventTypeIn addFeatureFlagsItem(String featureFlagsItem) {
        if (this.featureFlags == null) {
            this.featureFlags = new LinkedHashSet<>();
        }
        this.featureFlags.add(featureFlagsItem);

        return this;
    }

    /**
     * Get featureFlags
     *
     * @return featureFlags
     */
    @javax.annotation.Nullable
    public Set<String> getFeatureFlags() {
        return featureFlags;
    }

    public void setFeatureFlags(Set<String> featureFlags) {
        this.featureFlags = featureFlags;
    }

    public StreamEventTypeIn featureFlagsQuery(String featureFlagsQuery) {
        this.featureFlagsQuery = featureFlagsQuery;
        return this;
    }

    /**
     * Array value filter for feature flags.
     *
     * <p>Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
     *
     * <p>[docs]: https://docs.svix.com/array-value-filters
     *
     * @return featureFlagsQuery
     */
    @javax.annotation.Nullable
    public String getFeatureFlagsQuery() {
        return featureFlagsQuery;
    }

    public void setFeatureFlagsQuery(String featureFlagsQuery) {
        this.featureFlagsQuery = featureFlagsQuery;
    }

    public StreamEventTypeIn deprecated(Boolean deprecated) {
        this.deprecated = deprecated;
        return this;
    }

    /**
     * Get deprecated
     *
     * @return deprecated
     */
    @javax.annotation.Nullable
    public Boolean getDeprecated() {
        return deprecated;
    }

    public void setDeprecated(Boolean deprecated) {
        this.deprecated = deprecated;
    }

    public StreamEventTypeIn archived(Boolean archived) {
        this.archived = archived;
        return this;
    }

    /**
     * Get archived
     *
     * @return archived
     */
    @javax.annotation.Nullable
    public Boolean getArchived() {
        return archived;
    }

    public void setArchived(Boolean archived) {
        this.archived = archived;
    }

    /**
     * Create an instance of StreamEventTypeIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of StreamEventTypeIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     StreamEventTypeIn
     */
    public static StreamEventTypeIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, StreamEventTypeIn.class);
    }

    /**
     * Convert an instance of StreamEventTypeIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
