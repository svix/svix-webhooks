// this file is @generated

export interface McpEventsPollIn {
  /** The event to poll. It must be an existing event type. */
  name: string;
  /**
   * The filter arguments of the `events/poll` request, as described by the
   * event's `inputSchema`. Together with `name` and `subscriber` they
   * identify the subscription.
   *
   * They're stored in the polling endpoint's `mcpEventArguments` metadata,
   * but aren't used to filter messages; use `channels` for that.
   */
  arguments?: any;
  /**
   * The `cursor` of the previous poll's response. Omit it or set it to
   * `null` on the first poll.
   *
   * Without a cursor, the poll returns no events. The cursor of its response
   * starts with the next event. Send the cursor of each response in the next poll.
   * If a response is lost, poll again with the previous cursor to get the
   * same events.
   *
   * If Svix didn't return the cursor for this subscription, the poll starts
   * with the next event and sets `truncated` in the response. Such a cursor
   * is, for example, a cursor of a deleted subscription.
   */
  cursor?: string | null;
  /**
   * Only return events that are at most this old, in milliseconds. The age
   * of a scheduled message starts at its `deliverAt`. This has no effect
   * without a cursor.
   */
  maxAgeMs?: number | null;
  /** The maximum number of events to return. The default is 50. */
  maxEvents?: number | null;
  /**
   * Identifies the subscriber, for example the principal of the MCP client.
   * Subscribers that poll the same event with the same arguments each get
   * all events.
   */
  subscriber?: string | null;
  /**
   * How long the subscription lasts after the last poll, in milliseconds.
   * Omit for the default of 7 days, or set to `null` for a subscription that
   * never expires. Svix doesn't keep events for a subscription that
   * expired.
   *
   * A poll never makes the lifetime of a subscription shorter. If polls send
   * different values, the subscription lasts until the latest expiry. After
   * a poll sends `null`, only an unsubscribe ends the subscription.
   */
  ttlMs?: number | null;
  /**
   * Only return messages with one of these channels, for example ones
   * derived from `arguments`. Omit to return all messages of the event
   * type.
   *
   * The channels of a subscription can't change. Each poll of a
   * subscription must send the channels of its first poll.
   */
  channels?: string[] | null;
}

export const McpEventsPollInSerializer = {
  _fromJsonObject(object: any): McpEventsPollIn {
    return {
      name: object["name"],
      arguments: object["arguments"],
      cursor: object["cursor"],
      maxAgeMs: object["maxAgeMs"],
      maxEvents: object["maxEvents"],
      subscriber: object["subscriber"],
      ttlMs: object["ttlMs"],
      channels: object["channels"],
    };
  },

  _toJsonObject(self: McpEventsPollIn): any {
    return {
      name: self.name,
      arguments: self.arguments,
      cursor: self.cursor,
      maxAgeMs: self.maxAgeMs,
      maxEvents: self.maxEvents,
      subscriber: self.subscriber,
      ttlMs: self.ttlMs,
      channels: self.channels,
    };
  },
};
