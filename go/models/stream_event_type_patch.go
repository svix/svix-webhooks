// Package svix this file is @generated DO NOT EDIT
package models

import (
	"encoding/json"

	"github.com/svix/svix-webhooks/v2/go/utils"
)

type StreamEventTypePatch struct {
	Description  utils.Nullable[string]   `json:"description"`
	FeatureFlags utils.Nullable[[]string] `json:"featureFlags"`
	// Array value filter for feature flags.
	//
	// Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
	//
	// [docs]: https://docs.svix.com/array-value-filters
	FeatureFlagsQuery utils.Nullable[string] `json:"featureFlagsQuery"`
	Deprecated        *bool                  `json:"deprecated,omitempty"`
	Archived          *bool                  `json:"archived,omitempty"`
}

func (o StreamEventTypePatch) MarshalJSON() ([]byte, error) {
	toSerialize := map[string]interface{}{}
	if o.Description.IsSet() {
		toSerialize["description"] = o.Description
	}
	if o.FeatureFlags.IsSet() {
		toSerialize["featureFlags"] = o.FeatureFlags
	}
	if o.FeatureFlagsQuery.IsSet() {
		toSerialize["featureFlagsQuery"] = o.FeatureFlagsQuery
	}
	if o.Deprecated != nil {
		toSerialize["deprecated"] = o.Deprecated
	}
	if o.Archived != nil {
		toSerialize["archived"] = o.Archived
	}
	return json.Marshal(toSerialize)
}
