// this file is @generated

export interface ApiTokenOut {
  /** The API key secret. This is only returned when the key is created. */
  token: string;
  /** The API key's ID. */
  id: string;
  /** The API key's name. */
  name?: string | null;
  /** When the API key was created. */
  createdAt: Date;
  /** When the API key expires. Null means it does not expire. */
  expiresAt?: Date | null;
  /** The scopes assigned to this API key. Each scope is a `resource:Action` pair, such as `message:Read`. Null means the key is unrestricted. */
  scopes?: string[] | null;
}

export const ApiTokenOutSerializer = {
  _fromJsonObject(object: any): ApiTokenOut {
    return {
      token: object["token"],
      id: object["id"],
      name: object["name"],
      createdAt: new Date(object["createdAt"]),
      expiresAt: object["expiresAt"] ? new Date(object["expiresAt"]) : null,
      scopes: object["scopes"],
    };
  },

  _toJsonObject(self: ApiTokenOut): any {
    return {
      token: self.token,
      id: self.id,
      name: self.name,
      createdAt: self.createdAt,
      expiresAt: self.expiresAt,
      scopes: self.scopes,
    };
  },
};
