// this file is @generated
import {
  type AzureServiceBusAuthOut,
  AzureServiceBusAuthOutSerializer,
} from "./azureServiceBusAuthOut";

export interface AzureServiceBusConfigOut {
  namespace?: string | null;
  queueOrTopic: string;
  auth: AzureServiceBusAuthOut;
  endpointUrl?: string | null;
}

export const AzureServiceBusConfigOutSerializer = {
  _fromJsonObject(object: any): AzureServiceBusConfigOut {
    return {
      namespace: object["namespace"],
      queueOrTopic: object["queueOrTopic"],
      auth: AzureServiceBusAuthOutSerializer._fromJsonObject(object["auth"]),
      endpointUrl: object["endpointUrl"],
    };
  },

  _toJsonObject(self: AzureServiceBusConfigOut): any {
    return {
      namespace: self.namespace,
      queueOrTopic: self.queueOrTopic,
      auth: AzureServiceBusAuthOutSerializer._toJsonObject(self.auth),
      endpointUrl: self.endpointUrl,
    };
  },
};
