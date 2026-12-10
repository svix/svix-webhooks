# this file is @generated

from .common import BaseModel


class AzureServiceBusSasAuthIn(BaseModel):
    shared_access_key_name: str
    """The name of the Shared Access policy. The policy must have the `Send` claim."""

    shared_access_key: str
    """The primary or secondary key of the Shared Access policy."""
