// this file is @generated

export interface EndpointOut {
  /** The Endpoint's ID. */
  id: string;
  metadata: { [key: string]: string };
  url: string;
  description: string;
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
  /** List of message channels this endpoint listens to (omit for all). */
  channels?: string[] | null;
  /**
   * Array value filter for message channels this endpoint listens to.
   *
   * Mutually exclusive with `channels`. See [docs] for the filter syntax.
   *
   * [docs]: https://docs.svix.com/array-value-filters
   */
  channelsQuery?: string | null;
  createdAt: Date;
  updatedAt: Date;
  /**
   * When the endpoint expires, if ever.
   *
   * No messages are sent to the endpoint after this time.
   */
  expiry?: Date | null;
}

export const EndpointOutSerializer = {
  _fromJsonObject(object: any): EndpointOut {
    return {
      id: object["id"],
      metadata: object["metadata"],
      url: object["url"],
      description: object["description"],
      throttleRate: object["throttleRate"],
      uid: object["uid"],
      disabled: object["disabled"],
      eventTypes: object["eventTypes"],
      channels: object["channels"],
      channelsQuery: object["channelsQuery"],
      createdAt: new Date(object["createdAt"]),
      updatedAt: new Date(object["updatedAt"]),
      expiry: object["expiry"] ? new Date(object["expiry"]) : null,
    };
  },

  _toJsonObject(self: EndpointOut): any {
    return {
      id: self.id,
      metadata: self.metadata,
      url: self.url,
      description: self.description,
      throttleRate: self.throttleRate,
      uid: self.uid,
      disabled: self.disabled,
      eventTypes: self.eventTypes,
      channels: self.channels,
      channelsQuery: self.channelsQuery,
      createdAt: self.createdAt,
      updatedAt: self.updatedAt,
      expiry: self.expiry,
    };
  },
};
