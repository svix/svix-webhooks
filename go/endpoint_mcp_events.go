// Package svix this file is @generated DO NOT EDIT
package svix

import (
	"context"

	"github.com/svix/svix-webhooks/v2/go/internal"
	"github.com/svix/svix-webhooks/v2/go/models"
)

type EndpointMcpEvents struct {
	client *internal.SvixHttpClient
}

func newEndpointMcpEvents(client *internal.SvixHttpClient) EndpointMcpEvents {
	return EndpointMcpEvents{client}
}

type EndpointMcpEventsSubscribeOptions struct {
	IdempotencyKey *string
}

type EndpointMcpEventsUnsubscribeOptions struct {
	IdempotencyKey *string
}

type EndpointMcpEventsPollUnsubscribeOptions struct {
	IdempotencyKey *string
}

type EndpointMcpEventsPollOptions struct {
	IdempotencyKey *string
}

// Create or refresh an MCP Events subscription.
func (endpointMcpEvents EndpointMcpEvents) Subscribe(
	ctx context.Context,
	appId string,
	mcpEventsSubscribeIn models.McpEventsSubscribeIn,
	o *EndpointMcpEventsSubscribeOptions,
) (*models.McpEventsSubscribeOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := EndpointMcpEventsSubscribeOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.McpEventsSubscribeIn, models.McpEventsSubscribeOut](
		ctx,
		endpointMcpEvents.client,
		"POST",
		"/api/v1/app/{app_id}/mcp-events/subscribe",
		pathMap,
		nil,
		headerMap,
		&mcpEventsSubscribeIn,
	)
}

// Stop an MCP Events subscription.
//
// Forward an MCP server's `events/unsubscribe` requests here. The
// subscription's endpoint is deleted. Unsubscribing from a subscription that
// doesn't exist succeeds, so this can be repeated.
//
// To end a subscription on the server's side, e.g. when a user removes it,
// set `terminate` to also tell the subscriber that it ended. The response's
// `terminatedDelivered` says whether the subscriber acknowledged it.
func (endpointMcpEvents EndpointMcpEvents) Unsubscribe(
	ctx context.Context,
	appId string,
	mcpEventsUnsubscribeIn models.McpEventsUnsubscribeIn,
	o *EndpointMcpEventsUnsubscribeOptions,
) (*models.McpEventsUnsubscribeOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := EndpointMcpEventsUnsubscribeOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.McpEventsUnsubscribeIn, models.McpEventsUnsubscribeOut](
		ctx,
		endpointMcpEvents.client,
		"POST",
		"/api/v1/app/{app_id}/mcp-events/unsubscribe",
		pathMap,
		nil,
		headerMap,
		&mcpEventsUnsubscribeIn,
	)
}

// Stop an MCP Events poll subscription.
//
// The polling endpoint of the subscription is deleted, and Svix no longer
// keeps events for it. A later poll with the same `name`, `arguments` and
// `subscriber` makes a new subscription.
//
// The request succeeds if the subscription doesn't exist, so it can be
// repeated.
func (endpointMcpEvents EndpointMcpEvents) PollUnsubscribe(
	ctx context.Context,
	appId string,
	mcpEventsPollUnsubscribeIn models.McpEventsPollUnsubscribeIn,
	o *EndpointMcpEventsPollUnsubscribeOptions,
) error {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := EndpointMcpEventsPollUnsubscribeOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return err
	}
	_, err = internal.ExecuteRequest[models.McpEventsPollUnsubscribeIn, any](
		ctx,
		endpointMcpEvents.client,
		"POST",
		"/api/v1/app/{app_id}/mcp-events/poll/unsubscribe",
		pathMap,
		nil,
		headerMap,
		&mcpEventsPollUnsubscribeIn,
	)
	return err
}

// Poll an MCP Events subscription.
//
// Forward an MCP server's `events/poll` requests here, and return the
// response's `events`, `cursor`, `truncated`, `hasMore`, and `nextPollMs`
// as the `events/poll` result.
//
// The first poll makes the subscription, which receives events from then
// on. Each poll keeps the subscription for `ttlMs` more. A poll of an expired
// subscription makes a new one.
//
// A poll doesn't enable a subscription whose polling endpoint is disabled.
// Such a subscription gets no new events until the polling endpoint is
// enabled.
func (endpointMcpEvents EndpointMcpEvents) Poll(
	ctx context.Context,
	appId string,
	mcpEventsPollIn models.McpEventsPollIn,
	o *EndpointMcpEventsPollOptions,
) (*models.McpEventsPollOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := EndpointMcpEventsPollOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.McpEventsPollIn, models.McpEventsPollOut](
		ctx,
		endpointMcpEvents.client,
		"POST",
		"/api/v1/app/{app_id}/mcp-events/poll",
		pathMap,
		nil,
		headerMap,
		&mcpEventsPollIn,
	)
}
