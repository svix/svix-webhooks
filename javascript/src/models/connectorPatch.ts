// this file is @generated
import { type ConnectorKind, ConnectorKindSerializer } from "./connectorKind";

export interface ConnectorPatch {
  name?: string;
  logo?: string | null;
  description?: string;
  kind?: ConnectorKind;
  instructions?: string;
  allowedEventTypes?: string[] | null;
  transformation?: string;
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

export const ConnectorPatchSerializer = {
  _fromJsonObject(object: any): ConnectorPatch {
    return {
      name: object["name"],
      logo: object["logo"],
      description: object["description"],
      kind:
        object["kind"] != null
          ? ConnectorKindSerializer._fromJsonObject(object["kind"])
          : undefined,
      instructions: object["instructions"],
      allowedEventTypes: object["allowedEventTypes"],
      transformation: object["transformation"],
      featureFlags: object["featureFlags"],
      featureFlagsQuery: object["featureFlagsQuery"],
    };
  },

  _toJsonObject(self: ConnectorPatch): any {
    return {
      name: self.name,
      logo: self.logo,
      description: self.description,
      kind:
        self.kind != null ? ConnectorKindSerializer._toJsonObject(self.kind) : undefined,
      instructions: self.instructions,
      allowedEventTypes: self.allowedEventTypes,
      transformation: self.transformation,
      featureFlags: self.featureFlags,
      featureFlagsQuery: self.featureFlagsQuery,
    };
  },
};
