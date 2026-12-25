// this file is @generated

export interface RotateTokenIn {
  /**
   * How long the old token will be valid for, in seconds.
   *
   * Valid values are between 0 (immediate expiry) and 7 days.
   * The default is 24 hours.
   */
  gracePeriodSeconds?: number | null;
}

export const RotateTokenInSerializer = {
  _fromJsonObject(object: any): RotateTokenIn {
    return {
      gracePeriodSeconds: object["gracePeriodSeconds"],
    };
  },

  _toJsonObject(self: RotateTokenIn): any {
    return {
      gracePeriodSeconds: self.gracePeriodSeconds,
    };
  },
};
