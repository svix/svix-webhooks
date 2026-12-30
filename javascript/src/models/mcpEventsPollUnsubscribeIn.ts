// this file is @generated

export interface McpEventsPollUnsubscribeIn {
  /** The event that the polls were made for. */
  name: string;
  /** The filter arguments that the polls were made with. */
  arguments?: any;
  /**
   * The `subscriber` that the polls were made with. Omit it if the polls
   * didn't have one.
   */
  subscriber?: string | null;
}

export const McpEventsPollUnsubscribeInSerializer = {
  _fromJsonObject(object: any): McpEventsPollUnsubscribeIn {
    return {
      name: object["name"],
      arguments: object["arguments"],
      subscriber: object["subscriber"],
    };
  },

  _toJsonObject(self: McpEventsPollUnsubscribeIn): any {
    return {
      name: self.name,
      arguments: self.arguments,
      subscriber: self.subscriber,
    };
  },
};
