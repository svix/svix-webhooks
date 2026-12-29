# this file is @generated
import typing as t

from .common import BaseModel


class ApiKeyExpireIn(BaseModel):
    expiry: t.Optional[int] = None
    """How many seconds until the API key is expired. Set to 0 to expire it immediately."""
