# this file is @generated
import typing as t

from .common import BaseModel


class StreamEventTypeIn(BaseModel):
    name: str
    """The event type's name"""

    description: t.Optional[str] = None

    feature_flags: t.Optional[t.List[str]] = None

    feature_flags_query: t.Optional[str] = None
    """Array value filter for feature flags.

    Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.

    [docs]: https://docs.svix.com/array-value-filters"""

    deprecated: t.Optional[bool] = None

    archived: t.Optional[bool] = None
