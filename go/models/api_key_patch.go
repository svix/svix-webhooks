// Package svix this file is @generated DO NOT EDIT
package models

import (
	"encoding/json"

	"github.com/svix/svix-webhooks/v2/go/utils"
)

type ApiKeyPatch struct {
	Name   utils.Nullable[string]   `json:"name"`   // The API key's name. Omit to leave the current name unchanged.
	Scopes utils.Nullable[[]string] `json:"scopes"` // Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Set to null to make the key unrestricted. Omit to leave the current scopes unchanged.
}

func (o ApiKeyPatch) MarshalJSON() ([]byte, error) {
	toSerialize := map[string]interface{}{}
	if o.Name.IsSet() {
		toSerialize["name"] = o.Name
	}
	if o.Scopes.IsSet() {
		toSerialize["scopes"] = o.Scopes
	}
	return json.Marshal(toSerialize)
}
