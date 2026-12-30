# this file is @generated
import typing as t

from .common import BaseModel


class ApiKeyIn(BaseModel):
    name: str
    """The API key's name."""

    scopes: t.Optional[t.List[str]] = None
    """Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Omit this field or set it to null for unrestricted access."""
