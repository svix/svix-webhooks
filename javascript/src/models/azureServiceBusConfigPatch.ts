// this file is @generated
import {
  type AzureServiceBusAuthIn,
  AzureServiceBusAuthInSerializer,
} from "./azureServiceBusAuthIn";

export interface AzureServiceBusConfigPatch {
  namespace?: string | null;
  queueOrTopic?: string;
  auth?: AzureServiceBusAuthIn;
  endpointUrl?: string | null;
}

export const AzureServiceBusConfigPatchSerializer = {
  _fromJsonObject(object: any): AzureServiceBusConfigPatch {
    return {
      namespace: object["namespace"],
      queueOrTopic: object["queueOrTopic"],
      auth:
        object["auth"] != null
          ? AzureServiceBusAuthInSerializer._fromJsonObject(object["auth"])
          : undefined,
      endpointUrl: object["endpointUrl"],
    };
  },

  _toJsonObject(self: AzureServiceBusConfigPatch): any {
    return {
      namespace: self.namespace,
      queueOrTopic: self.queueOrTopic,
      auth:
        self.auth != null
          ? AzureServiceBusAuthInSerializer._toJsonObject(self.auth)
          : undefined,
      endpointUrl: self.endpointUrl,
    };
  },
};
