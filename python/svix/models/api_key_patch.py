# this file is @generated
import typing as t

from .common import BaseModel


class ApiKeyPatch(BaseModel):
    name: t.Optional[str] = None
    """The API key's name. Omit to leave the current name unchanged."""

    scopes: t.Optional[t.List[str]] = None
    """Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Set to null to make the key unrestricted. Omit to leave the current scopes unchanged."""
