// this file is @generated

import {
  type McpEventsPollIn,
  McpEventsPollInSerializer,
} from "../models/mcpEventsPollIn";
import {
  type McpEventsPollOut,
  McpEventsPollOutSerializer,
} from "../models/mcpEventsPollOut";
import {
  type McpEventsPollUnsubscribeIn,
  McpEventsPollUnsubscribeInSerializer,
} from "../models/mcpEventsPollUnsubscribeIn";
import {
  type McpEventsSubscribeIn,
  McpEventsSubscribeInSerializer,
} from "../models/mcpEventsSubscribeIn";
import {
  type McpEventsSubscribeOut,
  McpEventsSubscribeOutSerializer,
} from "../models/mcpEventsSubscribeOut";
import {
  type McpEventsUnsubscribeIn,
  McpEventsUnsubscribeInSerializer,
} from "../models/mcpEventsUnsubscribeIn";
import {
  type McpEventsUnsubscribeOut,
  McpEventsUnsubscribeOutSerializer,
} from "../models/mcpEventsUnsubscribeOut";
import { HttpMethod, SvixRequest, type SvixRequestContext } from "../request";

export interface EndpointMcpEventsSubscribeOptions {
  idempotencyKey?: string;
}

export interface EndpointMcpEventsUnsubscribeOptions {
  idempotencyKey?: string;
}

export interface EndpointMcpEventsPollUnsubscribeOptions {
  idempotencyKey?: string;
}

export interface EndpointMcpEventsPollOptions {
  idempotencyKey?: string;
}

export class EndpointMcpEvents {
  public constructor(private readonly requestCtx: SvixRequestContext) {}

  /** Create or refresh an MCP Events subscription. */
  public async subscribe(
    appId: string,
    mcpEventsSubscribeIn: McpEventsSubscribeIn,
    options?: EndpointMcpEventsSubscribeOptions
  ): Promise<McpEventsSubscribeOut> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/app/{app_id}/mcp-events/subscribe"
    );

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(McpEventsSubscribeInSerializer._toJsonObject(mcpEventsSubscribeIn));

    return await request.send(
      this.requestCtx,
      McpEventsSubscribeOutSerializer._fromJsonObject
    );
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
   */
  public async unsubscribe(
    appId: string,
    mcpEventsUnsubscribeIn: McpEventsUnsubscribeIn,
    options?: EndpointMcpEventsUnsubscribeOptions
  ): Promise<McpEventsUnsubscribeOut> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/app/{app_id}/mcp-events/unsubscribe"
    );

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(
      McpEventsUnsubscribeInSerializer._toJsonObject(mcpEventsUnsubscribeIn)
    );

    return await request.send(
      this.requestCtx,
      McpEventsUnsubscribeOutSerializer._fromJsonObject
    );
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
   */
  public async pollUnsubscribe(
    appId: string,
    mcpEventsPollUnsubscribeIn: McpEventsPollUnsubscribeIn,
    options?: EndpointMcpEventsPollUnsubscribeOptions
  ): Promise<void> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/app/{app_id}/mcp-events/poll/unsubscribe"
    );

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(
      McpEventsPollUnsubscribeInSerializer._toJsonObject(mcpEventsPollUnsubscribeIn)
    );

    return await request.sendNoResponseBody(this.requestCtx);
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
   */
  public async poll(
    appId: string,
    mcpEventsPollIn: McpEventsPollIn,
    options?: EndpointMcpEventsPollOptions
  ): Promise<McpEventsPollOut> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/app/{app_id}/mcp-events/poll"
    );

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(McpEventsPollInSerializer._toJsonObject(mcpEventsPollIn));

    return await request.send(
      this.requestCtx,
      McpEventsPollOutSerializer._fromJsonObject
    );
  }
}
