// Package svix this file is @generated DO NOT EDIT
package models

type ApiKeyIn struct {
	Name   string   `json:"name"`             // The API key's name.
	Scopes []string `json:"scopes,omitempty"` // Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Omit this field or set it to null for unrestricted access.
}
