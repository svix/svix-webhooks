# this file is @generated
import typing as t

from .common import BaseModel


class McpEventsPollUnsubscribeIn(BaseModel):
    name: str
    """The event that the polls were made for."""

    arguments: t.Optional[t.Dict[str, t.Any]] = None
    """The filter arguments that the polls were made with."""

    subscriber: t.Optional[str] = None
    """The `subscriber` that the polls were made with. Omit it if the polls
    didn't have one."""
