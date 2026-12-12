// Package svix this file is @generated DO NOT EDIT
package models

import (
	"encoding/json"

	"github.com/svix/svix-webhooks/v2/go/utils"
)

type EndpointPatch struct {
	Description *string `json:"description,omitempty"`
	// Maximum messages per second to send to this endpoint.
	//
	// Outgoing messages will be throttled to this rate.
	ThrottleRate utils.Nullable[uint16]   `json:"throttleRate"`
	Uid          utils.Nullable[string]   `json:"uid"` // The Endpoint's UID.
	Url          *string                  `json:"url,omitempty"`
	Disabled     *bool                    `json:"disabled,omitempty"`
	EventTypes   utils.Nullable[[]string] `json:"eventTypes"`
	// List of message channels this endpoint listens to (omit for all).
	//
	// Mutually exclusive with `channels_query`.
	Channels utils.Nullable[[]string] `json:"channels"`
	// Array value filter for message channels this endpoint listens to.
	//
	// Mutually exclusive with `channels`. See [docs] for the filter syntax.
	//
	// [docs]: https://docs.svix.com/array-value-filters
	ChannelsQuery utils.Nullable[string] `json:"channelsQuery"`
	Metadata      *map[string]string     `json:"metadata,omitempty"`
}

func (o EndpointPatch) MarshalJSON() ([]byte, error) {
	toSerialize := map[string]interface{}{}
	if o.Description != nil {
		toSerialize["description"] = o.Description
	}
	if o.ThrottleRate.IsSet() {
		toSerialize["throttleRate"] = o.ThrottleRate
	}
	if o.Uid.IsSet() {
		toSerialize["uid"] = o.Uid
	}
	if o.Url != nil {
		toSerialize["url"] = o.Url
	}
	if o.Disabled != nil {
		toSerialize["disabled"] = o.Disabled
	}
	if o.EventTypes.IsSet() {
		toSerialize["eventTypes"] = o.EventTypes
	}
	if o.Channels.IsSet() {
		toSerialize["channels"] = o.Channels
	}
	if o.ChannelsQuery.IsSet() {
		toSerialize["channelsQuery"] = o.ChannelsQuery
	}
	if o.Metadata != nil {
		toSerialize["metadata"] = o.Metadata
	}
	return json.Marshal(toSerialize)
}
