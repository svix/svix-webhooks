// this file is @generated

export interface McpEventsUnsubscribeOut {
  /**
   * Whether the subscriber acknowledged the `terminated` envelope with a
   * 2xx response. Always `false` if `terminate` wasn't set or the
   * subscription doesn't exist.
   */
  terminatedDelivered?: boolean | null;
}

export const McpEventsUnsubscribeOutSerializer = {
  _fromJsonObject(object: any): McpEventsUnsubscribeOut {
    return {
      terminatedDelivered: object["terminatedDelivered"],
    };
  },

  _toJsonObject(self: McpEventsUnsubscribeOut): any {
    return {
      terminatedDelivered: self.terminatedDelivered,
    };
  },
};
