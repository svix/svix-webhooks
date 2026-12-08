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

import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class EventTypePatch {
    @JsonProperty private String description;
    @JsonProperty private MaybeUnset<Map<String, String>> descriptionTranslations;
    @JsonProperty private Boolean archived;
    @JsonProperty private Boolean deprecated;
    @JsonProperty private MaybeUnset<Object> schemas;
    @JsonProperty private MaybeUnset<Set<String>> featureFlags;
    @JsonProperty private MaybeUnset<String> featureFlagsQuery;
    @JsonProperty private MaybeUnset<String> groupName;

    public EventTypePatch() {}

    public EventTypePatch description(String description) {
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

    public EventTypePatch descriptionTranslations(Map<String, String> descriptionTranslations) {
        this.descriptionTranslations = new MaybeUnset<>(descriptionTranslations);
        return this;
    }

    public EventTypePatch putDescriptionTranslationsItem(
            String key, String descriptionTranslationsItem) {
        if (this.descriptionTranslations == null) {
            this.descriptionTranslations = new MaybeUnset<>(new HashMap<>());
        }
        this.descriptionTranslations.getValue().put(key, descriptionTranslationsItem);

        return this;
    }

    /**
     * Translated descriptions keyed by BCP 47 language tag.
     *
     * @return descriptionTranslations
     */
    @javax.annotation.Nullable
    public Map<String, String> getDescriptionTranslations() {
        if (descriptionTranslations == null) {
            return null;
        }
        return descriptionTranslations.getValue();
    }

    public void setDescriptionTranslations(Map<String, String> descriptionTranslations) {
        this.descriptionTranslations = new MaybeUnset<>(descriptionTranslations);
    }

    public EventTypePatch archived(Boolean archived) {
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

    public EventTypePatch deprecated(Boolean deprecated) {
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

    public EventTypePatch schemas(Object schemas) {
        this.schemas = new MaybeUnset<>(schemas);
        return this;
    }

    /**
     * Get schemas
     *
     * @return schemas
     */
    @javax.annotation.Nullable
    public Object getSchemas() {
        if (schemas == null) {
            return null;
        }
        return schemas.getValue();
    }

    public void setSchemas(Object schemas) {
        this.schemas = new MaybeUnset<>(schemas);
    }

    public EventTypePatch featureFlags(Set<String> featureFlags) {
        this.featureFlags = new MaybeUnset<>(featureFlags);
        return this;
    }

    public EventTypePatch addFeatureFlagsItem(String featureFlagsItem) {
        if (this.featureFlags == null) {
            this.featureFlags = new MaybeUnset<>(new LinkedHashSet<>());
        }
        this.featureFlags.getValue().add(featureFlagsItem);

        return this;
    }

    /**
     * Get featureFlags
     *
     * @return featureFlags
     */
    @javax.annotation.Nullable
    public Set<String> getFeatureFlags() {
        if (featureFlags == null) {
            return null;
        }
        return featureFlags.getValue();
    }

    public void setFeatureFlags(Set<String> featureFlags) {
        this.featureFlags = new MaybeUnset<>(featureFlags);
    }

    public EventTypePatch featureFlagsQuery(String featureFlagsQuery) {
        this.featureFlagsQuery = new MaybeUnset<>(featureFlagsQuery);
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
        if (featureFlagsQuery == null) {
            return null;
        }
        return featureFlagsQuery.getValue();
    }

    public void setFeatureFlagsQuery(String featureFlagsQuery) {
        this.featureFlagsQuery = new MaybeUnset<>(featureFlagsQuery);
    }

    public EventTypePatch groupName(String groupName) {
        this.groupName = new MaybeUnset<>(groupName);
        return this;
    }

    /**
     * The event type group's name
     *
     * @return groupName
     */
    @javax.annotation.Nullable
    public String getGroupName() {
        if (groupName == null) {
            return null;
        }
        return groupName.getValue();
    }

    public void setGroupName(String groupName) {
        this.groupName = new MaybeUnset<>(groupName);
    }

    /**
     * Create an instance of EventTypePatch given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of EventTypePatch
     * @throws JsonProcessingException if the JSON string is invalid with respect to EventTypePatch
     */
    public static EventTypePatch fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, EventTypePatch.class);
    }

    /**
     * Convert an instance of EventTypePatch to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
