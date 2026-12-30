// Package svix this file is @generated DO NOT EDIT
package models

import "time"

// An event, in the format of an MCP Events `EventOccurrence`.
type McpEventOccurrenceOut struct {
	EventId   string         `json:"eventId"` // The `eventId` of the message, or the message's ID if it has none.
	Name      string         `json:"name"`    // The event type's name
	Timestamp time.Time      `json:"timestamp"`
	Data      map[string]any `json:"data"` // The payload of the message.
}
