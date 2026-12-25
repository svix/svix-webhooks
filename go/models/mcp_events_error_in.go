// Package svix this file is @generated DO NOT EDIT
package models

// A JSON-RPC error, as sent in MCP Events' `terminated` envelope.
type McpEventsErrorIn struct {
	// The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's
	// access was revoked.
	Code    int64  `json:"code"`
	Message string `json:"message"` // The error's message, e.g. `Forbidden`.
	// More information about the error, e.g.
	// `{"reason": "Access revoked"}`. Its JSON serialization must not be
	// larger than 4096 bytes.
	Data *map[string]any `json:"data,omitempty"`
}
