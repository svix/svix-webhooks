# This file is @generated
import typing as t
from dataclasses import dataclass

from .. import models
from ..models import (
    ApiKeyCensoredOut,
    ApiKeyExpireIn,
    ApiKeyIn,
    ApiKeyOut,
    ApiKeyPatch,
    ApiKeyUpdate,
    ListResponseApiKeyCensoredOut,
)
from .common import ApiBaseAsync, ApiBaseSync, BaseOptions, serialize_params


@dataclass
class ManagementAuthenticationApiKeyExpireOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


@dataclass
class ManagementAuthenticationApiKeyListOptions(BaseOptions):
    limit: t.Optional[int] = None
    """Limit the number of returned items"""
    iterator: t.Optional[str] = None
    """The iterator returned from a prior invocation"""
    order: t.Optional[models.Ordering] = None
    """The sorting order of the returned items"""

    def _query_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "limit": self.limit,
                "iterator": self.iterator,
                "order": self.order,
            }
        )


@dataclass
class ManagementAuthenticationApiKeyCreateOptions(BaseOptions):
    idempotency_key: t.Optional[str] = None

    def _header_params(self) -> t.Dict[str, str]:
        return serialize_params(
            {
                "idempotency-key": self.idempotency_key,
            }
        )


class ManagementAuthenticationApiKeyAsync(ApiBaseAsync):
    async def expire(
        self,
        env_id: str,
        key_id: str,
        api_key_expire_in: ApiKeyExpireIn,
        options: ManagementAuthenticationApiKeyExpireOptions = (
            ManagementAuthenticationApiKeyExpireOptions()
        ),
    ) -> None:
        """Expire the selected API key."""
        await self._request_asyncio(
            method="post",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}/expire",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=api_key_expire_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )

    async def get(self, env_id: str, key_id: str) -> ApiKeyCensoredOut:
        """Get an API key."""
        response = await self._request_asyncio(
            method="get",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
        )
        return ApiKeyCensoredOut.model_validate(response.json())

    async def update(
        self, env_id: str, key_id: str, api_key_update: ApiKeyUpdate
    ) -> ApiKeyCensoredOut:
        """Update an API key."""
        response = await self._request_asyncio(
            method="put",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
            json_body=api_key_update.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return ApiKeyCensoredOut.model_validate(response.json())

    async def patch(
        self, env_id: str, key_id: str, api_key_patch: ApiKeyPatch
    ) -> ApiKeyCensoredOut:
        """Patch an API key."""
        response = await self._request_asyncio(
            method="patch",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
            json_body=api_key_patch.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return ApiKeyCensoredOut.model_validate(response.json())

    async def list(
        self,
        env_id: str,
        options: ManagementAuthenticationApiKeyListOptions = (
            ManagementAuthenticationApiKeyListOptions()
        ),
    ) -> ListResponseApiKeyCensoredOut:
        """List all API keys."""
        response = await self._request_asyncio(
            method="get",
            path="/api/v1/management/authentication/{env_id}/api-key",
            path_params={
                "env_id": env_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return ListResponseApiKeyCensoredOut.model_validate(response.json())

    async def create(
        self,
        env_id: str,
        api_key_in: ApiKeyIn,
        options: ManagementAuthenticationApiKeyCreateOptions = (
            ManagementAuthenticationApiKeyCreateOptions()
        ),
    ) -> ApiKeyOut:
        """Create a new API key."""
        response = await self._request_asyncio(
            method="post",
            path="/api/v1/management/authentication/{env_id}/api-key",
            path_params={
                "env_id": env_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=api_key_in.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return ApiKeyOut.model_validate(response.json())


class ManagementAuthenticationApiKey(ApiBaseSync):
    def expire(
        self,
        env_id: str,
        key_id: str,
        api_key_expire_in: ApiKeyExpireIn,
        options: ManagementAuthenticationApiKeyExpireOptions = (
            ManagementAuthenticationApiKeyExpireOptions()
        ),
    ) -> None:
        """Expire the selected API key."""
        self._request_sync(
            method="post",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}/expire",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=api_key_expire_in.model_dump_json(
                exclude_unset=True, by_alias=True
            ),
        )

    def get(self, env_id: str, key_id: str) -> ApiKeyCensoredOut:
        """Get an API key."""
        response = self._request_sync(
            method="get",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
        )
        return ApiKeyCensoredOut.model_validate(response.json())

    def update(
        self, env_id: str, key_id: str, api_key_update: ApiKeyUpdate
    ) -> ApiKeyCensoredOut:
        """Update an API key."""
        response = self._request_sync(
            method="put",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
            json_body=api_key_update.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return ApiKeyCensoredOut.model_validate(response.json())

    def patch(
        self, env_id: str, key_id: str, api_key_patch: ApiKeyPatch
    ) -> ApiKeyCensoredOut:
        """Patch an API key."""
        response = self._request_sync(
            method="patch",
            path="/api/v1/management/authentication/{env_id}/api-key/{key_id}",
            path_params={
                "env_id": env_id,
                "key_id": key_id,
            },
            json_body=api_key_patch.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return ApiKeyCensoredOut.model_validate(response.json())

    def list(
        self,
        env_id: str,
        options: ManagementAuthenticationApiKeyListOptions = (
            ManagementAuthenticationApiKeyListOptions()
        ),
    ) -> ListResponseApiKeyCensoredOut:
        """List all API keys."""
        response = self._request_sync(
            method="get",
            path="/api/v1/management/authentication/{env_id}/api-key",
            path_params={
                "env_id": env_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
        )
        return ListResponseApiKeyCensoredOut.model_validate(response.json())

    def create(
        self,
        env_id: str,
        api_key_in: ApiKeyIn,
        options: ManagementAuthenticationApiKeyCreateOptions = (
            ManagementAuthenticationApiKeyCreateOptions()
        ),
    ) -> ApiKeyOut:
        """Create a new API key."""
        response = self._request_sync(
            method="post",
            path="/api/v1/management/authentication/{env_id}/api-key",
            path_params={
                "env_id": env_id,
            },
            query_params=options._query_params(),
            header_params=options._header_params(),
            json_body=api_key_in.model_dump_json(exclude_unset=True, by_alias=True),
        )
        return ApiKeyOut.model_validate(response.json())
