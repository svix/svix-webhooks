// this file is @generated

export interface StreamEventTypeOut {
  /** The event type's name */
  name: string;
  description?: string | null;
  createdAt: Date;
  updatedAt: Date;
  deprecated: boolean;
  archived: boolean;
  featureFlags?: string[] | null;
  /**
   * Array value filter for feature flags.
   *
   * Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
   *
   * [docs]: https://docs.svix.com/array-value-filters
   */
  featureFlagsQuery?: string | null;
}

export const StreamEventTypeOutSerializer = {
  _fromJsonObject(object: any): StreamEventTypeOut {
    return {
      name: object["name"],
      description: object["description"],
      createdAt: new Date(object["createdAt"]),
      updatedAt: new Date(object["updatedAt"]),
      deprecated: object["deprecated"],
      archived: object["archived"],
      featureFlags: object["featureFlags"],
      featureFlagsQuery: object["featureFlagsQuery"],
    };
  },

  _toJsonObject(self: StreamEventTypeOut): any {
    return {
      name: self.name,
      description: self.description,
      createdAt: self.createdAt,
      updatedAt: self.updatedAt,
      deprecated: self.deprecated,
      archived: self.archived,
      featureFlags: self.featureFlags,
      featureFlagsQuery: self.featureFlagsQuery,
    };
  },
};
