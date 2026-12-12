// this file is @generated

import {
  type BatchCreateMessagesIn,
  BatchCreateMessagesInSerializer,
} from "../models/batchCreateMessagesIn";
import {
  type BulkExpungeContentsIn,
  BulkExpungeContentsInSerializer,
} from "../models/bulkExpungeContentsIn";
import {
  type BulkExpungeContentsOut,
  BulkExpungeContentsOutSerializer,
} from "../models/bulkExpungeContentsOut";
import { type EmptyResponse, EmptyResponseSerializer } from "../models/emptyResponse";
import {
  type ExpungeAllContentsOut,
  ExpungeAllContentsOutSerializer,
} from "../models/expungeAllContentsOut";
import {
  type ListResponseMessageOut,
  ListResponseMessageOutSerializer,
} from "../models/listResponseMessageOut";
import { type MessageOut, MessageOutSerializer } from "../models/messageOut";
import {
  type MessagePrecheckIn,
  MessagePrecheckInSerializer,
} from "../models/messagePrecheckIn";
import {
  type MessagePrecheckOut,
  MessagePrecheckOutSerializer,
} from "../models/messagePrecheckOut";
import { MessagePoller } from "./messagePoller";
import { HttpMethod, SvixRequest, type SvixRequestContext } from "../request";
import { type MessageIn, MessageInSerializer } from "../models/messageIn";

export interface MessageListOptions {
  /** Limit the number of returned items */
  limit?: number;
  /** The iterator returned from a prior invocation */
  iterator?: string | null;
  /**
   * Filter response based on the channel.
   *
   * Can be a plain value or an [array value filter][docs].
   *
   * [docs]: https://docs.svix.com/array-value-filters
   */
  channel?: string;
  /** Only include items created before a certain date. */
  before?: Date | null;
  /** Only include items created after a certain date. */
  after?: Date | null;
  /**
   * When `true` message payloads are included in the response.
   *
   * Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
   * without specifying this parameter.
   */
  withContent?: boolean;
  /**
   * Filter messages matching the provided tag.
   *
   * Can be a plain value or an [array value filter][docs].
   *
   * [docs]: https://docs.svix.com/array-value-filters
   */
  tag?: string;
  /** Filter response based on the event type */
  eventTypes?: string[];
}

export interface MessageCreateOptions {
  /**
   * When `true`, message payloads are included in the response.
   *
   * Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
   * without specifying this parameter.
   */
  withContent?: boolean;
  idempotencyKey?: string;
}

export interface MessageCreateBatchOptions {
  idempotencyKey?: string;
}

export interface MessagePrecheckOptions {
  idempotencyKey?: string;
}

export interface MessageGetOptions {
  /**
   * When `true` message payloads are included in the response.
   *
   * Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
   * without specifying this parameter.
   */
  withContent?: boolean;
}

export interface MessageBulkExpungeContentOptions {
  idempotencyKey?: string;
}

export interface MessageExpungeAllContentsOptions {
  idempotencyKey?: string;
}

export class Message {
  public constructor(private readonly requestCtx: SvixRequestContext) {}

  public get poller() {
    return new MessagePoller(this.requestCtx);
  }

  /**
   * List all of the application's messages.
   *
   * The `before` and `after` parameters let you filter all items created before or after a certain date. These can be
   * used alongside an iterator to paginate over results within a certain window.
   *
   * Note that by default this endpoint is limited to retrieving 90 days' worth of data
   * relative to now or, if an iterator is provided, 90 days before/after the time indicated
   * by the iterator ID. If you require data beyond those time ranges, you will need to explicitly
   * set the `before` or `after` parameter as appropriate.
   */
  public async list(
    appId: string,
    options?: MessageListOptions
  ): Promise<ListResponseMessageOut> {
    const request = new SvixRequest(HttpMethod.GET, "/api/v1/app/{app_id}/msg");

    request.setPathParam("app_id", appId);
    request.setQueryParams({
      limit: options?.limit,
      iterator: options?.iterator,
      channel: options?.channel,
      before: options?.before,
      after: options?.after,
      with_content: options?.withContent ?? false,
      tag: options?.tag,
      event_types: options?.eventTypes,
    });

    return await request.send(
      this.requestCtx,
      ListResponseMessageOutSerializer._fromJsonObject
    );
  }

  /**
   * Creates a new message and dispatches it to all of the application's endpoints.
   *
   * The `eventId` is an optional custom unique ID. It's verified to be unique only up to a day, after that no verification will be made.
   * If a message with the same `eventId` already exists for the application, a 409 conflict error will be returned.
   *
   * The `eventType` indicates the type and schema of the event. All messages of a certain `eventType` are expected to have the same schema. Endpoints can choose to only listen to specific event types.
   * Messages can also have `channels`, which similar to event types let endpoints filter by them. Unlike event types, messages can have multiple channels, and channels don't imply a specific message content or schema.
   *
   * The `payload` property is the webhook's body (the actual webhook message). Svix supports payload sizes of up to 1MiB, though it's generally a good idea to keep webhook payloads small, probably no larger than 40kb.
   */
  public async create(
    appId: string,
    messageIn: MessageIn,
    options?: MessageCreateOptions
  ): Promise<MessageOut> {
    const request = new SvixRequest(HttpMethod.POST, "/api/v1/app/{app_id}/msg");

    request.setPathParam("app_id", appId);
    request.setQueryParams({
      with_content: options?.withContent ?? false,
    });
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(MessageInSerializer._toJsonObject(messageIn));

    return await request.send(this.requestCtx, MessageOutSerializer._fromJsonObject);
  }

  /**
   * Creates one or more messages in a fire-or-forget fashion.
   *
   *
   * It works much like the `v1.create.message` action but is optimized for throughput, so it
   * skips per-message validation feedback (such as the `eventId` uniqueness check) and doesn't
   * apply back-pressure when rate limits are reached. If you need either of those guarantees,
   * use `v1.create.message` instead.
   *
   * The entire batch may not exceed 5MB, and each individual payload may not exceed 1MiB; it's
   * generally a good idea to keep webhook payloads under 40KiB.
   */
  public async createBatch(
    appId: string,
    batchCreateMessagesIn: BatchCreateMessagesIn,
    options?: MessageCreateBatchOptions
  ): Promise<EmptyResponse> {
    const request = new SvixRequest(HttpMethod.POST, "/api/v1/app/{app_id}/msg/batch");

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(BatchCreateMessagesInSerializer._toJsonObject(batchCreateMessagesIn));

    return await request.send(this.requestCtx, EmptyResponseSerializer._fromJsonObject);
  }

  /**
   * A pre-check call for `message.create` that checks whether any active endpoints are
   * listening to this message.
   *
   * Note: most people shouldn't be using this API. Svix doesn't bill you for
   * messages not actually sent, so using this API doesn't save money.
   * If unsure, please ask Svix support before using this API.
   */
  public async precheck(
    appId: string,
    messagePrecheckIn: MessagePrecheckIn,
    options?: MessagePrecheckOptions
  ): Promise<MessagePrecheckOut> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/app/{app_id}/msg/precheck/active"
    );

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(MessagePrecheckInSerializer._toJsonObject(messagePrecheckIn));

    return await request.send(
      this.requestCtx,
      MessagePrecheckOutSerializer._fromJsonObject
    );
  }

  /** Get a message by its ID or eventID. */
  public async get(
    appId: string,
    msgId: string,
    options?: MessageGetOptions
  ): Promise<MessageOut> {
    const request = new SvixRequest(HttpMethod.GET, "/api/v1/app/{app_id}/msg/{msg_id}");

    request.setPathParam("app_id", appId);
    request.setPathParam("msg_id", msgId);
    request.setQueryParams({
      with_content: options?.withContent ?? false,
    });

    return await request.send(this.requestCtx, MessageOutSerializer._fromJsonObject);
  }

  /**
   * Delete the given message's payload.
   *
   * Useful in cases when a message was accidentally sent with sensitive content.
   * The message can't be replayed or resent once its payload has been deleted
   * (or has expired).
   */
  public async expungeContent(appId: string, msgId: string): Promise<void> {
    const request = new SvixRequest(
      HttpMethod.DELETE,
      "/api/v1/app/{app_id}/msg/{msg_id}/content"
    );

    request.setPathParam("app_id", appId);
    request.setPathParam("msg_id", msgId);

    return await request.sendNoResponseBody(this.requestCtx);
  }

  /**
   * Delete the payloads from the given messages under the current application
   *
   * Useful in cases when a message was accidentally sent with sensitive content.
   * A message can't be replayed or resent once its payload has been deleted
   * (or has expired).
   */
  public async bulkExpungeContent(
    appId: string,
    bulkExpungeContentsIn: BulkExpungeContentsIn = {},
    options?: MessageBulkExpungeContentOptions
  ): Promise<BulkExpungeContentsOut> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/app/{app_id}/msg/bulk-expunge"
    );

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(BulkExpungeContentsInSerializer._toJsonObject(bulkExpungeContentsIn));

    return await request.send(
      this.requestCtx,
      BulkExpungeContentsOutSerializer._fromJsonObject
    );
  }

  /**
   * Delete all message payloads for the application.
   *
   * This operation is only available in the <a href="https://svix.com/pricing" target="_blank">Enterprise</a> plan.
   *
   * A completed task will return a payload like the following:
   * ```json
   * {
   *   "id": "qtask_33qen93MNuelBAq1T9G7eHLJRsF",
   *   "status": "finished",
   *   "task": "application.purge_content",
   *   "data": {
   *     "messagesPurged": 150
   *   }
   * }
   * ```
   */
  public async expungeAllContents(
    appId: string,
    options?: MessageExpungeAllContentsOptions
  ): Promise<ExpungeAllContentsOut> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/app/{app_id}/msg/expunge-all-contents"
    );

    request.setPathParam("app_id", appId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);

    return await request.send(
      this.requestCtx,
      ExpungeAllContentsOutSerializer._fromJsonObject
    );
  }
}

/**
 * Creates a `MessageIn` with a raw string payload.
 *
 * The payload is not normalized on the server. Normally, payloads are
 * required to be JSON, and Svix will minify the payload before sending the
 * webhooks (for example, by removing extraneous whitespace or unnecessarily
 * escaped characters in strings). With this function, the payload will be
 * sent "as is", without any minification or other processing.
 *
 * @param payload Serialized message payload
 * @param contentType The value to use for the Content-Type header of the webhook sent by Svix, overwriting the default of `application/json` if specified
 *
 * See the class documentation for details about the other parameters.
 */
export function messageInRaw(
  eventType: string,
  payload: string,
  contentType?: string
): MessageIn {
  const headers = contentType ? { "content-type": contentType } : undefined;

  return {
    eventType,
    payload: {},
    transformationsParams: {
      rawPayload: payload,
      headers,
    },
  };
}
