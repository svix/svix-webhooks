# this file is @generated
import typing as t

from .common import BaseModel


class McpEventsUnsubscribeOut(BaseModel):
    terminated_delivered: t.Optional[bool] = None
    """Whether the subscriber acknowledged the `terminated` envelope with a
    2xx response. Always `false` if `terminate` wasn't set or the
    subscription doesn't exist."""
