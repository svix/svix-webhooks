// Package svix this file is @generated DO NOT EDIT
package models

type AzureServiceBusSasAuthIn struct {
	SharedAccessKeyName string `json:"sharedAccessKeyName"` // The name of the Shared Access policy. The policy must have the `Send` claim.
	SharedAccessKey     string `json:"sharedAccessKey"`     // The primary or secondary key of the Shared Access policy.
}
