// this file is @generated

import type { ArchiveStatus } from "../models/archiveStatus";
import {
  type EventTypeImportOpenApiIn,
  EventTypeImportOpenApiInSerializer,
} from "../models/eventTypeImportOpenApiIn";
import {
  type EventTypeImportOpenApiOut,
  EventTypeImportOpenApiOutSerializer,
} from "../models/eventTypeImportOpenApiOut";
import { type EventTypeIn, EventTypeInSerializer } from "../models/eventTypeIn";
import { type EventTypeOut, EventTypeOutSerializer } from "../models/eventTypeOut";
import { type EventTypePatch, EventTypePatchSerializer } from "../models/eventTypePatch";
import {
  type EventTypeUpsertIn,
  EventTypeUpsertInSerializer,
} from "../models/eventTypeUpsertIn";
import {
  type ExportEventTypeJsonOut,
  ExportEventTypeJsonOutSerializer,
} from "../models/exportEventTypeJsonOut";
import {
  type ListResponseEventTypeOut,
  ListResponseEventTypeOutSerializer,
} from "../models/listResponseEventTypeOut";
import type { Ordering } from "../models/ordering";
import { HttpMethod, SvixRequest, type SvixRequestContext } from "../request";

export interface EventTypeListOptions {
  /** Limit the number of returned items */
  limit?: number;
  /** The iterator returned from a prior invocation */
  iterator?: string | null;
  /** The sorting order of the returned items */
  order?: Ordering;
  /**
   * Include archived items in the response.
   *
   * Deprecated, use `archive_status` instead. Ignored when `archive_status` is set.
   */
  includeArchived?: boolean;
  /**
   * Which items to include based on whether they are archived.
   *
   * Defaults to `active`.
   */
  archiveStatus?: ArchiveStatus;
  /** When `true` the full item (including the schema) is included in the response. */
  withContent?: boolean;
}

export interface EventTypeCreateOptions {
  idempotencyKey?: string;
}

export interface EventTypeExportOpenapiJsonOptions {
  /** Maximum number of event types to export. */
  limit?: number;
}

export interface EventTypeImportOpenapiOptions {
  idempotencyKey?: string;
}

export interface EventTypeDeleteOptions {
  /**
   * By default event types are archived when "deleted". Passing this to `true` deletes them
   * entirely.
   */
  expunge?: boolean;
}

export class EventType {
  public constructor(private readonly requestCtx: SvixRequestContext) {}

  /** Return the list of event types. */
  public async list(options?: EventTypeListOptions): Promise<ListResponseEventTypeOut> {
    const request = new SvixRequest(HttpMethod.GET, "/api/v1/event-type");

    request.setQueryParams({
      limit: options?.limit,
      iterator: options?.iterator,
      order: options?.order,
      include_archived: options?.includeArchived,
      archive_status: options?.archiveStatus,
      with_content: options?.withContent ?? false,
    });

    return await request.send(
      this.requestCtx,
      ListResponseEventTypeOutSerializer._fromJsonObject
    );
  }

  /**
   * Create new or unarchive existing event type.
   *
   * Unarchiving an event type will allow endpoints to filter on it and messages to be sent with it.
   * Endpoints filtering on the event type before archival will continue to filter on it.
   * This operation does not preserve the description and schemas.
   */
  public async create(
    eventTypeIn: EventTypeIn,
    options?: EventTypeCreateOptions
  ): Promise<EventTypeOut> {
    const request = new SvixRequest(HttpMethod.POST, "/api/v1/event-type");

    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(EventTypeInSerializer._toJsonObject(eventTypeIn));

    return await request.send(this.requestCtx, EventTypeOutSerializer._fromJsonObject);
  }

  /**
   * Exports an OpenAPI specification for event types, suitable for passing to a code
   * generator.
   */
  public async exportOpenapiJson(
    options?: EventTypeExportOpenapiJsonOptions
  ): Promise<ExportEventTypeJsonOut> {
    const request = new SvixRequest(
      HttpMethod.GET,
      "/api/v1/event-type/export/openapi.json"
    );

    request.setQueryParams({
      limit: options?.limit,
    });

    return await request.send(
      this.requestCtx,
      ExportEventTypeJsonOutSerializer._fromJsonObject
    );
  }

  /**
   * Given an OpenAPI spec, create new or update existing event types.
   *
   * If an existing `archived` event type is updated, it will be unarchived.
   * The importer will convert all webhooks found in the either the `webhooks` or `x-webhooks`
   * top-level.
   */
  public async importOpenapi(
    eventTypeImportOpenApiIn: EventTypeImportOpenApiIn = {},
    options?: EventTypeImportOpenapiOptions
  ): Promise<EventTypeImportOpenApiOut> {
    const request = new SvixRequest(HttpMethod.POST, "/api/v1/event-type/import/openapi");

    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(
      EventTypeImportOpenApiInSerializer._toJsonObject(eventTypeImportOpenApiIn)
    );

    return await request.send(
      this.requestCtx,
      EventTypeImportOpenApiOutSerializer._fromJsonObject
    );
  }

  /** Get an event type. */
  public async get(eventTypeName: string): Promise<EventTypeOut> {
    const request = new SvixRequest(
      HttpMethod.GET,
      "/api/v1/event-type/{event_type_name}"
    );

    request.setPathParam("event_type_name", eventTypeName);

    return await request.send(this.requestCtx, EventTypeOutSerializer._fromJsonObject);
  }

  /** Create or update an event type. */
  public async upsert(
    eventTypeName: string,
    eventTypeUpsertIn: EventTypeUpsertIn
  ): Promise<EventTypeOut> {
    const request = new SvixRequest(
      HttpMethod.PUT,
      "/api/v1/event-type/{event_type_name}"
    );

    request.setPathParam("event_type_name", eventTypeName);
    request.setBody(EventTypeUpsertInSerializer._toJsonObject(eventTypeUpsertIn));

    return await request.send(this.requestCtx, EventTypeOutSerializer._fromJsonObject);
  }

  /**
   * Archive an event type.
   *
   * Endpoints already configured to filter on an event type will continue to do so after archival.
   * However, new messages can not be sent with it and endpoints can not filter on it.
   * An event type can be unarchived with the
   * [patch operation](#operation/v1.event-type.patch) by setting `archived` to `false`.
   */
  public async delete(
    eventTypeName: string,
    options?: EventTypeDeleteOptions
  ): Promise<void> {
    const request = new SvixRequest(
      HttpMethod.DELETE,
      "/api/v1/event-type/{event_type_name}"
    );

    request.setPathParam("event_type_name", eventTypeName);
    request.setQueryParams({
      expunge: options?.expunge,
    });

    return await request.sendNoResponseBody(this.requestCtx);
  }

  /** Partially update an event type. */
  public async patch(
    eventTypeName: string,
    eventTypePatch: EventTypePatch
  ): Promise<EventTypeOut> {
    const request = new SvixRequest(
      HttpMethod.PATCH,
      "/api/v1/event-type/{event_type_name}"
    );

    request.setPathParam("event_type_name", eventTypeName);
    request.setBody(EventTypePatchSerializer._toJsonObject(eventTypePatch));

    return await request.send(this.requestCtx, EventTypeOutSerializer._fromJsonObject);
  }
}
