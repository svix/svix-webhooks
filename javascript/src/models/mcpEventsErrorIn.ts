// this file is @generated

/** A JSON-RPC error, as sent in MCP Events' `terminated` envelope. */
export interface McpEventsErrorIn {
  /**
   * The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's
   * access was revoked.
   */
  code: number;
  /** The error's message, e.g. `Forbidden`. */
  message: string;
  /**
   * More information about the error, e.g.
   * `{"reason": "Access revoked"}`. Its JSON serialization must not be
   * larger than 4096 bytes.
   */
  data?: any | null;
}

export const McpEventsErrorInSerializer = {
  _fromJsonObject(object: any): McpEventsErrorIn {
    return {
      code: object["code"],
      message: object["message"],
      data: object["data"],
    };
  },

  _toJsonObject(self: McpEventsErrorIn): any {
    return {
      code: self.code,
      message: self.message,
      data: self.data,
    };
  },
};
