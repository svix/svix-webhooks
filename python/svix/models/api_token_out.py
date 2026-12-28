# this file is @generated
import typing as t
from datetime import datetime

from .common import BaseModel


class ApiTokenOut(BaseModel):
    token: str
    """The API key secret. This is only returned when the key is created."""

    id: str
    """The API key's ID."""

    name: t.Optional[str] = None
    """The API key's name."""

    created_at: datetime
    """When the API key was created."""

    expires_at: t.Optional[datetime] = None
    """When the API key expires. Null means it does not expire."""

    scopes: t.Optional[t.List[str]] = None
    """The scopes assigned to this API key. Each scope is a `resource:Action` pair, such as `message:Read`. Null means the key is unrestricted."""
