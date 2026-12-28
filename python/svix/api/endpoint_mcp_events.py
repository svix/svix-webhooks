# This file is @generated
import typing as t
from dataclasses import dataclass

from ..models import (
    McpEventsPollIn,
    McpEventsPollOut,
    McpEventsPollUnsubscribeIn,
    McpEventsSubscribeIn,
    McpEventsSubscribeOut,
    McpEventsUnsubscribeIn,
    McpEventsUnsubscribeOut,
)
from .common import ApiBaseAsync, ApiBaseSync, BaseOptions, serialize_params


@dataclass
class EndpointMcpEventsSubscribeOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class EndpointMcpEventsUnsubscribeOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class EndpointMcpEventsPollUnsubscribeOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class EndpointMcpEventsPollOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


class EndpointMcpEventsAsync(ApiBaseAsync):
    async def subscribe(
        self,
        app_id: str,
        mcp_events_subscribe_in: McpEventsSubscribeIn,
        options: EndpointMcpEventsSubscribeOptions = (
            EndpointMcpEventsSubscribeOptions()
        ),
    ) -> McpEventsSubscribeOut:
        """Create or refresh an MCP Events subscription."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/subscribe",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_subscribe_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return McpEventsSubscribeOut.model_validate(response.json())

    async def unsubscribe(
        self,
        app_id: str,
        mcp_events_unsubscribe_in: McpEventsUnsubscribeIn,
        options: EndpointMcpEventsUnsubscribeOptions = (
            EndpointMcpEventsUnsubscribeOptions()
        ),
    ) -> McpEventsUnsubscribeOut:
        """Stop an MCP Events subscription.

        Forward an MCP server's `events/unsubscribe` requests here. The
        subscription's endpoint is deleted. Unsubscribing from a subscription that
        doesn't exist succeeds, so this can be repeated.

        To end a subscription on the server's side, e.g. when a user removes it,
        set `terminate` to also tell the subscriber that it ended. The response's
        `terminatedDelivered` says whether the subscriber acknowledged it."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/unsubscribe",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_unsubscribe_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return McpEventsUnsubscribeOut.model_validate(response.json())

    async def poll_unsubscribe(
        self,
        app_id: str,
        mcp_events_poll_unsubscribe_in: McpEventsPollUnsubscribeIn,
        options: EndpointMcpEventsPollUnsubscribeOptions = (
            EndpointMcpEventsPollUnsubscribeOptions()
        ),
    ) -> None:
        """Stop an MCP Events poll subscription.

        The polling endpoint of the subscription is deleted, and Svix no longer
        keeps events for it. A later poll with the same `name`, `arguments` and
        `subscriber` makes a new subscription.

        The request succeeds if the subscription doesn't exist, so it can be
        repeated."""
        await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/poll/unsubscribe",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_poll_unsubscribe_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )

    async def poll(
        self,
        app_id: str,
        mcp_events_poll_in: McpEventsPollIn,
        options: EndpointMcpEventsPollOptions = (EndpointMcpEventsPollOptions()),
    ) -> McpEventsPollOut:
        """Poll an MCP Events subscription.

        Forward an MCP server's `events/poll` requests here, and return the
        response's `events`, `cursor`, `truncated`, `hasMore`, and `nextPollMs`
        as the `events/poll` result.

        The first poll makes the subscription, which receives events from then
        on. Each poll keeps the subscription for `ttlMs` more. A poll of an expired
        subscription makes a new one.

        A poll doesn't enable a subscription whose polling endpoint is disabled.
        Such a subscription gets no new events until the polling endpoint is
        enabled."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/poll",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_poll_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return McpEventsPollOut.model_validate(response.json())


class EndpointMcpEvents(ApiBaseSync):
    def subscribe(
        self,
        app_id: str,
        mcp_events_subscribe_in: McpEventsSubscribeIn,
        options: EndpointMcpEventsSubscribeOptions = (
            EndpointMcpEventsSubscribeOptions()
        ),
    ) -> McpEventsSubscribeOut:
        """Create or refresh an MCP Events subscription."""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/subscribe",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_subscribe_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return McpEventsSubscribeOut.model_validate(response.json())

    def unsubscribe(
        self,
        app_id: str,
        mcp_events_unsubscribe_in: McpEventsUnsubscribeIn,
        options: EndpointMcpEventsUnsubscribeOptions = (
            EndpointMcpEventsUnsubscribeOptions()
        ),
    ) -> McpEventsUnsubscribeOut:
        """Stop an MCP Events subscription.

        Forward an MCP server's `events/unsubscribe` requests here. The
        subscription's endpoint is deleted. Unsubscribing from a subscription that
        doesn't exist succeeds, so this can be repeated.

        To end a subscription on the server's side, e.g. when a user removes it,
        set `terminate` to also tell the subscriber that it ended. The response's
        `terminatedDelivered` says whether the subscriber acknowledged it."""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/unsubscribe",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_unsubscribe_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return McpEventsUnsubscribeOut.model_validate(response.json())

    def poll_unsubscribe(
        self,
        app_id: str,
        mcp_events_poll_unsubscribe_in: McpEventsPollUnsubscribeIn,
        options: EndpointMcpEventsPollUnsubscribeOptions = (
            EndpointMcpEventsPollUnsubscribeOptions()
        ),
    ) -> None:
        """Stop an MCP Events poll subscription.

        The polling endpoint of the subscription is deleted, and Svix no longer
        keeps events for it. A later poll with the same `name`, `arguments` and
        `subscriber` makes a new subscription.

        The request succeeds if the subscription doesn't exist, so it can be
        repeated."""
        self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/poll/unsubscribe",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_poll_unsubscribe_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )

    def poll(
        self,
        app_id: str,
        mcp_events_poll_in: McpEventsPollIn,
        options: EndpointMcpEventsPollOptions = (EndpointMcpEventsPollOptions()),
    ) -> McpEventsPollOut:
        """Poll an MCP Events subscription.

        Forward an MCP server's `events/poll` requests here, and return the
        response's `events`, `cursor`, `truncated`, `hasMore`, and `nextPollMs`
        as the `events/poll` result.

        The first poll makes the subscription, which receives events from then
        on. Each poll keeps the subscription for `ttlMs` more. A poll of an expired
        subscription makes a new one.

        A poll doesn't enable a subscription whose polling endpoint is disabled.
        Such a subscription gets no new events until the polling endpoint is
        enabled."""
        response = self._request_sync(
            method="post",
            path="/api/v1/app/{app_id}/mcp-events/poll",
            path_params={
                "app_id": app_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=mcp_events_poll_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )
        return McpEventsPollOut.model_validate(response.json())
