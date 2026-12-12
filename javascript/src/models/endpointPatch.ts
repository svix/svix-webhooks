// this file is @generated

export interface EndpointPatch {
  description?: string;
  /**
   * Maximum messages per second to send to this endpoint.
   *
   * Outgoing messages will be throttled to this rate.
   */
  throttleRate?: number | null;
  /** The Endpoint's UID. */
  uid?: string | null;
  url?: string;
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
  metadata?: { [key: string]: string };
}

export const EndpointPatchSerializer = {
  _fromJsonObject(object: any): EndpointPatch {
    return {
      description: object["description"],
      throttleRate: object["throttleRate"],
      uid: object["uid"],
      url: object["url"],
      disabled: object["disabled"],
      eventTypes: object["eventTypes"],
      channels: object["channels"],
      channelsQuery: object["channelsQuery"],
      metadata: object["metadata"],
    };
  },

  _toJsonObject(self: EndpointPatch): any {
    return {
      description: self.description,
      throttleRate: self.throttleRate,
      uid: self.uid,
      url: self.url,
      disabled: self.disabled,
      eventTypes: self.eventTypes,
      channels: self.channels,
      channelsQuery: self.channelsQuery,
      metadata: self.metadata,
    };
  },
};
