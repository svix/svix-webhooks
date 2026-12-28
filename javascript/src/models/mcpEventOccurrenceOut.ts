// this file is @generated

/** An event, in the format of an MCP Events `EventOccurrence`. */
export interface McpEventOccurrenceOut {
  /** The `eventId` of the message, or the message's ID if it has none. */
  eventId: string;
  /** The event type's name */
  name: string;
  timestamp: Date;
  /** The payload of the message. */
  data: any;
}

export const McpEventOccurrenceOutSerializer = {
  _fromJsonObject(object: any): McpEventOccurrenceOut {
    return {
      eventId: object["eventId"],
      name: object["name"],
      timestamp: new Date(object["timestamp"]),
      data: object["data"],
    };
  },

  _toJsonObject(self: McpEventOccurrenceOut): any {
    return {
      eventId: self.eventId,
      name: self.name,
      timestamp: self.timestamp,
      data: self.data,
    };
  },
};
