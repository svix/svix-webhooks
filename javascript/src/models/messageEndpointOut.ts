// this file is @generated
import { type MessageStatus, MessageStatusSerializer } from "./messageStatus";
import { type MessageStatusText, MessageStatusTextSerializer } from "./messageStatusText";

export interface MessageEndpointOut {
  /** The Endpoint's ID. */
  id: string;
  status: MessageStatus;
  statusText: MessageStatusText;
  nextAttempt?: Date | null;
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

export const MessageEndpointOutSerializer = {
  _fromJsonObject(object: any): MessageEndpointOut {
    return {
      id: object["id"],
      status: MessageStatusSerializer._fromJsonObject(object["status"]),
      statusText: MessageStatusTextSerializer._fromJsonObject(object["statusText"]),
      nextAttempt: object["nextAttempt"] ? new Date(object["nextAttempt"]) : null,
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

  _toJsonObject(self: MessageEndpointOut): any {
    return {
      id: self.id,
      status: MessageStatusSerializer._toJsonObject(self.status),
      statusText: MessageStatusTextSerializer._toJsonObject(self.statusText),
      nextAttempt: self.nextAttempt,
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
