// this file is @generated

export interface EndpointIn {
  url: string;
  description?: string;
  /**
   * Maximum messages per second to send to this endpoint.
   *
   * Outgoing messages will be throttled to this rate.
   */
  throttleRate?: number | null;
  /** Optional unique identifier for the endpoint. */
  uid?: string | null;
  disabled?: boolean;
  eventTypes?: string[] | null;
  /**
   * List of message channels this endpoint listens to (omit for all).
   *
   * Mutually exclusive with `channels_query`.
   */
  channels?: string[] | null;
  /**
   * Array value filter for message channels this endpoint listens to.
   *
   * Mutually exclusive with `channels`. See [docs] for the filter syntax.
   *
   * [docs]: https://docs.svix.com/array-value-filters
   */
  channelsQuery?: string | null;
  /**
   * The endpoint's verification secret.
   *
   * Format: `base64` encoded random bytes optionally prefixed with `whsec_`.
   * It is recommended to not set this and let the server generate the secret.
   */
  secret?: string | null;
  metadata?: { [key: string]: string };
  headers?: { [key: string]: string } | null;
}

export const EndpointInSerializer = {
  _fromJsonObject(object: any): EndpointIn {
    return {
      url: object["url"],
      description: object["description"],
      throttleRate: object["throttleRate"],
      uid: object["uid"],
      disabled: object["disabled"],
      eventTypes: object["eventTypes"],
      channels: object["channels"],
      channelsQuery: object["channelsQuery"],
      secret: object["secret"],
      metadata: object["metadata"],
      headers: object["headers"],
    };
  },

  _toJsonObject(self: EndpointIn): any {
    return {
      url: self.url,
      description: self.description,
      throttleRate: self.throttleRate,
      uid: self.uid,
      disabled: self.disabled,
      eventTypes: self.eventTypes,
      channels: self.channels,
      channelsQuery: self.channelsQuery,
      secret: self.secret,
      metadata: self.metadata,
      headers: self.headers,
    };
  },
};
