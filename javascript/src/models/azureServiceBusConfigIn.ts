// this file is @generated
import {
  type AzureServiceBusAuthIn,
  AzureServiceBusAuthInSerializer,
} from "./azureServiceBusAuthIn";

/**
 * Configuration for an Azure Service Bus sink.
 *
 * Messages are sent with the Service Bus REST API.
 */
export interface AzureServiceBusConfigIn {
  /**
   * The Service Bus namespace name, e.g. `my-namespace` for
   * `my-namespace.servicebus.windows.net`.
   *
   * Exactly one of `namespace` and `endpointUrl` must be set.
   */
  namespace?: string | null;
  /** The name of the queue or topic to send messages to, without a trailing `/messages`. */
  queueOrTopic: string;
  /** How to authenticate with Service Bus. */
  auth: AzureServiceBusAuthIn;
  /**
   * The URL of the namespace, for namespaces not at
   * `https://{namespace}.servicebus.windows.net`, e.g. in national clouds.
   *
   * Exactly one of `namespace` and `endpointUrl` must be set.
   */
  endpointUrl?: string | null;
}

export const AzureServiceBusConfigInSerializer = {
  _fromJsonObject(object: any): AzureServiceBusConfigIn {
    return {
      namespace: object["namespace"],
      queueOrTopic: object["queueOrTopic"],
      auth: AzureServiceBusAuthInSerializer._fromJsonObject(object["auth"]),
      endpointUrl: object["endpointUrl"],
    };
  },

  _toJsonObject(self: AzureServiceBusConfigIn): any {
    return {
      namespace: self.namespace,
      queueOrTopic: self.queueOrTopic,
      auth: AzureServiceBusAuthInSerializer._toJsonObject(self.auth),
      endpointUrl: self.endpointUrl,
    };
  },
};
