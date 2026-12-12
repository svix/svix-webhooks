# this file is @generated
import typing as t

from pydantic import ModelWrapValidatorHandler, model_validator
from typing_extensions import Self

from .azure_service_bus_sas_auth_out import AzureServiceBusSasAuthOut
from .common import BaseModel


class AzureServiceBusAuthOut(BaseModel):
    type: t.Union[t.Literal["sas"]]
    config: t.Union[AzureServiceBusSasAuthOut]

    @model_validator(mode="wrap")
    @classmethod
    def validate_model(
        cls, data: t.Any, handler: ModelWrapValidatorHandler[Self]
    ) -> Self:
        if isinstance(data, cls):
            return handler(data)
        if "config" not in data:
            data["config"] = {}
        output = handler(data)
        if output.type == "sas":
            output.config = AzureServiceBusSasAuthOut.model_validate(
                data.get("config", {})
            )
        else:
            raise ValueError(f"Unexpected type `{output.type}`")
        return output
