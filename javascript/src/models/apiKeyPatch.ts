// this file is @generated

export interface ApiKeyPatch {
  /** The API key's name. Omit to leave the current name unchanged. */
  name?: string | null;
  /** Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Set to null to make the key unrestricted. Omit to leave the current scopes unchanged. */
  scopes?: string[] | null;
}

export const ApiKeyPatchSerializer = {
  _fromJsonObject(object: any): ApiKeyPatch {
    return {
      name: object["name"],
      scopes: object["scopes"],
    };
  },

  _toJsonObject(self: ApiKeyPatch): any {
    return {
      name: self.name,
      scopes: self.scopes,
    };
  },
};
