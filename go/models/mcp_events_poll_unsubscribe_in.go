// Package svix this file is @generated DO NOT EDIT
package models

type McpEventsPollUnsubscribeIn struct {
	Name      string          `json:"name"`                // The event that the polls were made for.
	Arguments *map[string]any `json:"arguments,omitempty"` // The filter arguments that the polls were made with.
	// The `subscriber` that the polls were made with. Omit it if the polls
	// didn't have one.
	Subscriber *string `json:"subscriber,omitempty"`
}
