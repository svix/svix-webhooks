// this file is @generated

export interface AzureServiceBusSasAuthIn {
  /** The name of the Shared Access policy. The policy must have the `Send` claim. */
  sharedAccessKeyName: string;
  /** The primary or secondary key of the Shared Access policy. */
  sharedAccessKey: string;
}

export const AzureServiceBusSasAuthInSerializer = {
  _fromJsonObject(object: any): AzureServiceBusSasAuthIn {
    return {
      sharedAccessKeyName: object["sharedAccessKeyName"],
      sharedAccessKey: object["sharedAccessKey"],
    };
  },

  _toJsonObject(self: AzureServiceBusSasAuthIn): any {
    return {
      sharedAccessKeyName: self.sharedAccessKeyName,
      sharedAccessKey: self.sharedAccessKey,
    };
  },
};
