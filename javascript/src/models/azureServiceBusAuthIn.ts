// this file is @generated
import {
  type AzureServiceBusSasAuthIn,
  AzureServiceBusSasAuthInSerializer,
} from "./azureServiceBusSasAuthIn";
// biome-ignore lint/suspicious/noEmptyInterface: backwards compat
interface _AzureServiceBusAuthInFields {}

interface AzureServiceBusAuthInSas {
  type: "sas";
  config: AzureServiceBusSasAuthIn;
}

export type AzureServiceBusAuthIn = _AzureServiceBusAuthInFields &
  AzureServiceBusAuthInSas;

export const AzureServiceBusAuthInSerializer = {
  _fromJsonObject(object: any): AzureServiceBusAuthIn {
    const type = object["type"];

    function getConfig(type: string): any {
      switch (type) {
        case "sas":
          return AzureServiceBusSasAuthInSerializer._fromJsonObject(object["config"]);
        default:
          throw new Error(`Unexpected type: ${type}`);
      }
    }

    return {
      type,
      config: getConfig(type),
    };
  },

  _toJsonObject(self: AzureServiceBusAuthIn): any {
    // biome-ignore lint/suspicious/noImplicitAnyLet: the return type needs to be any
    let config;
    switch (self.type) {
      case "sas":
        config = AzureServiceBusSasAuthInSerializer._toJsonObject(self.config);
        break;
    }

    return {
      type: self.type,
      config: config,
    };
  },
};
