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

import java.net.URI;
import java.util.LinkedHashSet;
import java.util.Set;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class ConnectorIn {
    @JsonProperty private String name;
    @JsonProperty private String uid;
    @JsonProperty private URI logo;
    @JsonProperty private String description;
    @JsonProperty private ConnectorKind kind;
    @JsonProperty private String instructions;
    @JsonProperty private Set<String> allowedEventTypes;
    @JsonProperty private String transformation;
    @JsonProperty private Set<String> featureFlags;
    @JsonProperty private String featureFlagsQuery;
    @JsonProperty private ConnectorProduct productType;

    public ConnectorIn() {}

    public ConnectorIn name(String name) {
        this.name = name;
        return this;
    }

    /**
     * Get name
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

    public ConnectorIn uid(String uid) {
        this.uid = uid;
        return this;
    }

    /**
     * The Connector's UID.
     *
     * @return uid
     */
    @javax.annotation.Nullable
    public String getUid() {
        return uid;
    }

    public void setUid(String uid) {
        this.uid = uid;
    }

    public ConnectorIn logo(URI logo) {
        this.logo = logo;
        return this;
    }

    /**
     * Get logo
     *
     * @return logo
     */
    @javax.annotation.Nullable
    public URI getLogo() {
        return logo;
    }

    public void setLogo(URI logo) {
        this.logo = logo;
    }

    public ConnectorIn description(String description) {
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

    public ConnectorIn kind(ConnectorKind kind) {
        this.kind = kind;
        return this;
    }

    /**
     * Get kind
     *
     * @return kind
     */
    @javax.annotation.Nullable
    public ConnectorKind getKind() {
        return kind;
    }

    public void setKind(ConnectorKind kind) {
        this.kind = kind;
    }

    public ConnectorIn instructions(String instructions) {
        this.instructions = instructions;
        return this;
    }

    /**
     * Get instructions
     *
     * @return instructions
     */
    @javax.annotation.Nullable
    public String getInstructions() {
        return instructions;
    }

    public void setInstructions(String instructions) {
        this.instructions = instructions;
    }

    public ConnectorIn allowedEventTypes(Set<String> allowedEventTypes) {
        this.allowedEventTypes = allowedEventTypes;
        return this;
    }

    public ConnectorIn addAllowedEventTypesItem(String allowedEventTypesItem) {
        if (this.allowedEventTypes == null) {
            this.allowedEventTypes = new LinkedHashSet<>();
        }
        this.allowedEventTypes.add(allowedEventTypesItem);

        return this;
    }

    /**
     * Get allowedEventTypes
     *
     * @return allowedEventTypes
     */
    @javax.annotation.Nullable
    public Set<String> getAllowedEventTypes() {
        return allowedEventTypes;
    }

    public void setAllowedEventTypes(Set<String> allowedEventTypes) {
        this.allowedEventTypes = allowedEventTypes;
    }

    public ConnectorIn transformation(String transformation) {
        this.transformation = transformation;
        return this;
    }

    /**
     * Get transformation
     *
     * @return transformation
     */
    @javax.annotation.Nonnull
    public String getTransformation() {
        return transformation;
    }

    public void setTransformation(String transformation) {
        this.transformation = transformation;
    }

    public ConnectorIn featureFlags(Set<String> featureFlags) {
        this.featureFlags = featureFlags;
        return this;
    }

    public ConnectorIn addFeatureFlagsItem(String featureFlagsItem) {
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

    public ConnectorIn featureFlagsQuery(String featureFlagsQuery) {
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

    public ConnectorIn productType(ConnectorProduct productType) {
        this.productType = productType;
        return this;
    }

    /**
     * Get productType
     *
     * @return productType
     */
    @javax.annotation.Nullable
    public ConnectorProduct getProductType() {
        return productType;
    }

    public void setProductType(ConnectorProduct productType) {
        this.productType = productType;
    }

    /**
     * Create an instance of ConnectorIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of ConnectorIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to ConnectorIn
     */
    public static ConnectorIn fromJson(String jsonString) throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, ConnectorIn.class);
    }

    /**
     * Convert an instance of ConnectorIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
