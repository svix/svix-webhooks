// this file is @generated
import { type McpEventsErrorIn, McpEventsErrorInSerializer } from "./mcpEventsErrorIn";
import {
  type McpEventsUnsubscribeDeliveryIn,
  McpEventsUnsubscribeDeliveryInSerializer,
} from "./mcpEventsUnsubscribeDeliveryIn";

export interface McpEventsUnsubscribeIn {
  /** The event the subscription was made for. */
  name: string;
  /**
   * The filter arguments the subscription was made with, as given to
   * `events/subscribe`. See [Stop a subscription](https://developers.openai.com/plugins/build/mcp-events#stop-a-subscription)
   * in OpenAI's MCP Events docs.
   */
  arguments?: any;
  delivery: McpEventsUnsubscribeDeliveryIn;
  /**
   * Tells the subscriber that its subscription ended, for subscriptions
   * that end on the server's side, e.g. because a user removed it or its
   * access was revoked. Omit it when forwarding an `events/unsubscribe`
   * request, since the subscriber ended the subscription itself.
   *
   * The subscription is deleted, then a signed `{"type": "terminated",
   * "error": ...}` envelope with this error is sent to its callback URL.
   * See [Subscription termination](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/3415-events-extension.md#subscription-termination)
   */
  terminate?: McpEventsErrorIn | null;
}

export const McpEventsUnsubscribeInSerializer = {
  _fromJsonObject(object: any): McpEventsUnsubscribeIn {
    return {
      name: object["name"],
      arguments: object["arguments"],
      delivery: McpEventsUnsubscribeDeliveryInSerializer._fromJsonObject(
        object["delivery"]
      ),
      terminate:
        object["terminate"] != null
          ? McpEventsErrorInSerializer._fromJsonObject(object["terminate"])
          : undefined,
    };
  },

  _toJsonObject(self: McpEventsUnsubscribeIn): any {
    return {
      name: self.name,
      arguments: self.arguments,
      delivery: McpEventsUnsubscribeDeliveryInSerializer._toJsonObject(self.delivery),
      terminate:
        self.terminate != null
          ? McpEventsErrorInSerializer._toJsonObject(self.terminate)
          : undefined,
    };
  },
};
