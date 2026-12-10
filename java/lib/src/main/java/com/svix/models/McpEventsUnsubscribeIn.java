// This file is @generated
package com.svix.models;

import com.fasterxml.jackson.annotation.JsonAutoDetect;
import com.fasterxml.jackson.annotation.JsonAutoDetect.Visibility;
import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.annotation.JsonProperty;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.svix.Utils;

import lombok.EqualsAndHashCode;
import lombok.ToString;

@ToString
@EqualsAndHashCode
@JsonInclude(JsonInclude.Include.NON_NULL)
@JsonAutoDetect(getterVisibility = Visibility.NONE, setterVisibility = Visibility.NONE)
public class McpEventsUnsubscribeIn {
    @JsonProperty private String name;
    @JsonProperty private Object arguments;
    @JsonProperty private McpEventsUnsubscribeDeliveryIn delivery;
    @JsonProperty private McpEventsErrorIn terminate;

    public McpEventsUnsubscribeIn() {}

    public McpEventsUnsubscribeIn name(String name) {
        this.name = name;
        return this;
    }

    /**
     * The event the subscription was made for.
     *
     * @return name
     */
    @javax.annotation.Nonnull
    public String getName() {
        return name;
    }

    public void setName(String name) {
        this.name = name;
    }

    public McpEventsUnsubscribeIn arguments(Object arguments) {
        this.arguments = arguments;
        return this;
    }

    /**
     * The filter arguments the subscription was made with, as given to `events/subscribe`. See
     * [Stop a
     * subscription](https://developers.openai.com/plugins/build/mcp-events#stop-a-subscription) in
     * OpenAI's MCP Events docs.
     *
     * @return arguments
     */
    @javax.annotation.Nullable
    public Object getArguments() {
        return arguments;
    }

    public void setArguments(Object arguments) {
        this.arguments = arguments;
    }

    public McpEventsUnsubscribeIn delivery(McpEventsUnsubscribeDeliveryIn delivery) {
        this.delivery = delivery;
        return this;
    }

    /**
     * Get delivery
     *
     * @return delivery
     */
    @javax.annotation.Nonnull
    public McpEventsUnsubscribeDeliveryIn getDelivery() {
        return delivery;
    }

    public void setDelivery(McpEventsUnsubscribeDeliveryIn delivery) {
        this.delivery = delivery;
    }

    public McpEventsUnsubscribeIn terminate(McpEventsErrorIn terminate) {
        this.terminate = terminate;
        return this;
    }

    /**
     * Tells the subscriber that its subscription ended, for subscriptions that end on the server's
     * side, e.g. because a user removed it or its access was revoked. Omit it when forwarding an
     * `events/unsubscribe` request, since the subscriber ended the subscription itself.
     *
     * <p>The subscription is deleted, then a signed `{"type": "terminated", "error": ...}` envelope
     * with this error is sent to its callback URL. See [Subscription
     * termination](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/seps/3415-events-extension.md#subscription-termination)
     *
     * @return terminate
     */
    @javax.annotation.Nullable
    public McpEventsErrorIn getTerminate() {
        return terminate;
    }

    public void setTerminate(McpEventsErrorIn terminate) {
        this.terminate = terminate;
    }

    /**
     * Create an instance of McpEventsUnsubscribeIn given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of McpEventsUnsubscribeIn
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     McpEventsUnsubscribeIn
     */
    public static McpEventsUnsubscribeIn fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, McpEventsUnsubscribeIn.class);
    }

    /**
     * Convert an instance of McpEventsUnsubscribeIn to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
