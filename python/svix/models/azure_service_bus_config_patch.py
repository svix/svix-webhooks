# this file is @generated
import typing as t

from .azure_service_bus_auth_in import AzureServiceBusAuthIn
from .common import BaseModel


class AzureServiceBusConfigPatch(BaseModel):
    namespace: t.Optional[str] = None

    queue_or_topic: t.Optional[str] = None

    auth: t.Optional[AzureServiceBusAuthIn] = None

    endpoint_url: t.Optional[str] = None
