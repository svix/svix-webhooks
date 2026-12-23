// Package svix this file is @generated DO NOT EDIT
package models

type McpEventsUnsubscribeIn struct {
	Name string `json:"name"` // The event the subscription was made for.
	// The filter arguments the subscription was made with, as given to
	// `events/subscribe`. See [Stop a subscription](https://developers.openai.com/plugins/build/mcp-events#stop-a-subscription)
	// in OpenAI's MCP Events docs.
	Arguments *map[string]any                `json:"arguments,omitempty"`
	Delivery  McpEventsUnsubscribeDeliveryIn `json:"delivery"`
	// Tells the subscriber that its subscription ended, for subscriptions
	// that end on the server's side, e.g. because a user removed it or its
	// access was revoked. Omit it when forwarding an `events/unsubscribe`
	// request, since the subscriber ended the subscription itself.
	//
	// The subscription is deleted, then a signed `{"type": "terminated",
	// "error": ...}` envelope with this error is sent to its callback URL.
	// See [Subscription termination](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/3415-events-extension.md#subscription-termination)
	Terminate *McpEventsErrorIn `json:"terminate,omitempty"`
}
