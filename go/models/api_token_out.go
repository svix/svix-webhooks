// Package svix this file is @generated DO NOT EDIT
package models

import "time"

type ApiTokenOut struct {
	Token     string     `json:"token"`               // The API key secret. This is only returned when the key is created.
	Id        string     `json:"id"`                  // The API key's ID.
	Name      *string    `json:"name,omitempty"`      // The API key's name.
	CreatedAt time.Time  `json:"createdAt"`           // When the API key was created.
	ExpiresAt *time.Time `json:"expiresAt,omitempty"` // When the API key expires. Null means it does not expire.
	Scopes    []string   `json:"scopes,omitempty"`    // The scopes assigned to this API key. Each scope is a `resource:Action` pair, such as `message:Read`. Null means the key is unrestricted.
}
