// Package svix this file is @generated DO NOT EDIT
package models

type McpEventsUnsubscribeOut struct {
	// Whether the subscriber acknowledged the `terminated` envelope with a
	// 2xx response. Always `false` if `terminate` wasn't set or the
	// subscription doesn't exist.
	TerminatedDelivered *bool `json:"terminatedDelivered,omitempty"`
}
