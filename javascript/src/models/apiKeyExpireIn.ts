// this file is @generated

export interface ApiKeyExpireIn {
  /** How many seconds until the API key is expired. Set to 0 to expire it immediately. */
  expiry?: number;
}

export const ApiKeyExpireInSerializer = {
  _fromJsonObject(object: any): ApiKeyExpireIn {
    return {
      expiry: object["expiry"],
    };
  },

  _toJsonObject(self: ApiKeyExpireIn): any {
    return {
      expiry: self.expiry,
    };
  },
};
