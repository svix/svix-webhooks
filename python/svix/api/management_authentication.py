# This file is @generated
from .common import ApiBaseAsync, ApiBaseSync
from .management_authentication_api_key import (
    ManagementAuthenticationApiKey,
    ManagementAuthenticationApiKeyAsync,
)


class ManagementAuthenticationAsync(ApiBaseAsync):
    @property
    def api_key(self) -> ManagementAuthenticationApiKeyAsync:
        return ManagementAuthenticationApiKeyAsync(self._client, self._httpx_client)


class ManagementAuthentication(ApiBaseSync):
    @property
    def api_key(self) -> ManagementAuthenticationApiKey:
        return ManagementAuthenticationApiKey(self._client, self._httpx_client)
