# this file is @generated
import typing as t

from .azure_service_bus_auth_in import AzureServiceBusAuthIn
from .common import BaseModel


class AzureServiceBusConfigIn(BaseModel):
    """Configuration for an Azure Service Bus sink.

    Messages are sent with the Service Bus REST API."""

    namespace: t.Optional[str] = None
    """The Service Bus namespace name, e.g. `my-namespace` for
    `my-namespace.servicebus.windows.net`.

    Exactly one of `namespace` and `endpointUrl` must be set."""

    queue_or_topic: str
    """The name of the queue or topic to send messages to, without a trailing `/messages`."""

    auth: AzureServiceBusAuthIn
    """How to authenticate with Service Bus."""

    endpoint_url: t.Optional[str] = None
    """The URL of the namespace, for namespaces not at
    `https://{namespace}.servicebus.windows.net`, e.g. in national clouds.

    Exactly one of `namespace` and `endpointUrl` must be set."""
