# This file is @generated
import typing as t
from dataclasses import dataclass
from datetime import datetime

from ..models import (
    BatchCreateMessagesIn,
    BulkExpungeContentsIn,
    BulkExpungeContentsOut,
    EmptyResponse,
    ExpungeAllContentsOut,
    ListResponseMessageOut,
    MessageIn,
    MessageOut,
    MessagePrecheckIn,
    MessagePrecheckOut,
)
from .common import ApiBaseAsync, ApiBaseSync, BaseOptions, serialize_params
from .message_poller import (
    MessagePoller,
    MessagePollerAsync,
)


@dataclass
class MessageListOptions(BaseOptions):
    limit: t.Optional[int] = None
    """Limit the number of returned items"""
    iterator: t.Optional[str] = None
    """The iterator returned from a prior invocation"""
    channel: t.Optional[str] = None
    """Filter response based on the channel.

Can be a plain value or an [array value filter][docs].

[docs]: https://docs.svix.com/array-value-filters"""
    before: t.Optional[datetime] = None
    """Only include items created before a certain date."""
    after: t.Optional[datetime] = None
    """Only include items created after a certain date."""
    with_content: t.Optional[bool] = None
    """When `true` message payloads are included in the response.

Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
without specifying this parameter."""
    tag: t.Optional[str] = None
    """Filter messages matching the provided tag.

Can be a plain value or an [array value filter][docs].

[docs]: https://docs.svix.com/array-value-filters"""
    event_types: t.Optional[t.List[str]] = None
    """Filter response based on the event type"""

    def _query_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "limit": self.limit,
                "iterator": self.iterator,
                "channel": self.channel,
                "before": self.before,
                "after": self.after,
                "with_content": self.with_content or False,
                "tag": self.tag,
                "event_types": self.event_types,
            }
        )


@dataclass
class MessageCreateOptions(BaseOptions):
    with_content: t.Optional[bool] = None
    """When `true`, message payloads are included in the response.

Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
without specifying this parameter."""
    idempotency_key: t.Optional[str] = None

    def _query_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "with_content": self.with_content or False,
            }
        )

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class MessageCreateBatchOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class MessagePrecheckOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class MessageGetOptions(BaseOptions):
    with_content: t.Optional[bool] = None
    """When `true` message payloads are included in the response.

Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
without specifying this parameter."""

    def _query_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "with_content": self.with_content or False,
            }
        )


@dataclass
class MessageBulkExpungeContentOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class MessageExpungeAllContentsOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


def message_in_raw(
    event_type: str, payload: str, content_type: t.Optional[str] = None
) -> MessageIn:
    """
    Creates a `MessageIn` with a raw string payload.

    The payload is not normalized on the server. Normally, payloads are required
    to be JSON, and Svix will minify the payload before sending the webhook
    (for example, by removing extraneous whitespace or unnecessarily escaped
    characters in strings). With this function, the payload will be sent
    "as is", without any minification or other processing.

    Args:
        event_type (str): The event type's name Example: `user.signup`.
        payload (str): Serialized message payload.
        content_type (str?): The value to use for the Content-Type header of the
            webhook sent by Svix, overwriting the default of `application/json`
            if specified.
    """
    transformations_params: t.Dict[str, t.Any] = {
        "rawPayload": payload,
    }
    if content_type is not None:
        transformations_params["headers"] = {"content-type": content_type}

    return MessageIn(
        event_type=event_type,
        payload={},
        transformations_params=transformations_params,
    )


class MessageAsync(ApiBaseAsync):
    @property
    def poller(self) -> MessagePollerAsync:
        return MessagePollerAsync(self._client, self._httpx_client)

    async def list(
        self, app_id: str, options: MessageListOptions = (MessageListOptions())
    ) -> ListResponseMessageOut:
        """List all of the application's messages.

        The `before` and `after` parameters let you filter all items created before or after a certain date. These can be
        used alongside an iterator to paginate over results within a certain window.

        Note that by default this endpoint is limited to retrieving 90 days' worth of data
        relative to now or, if an iterator is provided, 90 days before/after the time indicated
        by the iterator ID. If you require data beyond those time ranges, you will need to explicitly
        set the `before` or `after` parameter as appropriate."""
        response = await self._request_asyncio(
            method="get",
            path="/api/v1/app/{app_id}/msg",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return ListResponseMessageOut.model_validate(response.json())

    async def create(
        self,
        app_id: str,
        message_in: MessageIn,
        options: MessageCreateOptions = (MessageCreateOptions()),
    ) -> MessageOut:
        """Creates a new message and dispatches it to all of the application's endpoints.

        The `eventId` is an optional custom unique ID. It's verified to be unique only up to a day, after that no verification will be made.
        If a message with the same `eventId` already exists for the application, a 409 conflict error will be returned.

        The `eventType` indicates the type and schema of the event. All messages of a certain `eventType` are expected to have the same schema. Endpoints can choose to only listen to specific event types.
        Messages can also have `channels`, which similar to event types let endpoints filter by them. Unlike event types, messages can have multiple channels, and channels don't imply a specific message content or schema.

        The `payload` property is the webhook's body (the actual webhook message). Svix supports payload sizes of up to 1MiB, though it's generally a good idea to keep webhook payloads small, probably no larger than 40kb."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/msg",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=message_in.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return MessageOut.model_validate(response.json())

    async def create_batch(
        self,
        app_id: str,
        batch_create_messages_in: BatchCreateMessagesIn,
        options: MessageCreateBatchOptions = (MessageCreateBatchOptions()),
    ) -> EmptyResponse:
        """Creates one or more messages in a fire-or-forget fashion.


        It works much like the `v1.create.message` action but is optimized for throughput, so it
        skips per-message validation feedback (such as the `eventId` uniqueness check) and doesn't
        apply back-pressure when rate limits are reached. If you need either of those guarantees,
        use `v1.create.message` instead.

        The entire batch may not exceed 5MB, and each individual payload may not exceed 1MiB; it's
        generally a good idea to keep webhook payloads under 40KiB."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/msg/batch",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=batch_create_messages_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return EmptyResponse.model_validate(response.json())

    async def precheck(
        self,
        app_id: str,
        message_precheck_in: MessagePrecheckIn,
        options: MessagePrecheckOptions = (MessagePrecheckOptions()),
    ) -> MessagePrecheckOut:
        """A pre-check call for `message.create` that checks whether any active endpoints are
        listening to this message.

        Note: most people shouldn't be using this API. Svix doesn't bill you for
        messages not actually sent, so using this API doesn't save money.
        If unsure, please ask Svix support before using this API."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/msg/precheck/active",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=message_precheck_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return MessagePrecheckOut.model_validate(response.json())

    async def get(
        self,
        app_id: str,
        msg_id: str,
        options: MessageGetOptions = (MessageGetOptions()),
    ) -> MessageOut:
        """Get a message by its ID or eventID."""
        response = await self._request_asyncio(
            method="get",
            path="/api/v1/app/{app_id}/msg/{msg_id}",
            path_params={
                "app_id": app_id,
                "msg_id": msg_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return MessageOut.model_validate(response.json())

    async def expunge_content(self, app_id: str, msg_id: str) -> None:
        """Delete the given message's payload.

        Useful in cases when a message was accidentally sent with sensitive content.
        The message can't be replayed or resent once its payload has been deleted
        (or has expired)."""
        await self._request_asyncio(
            method="delete",
            path="/api/v1/app/{app_id}/msg/{msg_id}/content",
            path_params={
                "app_id": app_id,
                "msg_id": msg_id,
            },
        )

    async def bulk_expunge_content(
        self,
        app_id: str,
        bulk_expunge_contents_in: BulkExpungeContentsIn,
        options: MessageBulkExpungeContentOptions = (
            MessageBulkExpungeContentOptions()
        ),
    ) -> BulkExpungeContentsOut:
        """Delete the payloads from the given messages under the current application

        Useful in cases when a message was accidentally sent with sensitive content.
        A message can't be replayed or resent once its payload has been deleted
        (or has expired)."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/msg/bulk-expunge",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=bulk_expunge_contents_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return BulkExpungeContentsOut.model_validate(response.json())

    async def expunge_all_contents(
        self,
        app_id: str,
        options: MessageExpungeAllContentsOptions = (
            MessageExpungeAllContentsOptions()
        ),
    ) -> ExpungeAllContentsOut:
        """Delete all message payloads for the application.

        This operation is only available in the <a href="https://svix.com/pricing" target="_blank">Enterprise</a> plan.

        A completed task will return a payload like the following:
        ```json
        {
          "id": "qtask_33qen93MNuelBAq1T9G7eHLJRsF",
          "status": "finished",
          "task": "application.purge_content",
          "data": {
            "messagesPurged": 150
          }
        }
        ```"""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/msg/expunge-all-contents",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return ExpungeAllContentsOut.model_validate(response.json())


class Message(ApiBaseSync):
    @property
    def poller(self) -> MessagePoller:
        return MessagePoller(self._client, self._httpx_client)

    def list(
        self, app_id: str, options: MessageListOptions = (MessageListOptions())
    ) -> ListResponseMessageOut:
        """List all of the application's messages.

        The `before` and `after` parameters let you filter all items created before or after a certain date. These can be
        used alongside an iterator to paginate over results within a certain window.

        Note that by default this endpoint is limited to retrieving 90 days' worth of data
        relative to now or, if an iterator is provided, 90 days before/after the time indicated
        by the iterator ID. If you require data beyond those time ranges, you will need to explicitly
        set the `before` or `after` parameter as appropriate."""
        response = self._request_sync(
            method="get",
            path="/api/v1/app/{app_id}/msg",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return ListResponseMessageOut.model_validate(response.json())

    def create(
        self,
        app_id: str,
        message_in: MessageIn,
        options: MessageCreateOptions = (MessageCreateOptions()),
    ) -> MessageOut:
        """Creates a new message and dispatches it to all of the application's endpoints.

        The `eventId` is an optional custom unique ID. It's verified to be unique only up to a day, after that no verification will be made.
        If a message with the same `eventId` already exists for the application, a 409 conflict error will be returned.

        The `eventType` indicates the type and schema of the event. All messages of a certain `eventType` are expected to have the same schema. Endpoints can choose to only listen to specific event types.
        Messages can also have `channels`, which similar to event types let endpoints filter by them. Unlike event types, messages can have multiple channels, and channels don't imply a specific message content or schema.

        The `payload` property is the webhook's body (the actual webhook message). Svix supports payload sizes of up to 1MiB, though it's generally a good idea to keep webhook payloads small, probably no larger than 40kb."""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/msg",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=message_in.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return MessageOut.model_validate(response.json())

    def create_batch(
        self,
        app_id: str,
        batch_create_messages_in: BatchCreateMessagesIn,
        options: MessageCreateBatchOptions = (MessageCreateBatchOptions()),
    ) -> EmptyResponse:
        """Creates one or more messages in a fire-or-forget fashion.


        It works much like the `v1.create.message` action but is optimized for throughput, so it
        skips per-message validation feedback (such as the `eventId` uniqueness check) and doesn't
        apply back-pressure when rate limits are reached. If you need either of those guarantees,
        use `v1.create.message` instead.

        The entire batch may not exceed 5MB, and each individual payload may not exceed 1MiB; it's
        generally a good idea to keep webhook payloads under 40KiB."""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/msg/batch",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=batch_create_messages_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return EmptyResponse.model_validate(response.json())

    def precheck(
        self,
        app_id: str,
        message_precheck_in: MessagePrecheckIn,
        options: MessagePrecheckOptions = (MessagePrecheckOptions()),
    ) -> MessagePrecheckOut:
        """A pre-check call for `message.create` that checks whether any active endpoints are
        listening to this message.

        Note: most people shouldn't be using this API. Svix doesn't bill you for
        messages not actually sent, so using this API doesn't save money.
        If unsure, please ask Svix support before using this API."""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/msg/precheck/active",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=message_precheck_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return MessagePrecheckOut.model_validate(response.json())

    def get(
        self,
        app_id: str,
        msg_id: str,
        options: MessageGetOptions = (MessageGetOptions()),
    ) -> MessageOut:
        """Get a message by its ID or eventID."""
        response = self._request_sync(
            method="get",
            path="/api/v1/app/{app_id}/msg/{msg_id}",
            path_params={
                "app_id": app_id,
                "msg_id": msg_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return MessageOut.model_validate(response.json())

    def expunge_content(self, app_id: str, msg_id: str) -> None:
        """Delete the given message's payload.

        Useful in cases when a message was accidentally sent with sensitive content.
        The message can't be replayed or resent once its payload has been deleted
        (or has expired)."""
        self._request_sync(
            method="delete",
            path="/api/v1/app/{app_id}/msg/{msg_id}/content",
            path_params={
                "app_id": app_id,
                "msg_id": msg_id,
            },
        )

    def bulk_expunge_content(
        self,
        app_id: str,
        bulk_expunge_contents_in: BulkExpungeContentsIn,
        options: MessageBulkExpungeContentOptions = (
            MessageBulkExpungeContentOptions()
        ),
    ) -> BulkExpungeContentsOut:
        """Delete the payloads from the given messages under the current application

        Useful in cases when a message was accidentally sent with sensitive content.
        A message can't be replayed or resent once its payload has been deleted
        (or has expired)."""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/msg/bulk-expunge",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=bulk_expunge_contents_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return BulkExpungeContentsOut.model_validate(response.json())

    def expunge_all_contents(
        self,
        app_id: str,
        options: MessageExpungeAllContentsOptions = (
            MessageExpungeAllContentsOptions()
        ),
    ) -> ExpungeAllContentsOut:
        """Delete all message payloads for the application.

        This operation is only available in the <a href="https://svix.com/pricing" target="_blank">Enterprise</a> plan.

        A completed task will return a payload like the following:
        ```json
        {
          "id": "qtask_33qen93MNuelBAq1T9G7eHLJRsF",
          "status": "finished",
          "task": "application.purge_content",
          "data": {
            "messagesPurged": 150
          }
        }
        ```"""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/msg/expunge-all-contents",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return ExpungeAllContentsOut.model_validate(response.json())
