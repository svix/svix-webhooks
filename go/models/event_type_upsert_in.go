// Package svix this file is @generated DO NOT EDIT
package models

type EventTypeUpsertIn struct {
	Description             string             `json:"description"`
	DescriptionTranslations *map[string]string `json:"descriptionTranslations,omitempty"` // Translated descriptions keyed by BCP 47 language tag.
	Archived                *bool              `json:"archived,omitempty"`
	Deprecated              *bool              `json:"deprecated,omitempty"`
	Schemas                 *map[string]any    `json:"schemas,omitempty"` // The schema for the event type for a specific version as a JSON schema.
	FeatureFlags            []string           `json:"featureFlags,omitempty"`
	// Array value filter for feature flags.
	//
	// Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
	//
	// [docs]: https://docs.svix.com/array-value-filters
	FeatureFlagsQuery *string `json:"featureFlagsQuery,omitempty"`
	GroupName         *string `json:"groupName,omitempty"` // The event type group's name
}
