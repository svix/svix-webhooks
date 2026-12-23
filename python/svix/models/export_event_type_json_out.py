# this file is @generated
import typing as t

from .common import BaseModel


class ExportEventTypeJsonOut(BaseModel):
    openapi_schema: t.Dict[str, t.Any]
    """The OpenAPI 3.x schema"""

    truncated: bool
    """Was this result truncated due to the limit"""
