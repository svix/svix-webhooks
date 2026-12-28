// Package svix this file is @generated DO NOT EDIT
package models

type McpEventsPollOut struct {
	Id     string                  `json:"id"` // The subscription's ID, which is also the UID of its polling endpoint.
	Events []McpEventOccurrenceOut `json:"events"`
	// Send this as `cursor` in the next poll. It can be different from the
	// request's cursor, also if the response has no events.
	Cursor string `json:"cursor"`
	// Whether Svix skipped events after the request's cursor. The causes are:
	// `maxAgeMs`, an expired or deleted subscription, an event whose payload
	// was deleted, or events that Svix no longer keeps. If Svix can't know
	// whether it skipped events, this is also `true`.
	Truncated bool `json:"truncated"`
	HasMore   bool `json:"hasMore"` // Whether more events are available now. If `true`, poll again at once.
	// How long to wait before the next poll, in milliseconds, if `hasMore`
	// is `false`.
	NextPollMs uint64 `json:"nextPollMs"`
}
