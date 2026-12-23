# this file is @generated
import typing as t

from .common import BaseModel


class RotateTokenIn(BaseModel):
    grace_period_seconds: t.Optional[int] = None
    """How long the old token will be valid for, in seconds.

    Valid values are between 0 (immediate expiry) and 7 days.
    The default is 24 hours."""
