// this file is @generated
import {
  type AzureServiceBusSasAuthOut,
  AzureServiceBusSasAuthOutSerializer,
} from "./azureServiceBusSasAuthOut";
// biome-ignore lint/suspicious/noEmptyInterface: backwards compat
interface _AzureServiceBusAuthOutFields {}

interface AzureServiceBusAuthOutSas {
  type: "sas";
  config: AzureServiceBusSasAuthOut;
}

export type AzureServiceBusAuthOut = _AzureServiceBusAuthOutFields &
  AzureServiceBusAuthOutSas;

export const AzureServiceBusAuthOutSerializer = {
  _fromJsonObject(object: any): AzureServiceBusAuthOut {
    const type = object["type"];

    function getConfig(type: string): any {
      switch (type) {
        case "sas":
          return AzureServiceBusSasAuthOutSerializer._fromJsonObject(object["config"]);
        default:
          throw new Error(`Unexpected type: ${type}`);
      }
    }

    return {
      type,
      config: getConfig(type),
    };
  },

  _toJsonObject(self: AzureServiceBusAuthOut): any {
    // biome-ignore lint/suspicious/noImplicitAnyLet: the return type needs to be any
    let config;
    switch (self.type) {
      case "sas":
        config = AzureServiceBusSasAuthOutSerializer._toJsonObject(self.config);
        break;
    }

    return {
      type: self.type,
      config: config,
    };
  },
};
