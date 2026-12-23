// this file is @generated

export interface ApiKeyUpdate {
  /** The API key's name. */
  name: string;
}

export const ApiKeyUpdateSerializer = {
  _fromJsonObject(object: any): ApiKeyUpdate {
    return {
      name: object["name"],
    };
  },

  _toJsonObject(self: ApiKeyUpdate): any {
    return {
      name: self.name,
    };
  },
};
