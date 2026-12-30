// Package svix this file is @generated DO NOT EDIT
package models

type StreamEventTypeIn struct {
	Name         string   `json:"name"` // The event type's name
	Description  *string  `json:"description,omitempty"`
	FeatureFlags []string `json:"featureFlags,omitempty"`
	// Array value filter for feature flags.
	//
	// Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
	//
	// [docs]: https://docs.svix.com/array-value-filters
	FeatureFlagsQuery *string `json:"featureFlagsQuery,omitempty"`
	Deprecated        *bool   `json:"deprecated,omitempty"`
	Archived          *bool   `json:"archived,omitempty"`
}
