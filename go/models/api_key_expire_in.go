// Package svix this file is @generated DO NOT EDIT
package models

type ApiKeyExpireIn struct {
	Expiry *int32 `json:"expiry,omitempty"` // How many seconds until the API key is expired. Set to 0 to expire it immediately.
}
