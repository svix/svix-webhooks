// Package svix this file is @generated DO NOT EDIT
package models

import (
	"encoding/json"

	"github.com/svix/svix-webhooks/v2/go/utils"
)

type AzureServiceBusConfigPatch struct {
	Namespace    utils.Nullable[string] `json:"namespace"`
	QueueOrTopic *string                `json:"queueOrTopic,omitempty"`
	Auth         *AzureServiceBusAuthIn `json:"auth,omitempty"`
	EndpointUrl  utils.Nullable[string] `json:"endpointUrl"`
}

func (o AzureServiceBusConfigPatch) MarshalJSON() ([]byte, error) {
	toSerialize := map[string]interface{}{}
	if o.Namespace.IsSet() {
		toSerialize["namespace"] = o.Namespace
	}
	if o.QueueOrTopic != nil {
		toSerialize["queueOrTopic"] = o.QueueOrTopic
	}
	if o.Auth != nil {
		toSerialize["auth"] = o.Auth
	}
	if o.EndpointUrl.IsSet() {
		toSerialize["endpointUrl"] = o.EndpointUrl
	}
	return json.Marshal(toSerialize)
}
