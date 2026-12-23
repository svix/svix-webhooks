<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Api;

use Svix\Exception\ApiException;
use Svix\Models\EventTypeImportOpenApiIn;
use Svix\Models\EventTypeImportOpenApiOut;
use Svix\Models\EventTypeIn;
use Svix\Models\EventTypeOut;
use Svix\Models\EventTypePatch;
use Svix\Models\EventTypeUpsertIn;
use Svix\Models\ExportEventTypeJsonOut;
use Svix\Models\ListResponseEventTypeOut;
use Svix\Request\SvixHttpClient;

class EventType
{
    public function __construct(
        private readonly SvixHttpClient $client,
    ) {
    }

    /**
     * Return the list of event types.
     *
     * @throws ApiException
     */
    public function list(
        EventTypeListOptions $options = new EventTypeListOptions(),
    ): ListResponseEventTypeOut {
        $request = $this->client->newReq('GET', '/api/v1/event-type');
        $request->setQueryParam('limit', $options->limit);
        $request->setQueryParam('iterator', $options->iterator);
        $request->setQueryParam('order', $options->order);
        $request->setQueryParam('include_archived', $options->includeArchived);
        $request->setQueryParam('archive_status', $options->archiveStatus);
        $request->setQueryParam('with_content', $options->withContent);
        $res = $this->client->send($request);

        return ListResponseEventTypeOut::fromJson($res);
    }

    /**
     * Create new or unarchive existing event type.
     *
     * Unarchiving an event type will allow endpoints to filter on it and messages to be sent with it.
     * Endpoints filtering on the event type before archival will continue to filter on it.
     * This operation does not preserve the description and schemas.
     *
     * @throws ApiException
     */
    public function create(
        EventTypeIn $eventTypeIn,
        EventTypeCreateOptions $options = new EventTypeCreateOptions(),
    ): EventTypeOut {
        $request = $this->client->newReq('POST', '/api/v1/event-type');
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($eventTypeIn));
        $res = $this->client->send($request);

        return EventTypeOut::fromJson($res);
    }

    /**
     * Exports an OpenAPI specification for event types, suitable for passing to a code
     * generator.
     *
     * @throws ApiException
     */
    public function exportOpenapiJson(
        EventTypeExportOpenapiJsonOptions $options = new EventTypeExportOpenapiJsonOptions(),
    ): ExportEventTypeJsonOut {
        $request = $this->client->newReq('GET', '/api/v1/event-type/export/openapi.json');
        $request->setQueryParam('limit', $options->limit);
        $res = $this->client->send($request);

        return ExportEventTypeJsonOut::fromJson($res);
    }

    /**
     * Given an OpenAPI spec, create new or update existing event types.
     *
     * If an existing `archived` event type is updated, it will be unarchived.
     * The importer will convert all webhooks found in the either the `webhooks` or `x-webhooks`
     * top-level.
     *
     * @throws ApiException
     */
    public function importOpenapi(
        EventTypeImportOpenApiIn $eventTypeImportOpenApiIn,
        EventTypeImportOpenapiOptions $options = new EventTypeImportOpenapiOptions(),
    ): EventTypeImportOpenApiOut {
        $request = $this->client->newReq('POST', '/api/v1/event-type/import/openapi');
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($eventTypeImportOpenApiIn));
        $res = $this->client->send($request);

        return EventTypeImportOpenApiOut::fromJson($res);
    }

    /**
     * Get an event type.
     *
     * @throws ApiException
     */
    public function get(
        string $eventTypeName,
    ): EventTypeOut {
        $request = $this->client->newReq('GET', "/api/v1/event-type/{$eventTypeName}");
        $res = $this->client->send($request);

        return EventTypeOut::fromJson($res);
    }

    /**
     * Create or update an event type.
     *
     * @throws ApiException
     */
    public function upsert(
        string $eventTypeName,
        EventTypeUpsertIn $eventTypeUpsertIn,
    ): EventTypeOut {
        $request = $this->client->newReq('PUT', "/api/v1/event-type/{$eventTypeName}");
        $request->setBody(json_encode($eventTypeUpsertIn));
        $res = $this->client->send($request);

        return EventTypeOut::fromJson($res);
    }

    /**
     * Archive an event type.
     *
     * Endpoints already configured to filter on an event type will continue to do so after archival.
     * However, new messages can not be sent with it and endpoints can not filter on it.
     * An event type can be unarchived with the
     * [patch operation](#operation/v1.event-type.patch) by setting `archived` to `false`.
     *
     * @throws ApiException
     */
    public function delete(
        string $eventTypeName,
        EventTypeDeleteOptions $options = new EventTypeDeleteOptions(),
    ): void {
        $request = $this->client->newReq('DELETE', "/api/v1/event-type/{$eventTypeName}");
        $request->setQueryParam('expunge', $options->expunge);
        $res = $this->client->sendNoResponseBody($request);
    }

    /**
     * Partially update an event type.
     *
     * @throws ApiException
     */
    public function patch(
        string $eventTypeName,
        EventTypePatch $eventTypePatch,
    ): EventTypeOut {
        $request = $this->client->newReq('PATCH', "/api/v1/event-type/{$eventTypeName}");
        $request->setBody(json_encode($eventTypePatch));
        $res = $this->client->send($request);

        return EventTypeOut::fromJson($res);
    }
}
