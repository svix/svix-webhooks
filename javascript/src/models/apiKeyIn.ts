// this file is @generated

export interface ApiKeyIn {
  /** The API key's name. */
  name: string;
  /** Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Omit this field or set it to null for unrestricted access. */
  scopes?: string[] | null;
}

export const ApiKeyInSerializer = {
  _fromJsonObject(object: any): ApiKeyIn {
    return {
      name: object["name"],
      scopes: object["scopes"],
    };
  },

  _toJsonObject(self: ApiKeyIn): any {
    return {
      name: self.name,
      scopes: self.scopes,
    };
  },
};
