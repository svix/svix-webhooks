// Package svix this file is @generated DO NOT EDIT
package models

type AzureServiceBusConfigOut struct {
	Namespace    *string                `json:"namespace,omitempty"`
	QueueOrTopic string                 `json:"queueOrTopic"`
	Auth         AzureServiceBusAuthOut `json:"auth"`
	EndpointUrl  *string                `json:"endpointUrl,omitempty"`
}
