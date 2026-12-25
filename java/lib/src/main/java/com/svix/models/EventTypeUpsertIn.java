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

import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class EventTypeUpsertIn {
    @JsonProperty private String description;
    @JsonProperty private Map<String, String> descriptionTranslations;
    @JsonProperty private Boolean archived;
    @JsonProperty private Boolean deprecated;
    @JsonProperty private Object schemas;
    @JsonProperty private Set<String> featureFlags;
    @JsonProperty private String featureFlagsQuery;
    @JsonProperty private String groupName;

    public EventTypeUpsertIn() {}

    public EventTypeUpsertIn description(String description) {
        this.description = description;
        return this;
    }

    /**
     * Get description
     *
     * @return description
     */
    @javax.annotation.Nonnull
    public String getDescription() {
        return description;
    }

    public void setDescription(String description) {
        this.description = description;
    }

    public EventTypeUpsertIn descriptionTranslations(Map<String, String> descriptionTranslations) {
        this.descriptionTranslations = descriptionTranslations;
        return this;
    }

    public EventTypeUpsertIn putDescriptionTranslationsItem(
            String key, String descriptionTranslationsItem) {
        if (this.descriptionTranslations == null) {
            this.descriptionTranslations = new HashMap<>();
        }
        this.descriptionTranslations.put(key, descriptionTranslationsItem);

        return this;
    }

    /**
     * Translated descriptions keyed by BCP 47 language tag.
     *
     * @return descriptionTranslations
     */
    @javax.annotation.Nullable
    public Map<String, String> getDescriptionTranslations() {
        return descriptionTranslations;
    }

    public void setDescriptionTranslations(Map<String, String> descriptionTranslations) {
        this.descriptionTranslations = descriptionTranslations;
    }

    public EventTypeUpsertIn archived(Boolean archived) {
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

    public EventTypeUpsertIn deprecated(Boolean deprecated) {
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

    public EventTypeUpsertIn schemas(Object schemas) {
        this.schemas = schemas;
        return this;
    }

    /**
     * The schema for the event type for a specific version as a JSON schema.
     *
     * @return schemas
     */
    @javax.annotation.Nullable
    public Object getSchemas() {
        return schemas;
    }

    public void setSchemas(Object schemas) {
        this.schemas = schemas;
    }

    public EventTypeUpsertIn featureFlags(Set<String> featureFlags) {
        this.featureFlags = featureFlags;
        return this;
    }

    public EventTypeUpsertIn addFeatureFlagsItem(String featureFlagsItem) {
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

    public EventTypeUpsertIn featureFlagsQuery(String featureFlagsQuery) {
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

    public EventTypeUpsertIn groupName(String groupName) {
        this.groupName = groupName;
        return this;
    }

    /**
     * The event type group's name
     *
     * @return groupName
     */
    @javax.annotation.Nullable
    public String getGroupName() {
        return groupName;
    }

    public void setGroupName(String groupName) {
        this.groupName = groupName;
    }

    /**
     * Create an instance of EventTypeUpsertIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of EventTypeUpsertIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     EventTypeUpsertIn
     */
    public static EventTypeUpsertIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, EventTypeUpsertIn.class);
    }

    /**
     * Convert an instance of EventTypeUpsertIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
