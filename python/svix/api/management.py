# This file is @generated
from .common import ApiBaseAsync, ApiBaseSync
from .management_authentication import (
    ManagementAuthentication,
    ManagementAuthenticationAsync,
)


class ManagementAsync(ApiBaseAsync):
    @property
    def authentication(self) -> ManagementAuthenticationAsync:
        return ManagementAuthenticationAsync(self._client, self._httpx_client)


class Management(ApiBaseSync):
    @property
    def authentication(self) -> ManagementAuthentication:
        return ManagementAuthentication(self._client, self._httpx_client)
