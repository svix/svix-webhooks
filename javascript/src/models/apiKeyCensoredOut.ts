// this file is @generated

export interface ApiKeyCensoredOut {
  /** A censored copy of the API key. */
  censoredToken: string;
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

export const ApiKeyCensoredOutSerializer = {
  _fromJsonObject(object: any): ApiKeyCensoredOut {
    return {
      censoredToken: object["censoredToken"],
      id: object["id"],
      name: object["name"],
      createdAt: new Date(object["createdAt"]),
      expiresAt: object["expiresAt"] ? new Date(object["expiresAt"]) : null,
      scopes: object["scopes"],
    };
  },

  _toJsonObject(self: ApiKeyCensoredOut): any {
    return {
      censoredToken: self.censoredToken,
      id: self.id,
      name: self.name,
      createdAt: self.createdAt,
      expiresAt: self.expiresAt,
      scopes: self.scopes,
    };
  },
};
