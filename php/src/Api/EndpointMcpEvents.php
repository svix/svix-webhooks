<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Api;

use Svix\Exception\ApiException;
use Svix\Models\McpEventsPollIn;
use Svix\Models\McpEventsPollOut;
use Svix\Models\McpEventsPollUnsubscribeIn;
use Svix\Models\McpEventsSubscribeIn;
use Svix\Models\McpEventsSubscribeOut;
use Svix\Models\McpEventsUnsubscribeIn;
use Svix\Models\McpEventsUnsubscribeOut;
use Svix\Request\SvixHttpClient;

class EndpointMcpEvents
{
    public function __construct(
        private readonly SvixHttpClient $client,
    ) {
    }

    /**
     * Create or refresh an MCP Events subscription.
     *
     * @throws ApiException
     */
    public function subscribe(
        string $appId,
        McpEventsSubscribeIn $mcpEventsSubscribeIn,
        EndpointMcpEventsSubscribeOptions $options = new EndpointMcpEventsSubscribeOptions(),
    ): McpEventsSubscribeOut {
        $request = $this->client->newReq('POST', "/api/v1/app/{$appId}/mcp-events/subscribe");
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($mcpEventsSubscribeIn));
        $res = $this->client->send($request);

        return McpEventsSubscribeOut::fromJson($res);
    }

    /**
     * Stop an MCP Events subscription.
     *
     * Forward an MCP server's `events/unsubscribe` requests here. The
     * subscription's endpoint is deleted. Unsubscribing from a subscription that
     * doesn't exist succeeds, so this can be repeated.
     *
     * To end a subscription on the server's side, e.g. when a user removes it,
     * set `terminate` to also tell the subscriber that it ended. The response's
     * `terminatedDelivered` says whether the subscriber acknowledged it.
     *
     * @throws ApiException
     */
    public function unsubscribe(
        string $appId,
        McpEventsUnsubscribeIn $mcpEventsUnsubscribeIn,
        EndpointMcpEventsUnsubscribeOptions $options = new EndpointMcpEventsUnsubscribeOptions(),
    ): McpEventsUnsubscribeOut {
        $request = $this->client->newReq('POST', "/api/v1/app/{$appId}/mcp-events/unsubscribe");
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($mcpEventsUnsubscribeIn));
        $res = $this->client->send($request);

        return McpEventsUnsubscribeOut::fromJson($res);
    }

    /**
     * Stop an MCP Events poll subscription.
     *
     * The polling endpoint of the subscription is deleted, and Svix no longer
     * keeps events for it. A later poll with the same `name`, `arguments` and
     * `subscriber` makes a new subscription.
     *
     * The request succeeds if the subscription doesn't exist, so it can be
     * repeated.
     *
     * @throws ApiException
     */
    public function pollUnsubscribe(
        string $appId,
        McpEventsPollUnsubscribeIn $mcpEventsPollUnsubscribeIn,
        EndpointMcpEventsPollUnsubscribeOptions $options = new EndpointMcpEventsPollUnsubscribeOptions(),
    ): void {
        $request = $this->client->newReq('POST', "/api/v1/app/{$appId}/mcp-events/poll/unsubscribe");
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($mcpEventsPollUnsubscribeIn));
        $res = $this->client->sendNoResponseBody($request);
    }

    /**
     * Poll an MCP Events subscription.
     *
     * Forward an MCP server's `events/poll` requests here, and return the
     * response's `events`, `cursor`, `truncated`, `hasMore`, and `nextPollMs`
     * as the `events/poll` result.
     *
     * The first poll makes the subscription, which receives events from then
     * on. Each poll keeps the subscription for `ttlMs` more. A poll of an expired
     * subscription makes a new one.
     *
     * A poll doesn't enable a subscription whose polling endpoint is disabled.
     * Such a subscription gets no new events until the polling endpoint is
     * enabled.
     *
     * @throws ApiException
     */
    public function poll(
        string $appId,
        McpEventsPollIn $mcpEventsPollIn,
        EndpointMcpEventsPollOptions $options = new EndpointMcpEventsPollOptions(),
    ): McpEventsPollOut {
        $request = $this->client->newReq('POST', "/api/v1/app/{$appId}/mcp-events/poll");
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($mcpEventsPollIn));
        $res = $this->client->send($request);

        return McpEventsPollOut::fromJson($res);
    }
}
