// Package svix this file is @generated DO NOT EDIT
package models

// Configuration for an Azure Service Bus sink.
//
// Messages are sent with the Service Bus REST API.
type AzureServiceBusConfigIn struct {
	// The Service Bus namespace name, e.g. `my-namespace` for
	// `my-namespace.servicebus.windows.net`.
	//
	// Exactly one of `namespace` and `endpointUrl` must be set.
	Namespace    *string               `json:"namespace,omitempty"`
	QueueOrTopic string                `json:"queueOrTopic"` // The name of the queue or topic to send messages to, without a trailing `/messages`.
	Auth         AzureServiceBusAuthIn `json:"auth"`         // How to authenticate with Service Bus.
	// The URL of the namespace, for namespaces not at
	// `https://{namespace}.servicebus.windows.net`, e.g. in national clouds.
	//
	// Exactly one of `namespace` and `endpointUrl` must be set.
	EndpointUrl *string `json:"endpointUrl,omitempty"`
}
