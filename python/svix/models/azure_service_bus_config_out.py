# this file is @generated
import typing as t

from .azure_service_bus_auth_out import AzureServiceBusAuthOut
from .common import BaseModel


class AzureServiceBusConfigOut(BaseModel):
    namespace: t.Optional[str] = None

    queue_or_topic: str

    auth: AzureServiceBusAuthOut

    endpoint_url: t.Optional[str] = None
