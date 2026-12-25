// this file is @generated

export interface AzureServiceBusSasAuthOut {
  sharedAccessKeyName: string;
}

export const AzureServiceBusSasAuthOutSerializer = {
  _fromJsonObject(object: any): AzureServiceBusSasAuthOut {
    return {
      sharedAccessKeyName: object["sharedAccessKeyName"],
    };
  },

  _toJsonObject(self: AzureServiceBusSasAuthOut): any {
    return {
      sharedAccessKeyName: self.sharedAccessKeyName,
    };
  },
};
