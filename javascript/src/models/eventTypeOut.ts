// this file is @generated

export interface EventTypeOut {
  /** The event type's name */
  name: string;
  description: string;
  /** Translated descriptions keyed by BCP 47 language tag. */
  descriptionTranslations?: { [key: string]: string } | null;
  archived?: boolean;
  deprecated: boolean;
  /** The schema for the event type for a specific version as a JSON schema. */
  schemas?: any | null;
  createdAt: Date;
  updatedAt: Date;
  /** The event type group's name */
  groupName?: string | null;
  featureFlags?: string[] | null;
  featureFlag?: string | null;
  /**
   * Array value filter for feature flags.
   *
   * Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
   *
   * [docs]: https://docs.svix.com/array-value-filters
   */
  featureFlagsQuery?: string | null;
}

export const EventTypeOutSerializer = {
  _fromJsonObject(object: any): EventTypeOut {
    return {
      name: object["name"],
      description: object["description"],
      descriptionTranslations: object["descriptionTranslations"],
      archived: object["archived"],
      deprecated: object["deprecated"],
      schemas: object["schemas"],
      createdAt: new Date(object["createdAt"]),
      updatedAt: new Date(object["updatedAt"]),
      groupName: object["groupName"],
      featureFlags: object["featureFlags"],
      featureFlag: object["featureFlag"],
      featureFlagsQuery: object["featureFlagsQuery"],
    };
  },

  _toJsonObject(self: EventTypeOut): any {
    return {
      name: self.name,
      description: self.description,
      descriptionTranslations: self.descriptionTranslations,
      archived: self.archived,
      deprecated: self.deprecated,
      schemas: self.schemas,
      createdAt: self.createdAt,
      updatedAt: self.updatedAt,
      groupName: self.groupName,
      featureFlags: self.featureFlags,
      featureFlag: self.featureFlag,
      featureFlagsQuery: self.featureFlagsQuery,
    };
  },
};
