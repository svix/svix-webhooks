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
public class McpEventsUnsubscribeOut {
    @JsonProperty private Boolean terminatedDelivered;

    public McpEventsUnsubscribeOut() {}

    public McpEventsUnsubscribeOut terminatedDelivered(Boolean terminatedDelivered) {
        this.terminatedDelivered = terminatedDelivered;
        return this;
    }

    /**
     * Whether the subscriber acknowledged the `terminated` envelope with a 2xx response. Always
     * `false` if `terminate` wasn't set or the subscription doesn't exist.
     *
     * @return terminatedDelivered
     */
    @javax.annotation.Nullable
    public Boolean getTerminatedDelivered() {
        return terminatedDelivered;
    }

    public void setTerminatedDelivered(Boolean terminatedDelivered) {
        this.terminatedDelivered = terminatedDelivered;
    }

    /**
     * Create an instance of McpEventsUnsubscribeOut given an JSON string
     *
     * @param jsonString JSON string
     * @return An instance of McpEventsUnsubscribeOut
     * @throws JsonProcessingException if the JSON string is invalid with respect to
     *     McpEventsUnsubscribeOut
     */
    public static McpEventsUnsubscribeOut fromJson(String jsonString)
            throws JsonProcessingException {
        return Utils.getObjectMapper().readValue(jsonString, McpEventsUnsubscribeOut.class);
    }

    /**
     * Convert an instance of McpEventsUnsubscribeOut to an JSON string
     *
     * @return JSON string
     */
    public String toJson() throws JsonProcessingException {
        return Utils.getObjectMapper().writeValueAsString(this);
    }
}
