// Package svix this file is @generated DO NOT EDIT
package models

type EndpointUpsertIn struct {
	Url         string  `json:"url"`
	Description *string `json:"description,omitempty"`
	// Maximum messages per second to send to this endpoint.
	//
	// Outgoing messages will be throttled to this rate.
	ThrottleRate *uint16  `json:"throttleRate,omitempty"`
	Uid          *string  `json:"uid,omitempty"` // Optional unique identifier for the endpoint.
	Disabled     *bool    `json:"disabled,omitempty"`
	EventTypes   []string `json:"eventTypes,omitempty"`
	// List of message channels this endpoint listens to (omit for all).
	//
	// Mutually exclusive with `channels_query`.
	Channels []string `json:"channels,omitempty"`
	// Array value filter for message channels this endpoint listens to.
	//
	// Mutually exclusive with `channels`. See [docs] for the filter syntax.
	//
	// [docs]: https://docs.svix.com/array-value-filters
	ChannelsQuery *string            `json:"channelsQuery,omitempty"`
	Metadata      *map[string]string `json:"metadata,omitempty"`
}
