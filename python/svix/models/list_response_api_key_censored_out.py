# this file is @generated
import typing as t

from .api_key_censored_out import ApiKeyCensoredOut
from .common import BaseModel


class ListResponseApiKeyCensoredOut(BaseModel):
    data: t.List[ApiKeyCensoredOut]

    iterator: t.Optional[str]

    prev_iterator: t.Optional[str] = None

    done: bool
