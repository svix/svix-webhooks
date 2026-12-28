// this file is @generated
import {
  type McpEventOccurrenceOut,
  McpEventOccurrenceOutSerializer,
} from "./mcpEventOccurrenceOut";

export interface McpEventsPollOut {
  /** The subscription's ID, which is also the UID of its polling endpoint. */
  id: string;
  events: McpEventOccurrenceOut[];
  /**
   * Send this as `cursor` in the next poll. It can be different from the
   * request's cursor, also if the response has no events.
   */
  cursor: string;
  /**
   * Whether Svix skipped events after the request's cursor. The causes are:
   * `maxAgeMs`, an expired or deleted subscription, an event whose payload
   * was deleted, or events that Svix no longer keeps. If Svix can't know
   * whether it skipped events, this is also `true`.
   */
  truncated: boolean;
  /** Whether more events are available now. If `true`, poll again at once. */
  hasMore: boolean;
  /**
   * How long to wait before the next poll, in milliseconds, if `hasMore`
   * is `false`.
   */
  nextPollMs: number;
}

export const McpEventsPollOutSerializer = {
  _fromJsonObject(object: any): McpEventsPollOut {
    return {
      id: object["id"],
      events: object["events"].map((item: McpEventOccurrenceOut) =>
        McpEventOccurrenceOutSerializer._fromJsonObject(item)
      ),
      cursor: object["cursor"],
      truncated: object["truncated"],
      hasMore: object["hasMore"],
      nextPollMs: object["nextPollMs"],
    };
  },

  _toJsonObject(self: McpEventsPollOut): any {
    return {
      id: self.id,
      events: self.events.map((item) =>
        McpEventOccurrenceOutSerializer._toJsonObject(item)
      ),
      cursor: self.cursor,
      truncated: self.truncated,
      hasMore: self.hasMore,
      nextPollMs: self.nextPollMs,
    };
  },
};
