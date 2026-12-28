// this file is @generated

export interface StreamEventTypePatch {
  description?: string | null;
  featureFlags?: string[] | null;
  /**
   * Array value filter for feature flags.
   *
   * Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
   *
   * [docs]: https://docs.svix.com/array-value-filters
   */
  featureFlagsQuery?: string | null;
  deprecated?: boolean;
  archived?: boolean;
}

export const StreamEventTypePatchSerializer = {
  _fromJsonObject(object: any): StreamEventTypePatch {
    return {
      description: object["description"],
      featureFlags: object["featureFlags"],
      featureFlagsQuery: object["featureFlagsQuery"],
      deprecated: object["deprecated"],
      archived: object["archived"],
    };
  },

  _toJsonObject(self: StreamEventTypePatch): any {
    return {
      description: self.description,
      featureFlags: self.featureFlags,
      featureFlagsQuery: self.featureFlagsQuery,
      deprecated: self.deprecated,
      archived: self.archived,
    };
  },
};
