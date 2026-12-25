// this file is @generated
package com.svix.kotlin

import com.svix.kotlin.models.EmptyResponse
import com.svix.kotlin.models.ListResponseEndpointMessageOut
import com.svix.kotlin.models.ListResponseMessageAttemptOut
import com.svix.kotlin.models.ListResponseMessageEndpointOut
import com.svix.kotlin.models.MessageAttemptOut
import com.svix.kotlin.models.MessageStatus
import com.svix.kotlin.models.StatusCodeClass
import kotlin.time.Instant
import okhttp3.Headers

data class MessageAttemptListByEndpointOptions(
    /** Limit the number of returned items */
    val limit: ULong? = null,
    /** The iterator returned from a prior invocation */
    val iterator: String? = null,
    /**
     * Filter response based on the status of the attempt: Success (0), Pending (1), Failed (2),
     * Sending (3), or Canceled (4)
     */
    val status: MessageStatus? = null,
    /** Filter response based on the HTTP status code */
    val statusCodeClass: StatusCodeClass? = null,
    /**
     * Filter response based on the channel.
     *
     * Can be a plain value or an [array value filter][docs].
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val channel: String? = null,
    /**
     * Filter response based on the tag.
     *
     * Can be a plain value or an [array value filter][docs].
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val tag: String? = null,
    /** Only include items created before a certain date */
    val before: Instant? = null,
    /** Only include items created after a certain date */
    val after: Instant? = null,
    /**
     * When `true` attempt content is included in the response.
     *
     * Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
     * without specifying this parameter.
     */
    val withContent: Boolean? = null,
    /**
     * When `true`, the message information is included in the response
     *
     * Note that message payloads are never included in the response, regardless of this flag.
     */
    val withMsg: Boolean? = null,
    /**
     * When `true`, return the Canceled (4) status in attempts.
     *
     * If `false`, canceled attempts are returned as Success (0) for backwards compatibility.
     */
    val expandedStatuses: Boolean? = null,
    /** Filter response based on the event type */
    val eventTypes: Set<String>? = null,
)

data class MessageAttemptListByMsgOptions(
    /** Limit the number of returned items */
    val limit: ULong? = null,
    /** The iterator returned from a prior invocation */
    val iterator: String? = null,
    /**
     * Filter response based on the status of the attempt: Success (0), Pending (1), Failed (2),
     * Sending (3), or Canceled (4)
     */
    val status: MessageStatus? = null,
    /** Filter response based on the HTTP status code */
    val statusCodeClass: StatusCodeClass? = null,
    /**
     * Filter response based on the channel.
     *
     * Can be a plain value or an [array value filter][docs].
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val channel: String? = null,
    /**
     * Filter response based on the tag.
     *
     * Can be a plain value or an [array value filter][docs].
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val tag: String? = null,
    /** Filter the attempts based on the attempted endpoint */
    val endpointId: String? = null,
    /** Only include items created before a certain date */
    val before: Instant? = null,
    /** Only include items created after a certain date */
    val after: Instant? = null,
    /**
     * When `true` attempt content is included in the response.
     *
     * Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
     * without specifying this parameter.
     */
    val withContent: Boolean? = null,
    /**
     * When `true`, return the Canceled (4) status in attempts.
     *
     * If `false`, canceled attempts are returned as Success (0) for backwards compatibility.
     */
    val expandedStatuses: Boolean? = null,
    /** Filter response based on the event type */
    val eventTypes: Set<String>? = null,
)

data class MessageAttemptListAttemptedMessagesOptions(
    /** Limit the number of returned items */
    val limit: ULong? = null,
    /** The iterator returned from a prior invocation */
    val iterator: String? = null,
    /**
     * Filter response based on the channel.
     *
     * Can be a plain value or an [array value filter][docs].
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val channel: String? = null,
    /**
     * Filter response based on the message tags.
     *
     * Can be a plain value or an [array value filter][docs].
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    val tag: String? = null,
    /**
     * Filter response based on the status of the attempt: Success (0), Pending (1), Failed (2),
     * Sending (3), or Canceled (4)
     */
    val status: MessageStatus? = null,
    /** Only include items created before a certain date */
    val before: Instant? = null,
    /** Only include items created after a certain date */
    val after: Instant? = null,
    /**
     * When `true` message payloads are included in the response.
     *
     * Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
     * without specifying this parameter.
     */
    val withContent: Boolean? = null,
    /**
     * When `true`, return the Canceled (4) status in attempts.
     *
     * If `false`, canceled attempts are returned as Success (0) for backwards compatibility.
     */
    val expandedStatuses: Boolean? = null,
    /** Filter response based on the event type */
    val eventTypes: Set<String>? = null,
)

data class MessageAttemptListAttemptedDestinationsOptions(
    /** Limit the number of returned items */
    val limit: ULong? = null,
    /** The iterator returned from a prior invocation */
    val iterator: String? = null,
)

data class MessageAttemptGetOptions(
    /**
     * When `true`, return the Canceled (4) status in attempts.
     *
     * If `false`, canceled attempts are returned as Success (0) for backwards compatibility.
     */
    val expandedStatuses: Boolean? = null
)

data class MessageAttemptResendOptions(val idempotencyKey: String? = null)

class MessageAttempt(private val client: SvixHttpClient) {
    /**
     * List attempts by endpoint id
     *
     * Note that by default this endpoint is limited to retrieving 90 days' worth of data relative
     * to now or, if an iterator is provided, 90 days before/after the time indicated by the
     * iterator ID. If you require data beyond those time ranges, you will need to explicitly set
     * the `before` or `after` parameter as appropriate.
     */
    suspend fun listByEndpoint(
        appId: String,
        endpointId: String,
        options: MessageAttemptListByEndpointOptions = MessageAttemptListByEndpointOptions(),
    ): ListResponseMessageAttemptOut {
        val url =
            client.newUrlBuilder().encodedPath("/api/v1/app/$appId/attempt/endpoint/$endpointId")
        options.limit?.let { url.addQueryParameter("limit", serializeQueryParam(it)) }
        options.iterator?.let { url.addQueryParameter("iterator", it) }
        options.status?.let { url.addQueryParameter("status", serializeQueryParam(it)) }
        options.statusCodeClass?.let {
            url.addQueryParameter("status_code_class", serializeQueryParam(it))
        }
        options.channel?.let { url.addQueryParameter("channel", it) }
        options.tag?.let { url.addQueryParameter("tag", it) }
        options.before?.let { url.addQueryParameter("before", serializeQueryParam(it)) }
        options.after?.let { url.addQueryParameter("after", serializeQueryParam(it)) }

        url.addQueryParameter(
            "with_content",
            options.withContent?.let { serializeQueryParam(it) } ?: "false",
        )
        options.withMsg?.let { url.addQueryParameter("with_msg", serializeQueryParam(it)) }

        url.addQueryParameter(
            "expanded_statuses",
            options.expandedStatuses?.let { serializeQueryParam(it) } ?: "true",
        )
        options.eventTypes?.let { url.addQueryParameter("event_types", serializeQueryParam(it)) }
        return client.executeRequest<Any, ListResponseMessageAttemptOut>("GET", url.build())
    }

    /**
     * List attempts by message ID.
     *
     * Note that by default this endpoint is limited to retrieving 90 days' worth of data relative
     * to now or, if an iterator is provided, 90 days before/after the time indicated by the
     * iterator ID. If you require data beyond those time ranges, you will need to explicitly set
     * the `before` or `after` parameter as appropriate.
     */
    suspend fun listByMsg(
        appId: String,
        msgId: String,
        options: MessageAttemptListByMsgOptions = MessageAttemptListByMsgOptions(),
    ): ListResponseMessageAttemptOut {
        val url = client.newUrlBuilder().encodedPath("/api/v1/app/$appId/attempt/msg/$msgId")
        options.limit?.let { url.addQueryParameter("limit", serializeQueryParam(it)) }
        options.iterator?.let { url.addQueryParameter("iterator", it) }
        options.status?.let { url.addQueryParameter("status", serializeQueryParam(it)) }
        options.statusCodeClass?.let {
            url.addQueryParameter("status_code_class", serializeQueryParam(it))
        }
        options.channel?.let { url.addQueryParameter("channel", it) }
        options.tag?.let { url.addQueryParameter("tag", it) }
        options.endpointId?.let { url.addQueryParameter("endpoint_id", it) }
        options.before?.let { url.addQueryParameter("before", serializeQueryParam(it)) }
        options.after?.let { url.addQueryParameter("after", serializeQueryParam(it)) }

        url.addQueryParameter(
            "with_content",
            options.withContent?.let { serializeQueryParam(it) } ?: "false",
        )

        url.addQueryParameter(
            "expanded_statuses",
            options.expandedStatuses?.let { serializeQueryParam(it) } ?: "true",
        )
        options.eventTypes?.let { url.addQueryParameter("event_types", serializeQueryParam(it)) }
        return client.executeRequest<Any, ListResponseMessageAttemptOut>("GET", url.build())
    }

    /**
     * List messages for a particular endpoint.
     *
     * Additionally includes metadata about the latest message attempt. The `before` parameter lets
     * you filter all items created before a certain date and is ignored if an iterator is passed.
     *
     * Note that by default this endpoint is limited to retrieving 90 days' worth of data relative
     * to now or, if an iterator is provided, 90 days before/after the time indicated by the
     * iterator ID. If you require data beyond those time ranges, you will need to explicitly set
     * the `before` or `after` parameter as appropriate.
     */
    suspend fun listAttemptedMessages(
        appId: String,
        endpointId: String,
        options: MessageAttemptListAttemptedMessagesOptions =
            MessageAttemptListAttemptedMessagesOptions(),
    ): ListResponseEndpointMessageOut {
        val url = client.newUrlBuilder().encodedPath("/api/v1/app/$appId/endpoint/$endpointId/msg")
        options.limit?.let { url.addQueryParameter("limit", serializeQueryParam(it)) }
        options.iterator?.let { url.addQueryParameter("iterator", it) }
        options.channel?.let { url.addQueryParameter("channel", it) }
        options.tag?.let { url.addQueryParameter("tag", it) }
        options.status?.let { url.addQueryParameter("status", serializeQueryParam(it)) }
        options.before?.let { url.addQueryParameter("before", serializeQueryParam(it)) }
        options.after?.let { url.addQueryParameter("after", serializeQueryParam(it)) }

        url.addQueryParameter(
            "with_content",
            options.withContent?.let { serializeQueryParam(it) } ?: "false",
        )

        url.addQueryParameter(
            "expanded_statuses",
            options.expandedStatuses?.let { serializeQueryParam(it) } ?: "true",
        )
        options.eventTypes?.let { url.addQueryParameter("event_types", serializeQueryParam(it)) }
        return client.executeRequest<Any, ListResponseEndpointMessageOut>("GET", url.build())
    }

    /**
     * List endpoints attempted by a given message.
     *
     * Additionally includes metadata about the latest message attempt. By default, endpoints are
     * listed in ascending order by ID.
     */
    suspend fun listAttemptedDestinations(
        appId: String,
        msgId: String,
        options: MessageAttemptListAttemptedDestinationsOptions =
            MessageAttemptListAttemptedDestinationsOptions(),
    ): ListResponseMessageEndpointOut {
        val url = client.newUrlBuilder().encodedPath("/api/v1/app/$appId/msg/$msgId/endpoint")
        options.limit?.let { url.addQueryParameter("limit", serializeQueryParam(it)) }
        options.iterator?.let { url.addQueryParameter("iterator", it) }
        return client.executeRequest<Any, ListResponseMessageEndpointOut>("GET", url.build())
    }

    /** `msg_id`: Use a message id or a message `eventId` */
    suspend fun get(
        appId: String,
        msgId: String,
        attemptId: String,
        options: MessageAttemptGetOptions = MessageAttemptGetOptions(),
    ): MessageAttemptOut {
        val url =
            client.newUrlBuilder().encodedPath("/api/v1/app/$appId/msg/$msgId/attempt/$attemptId")

        url.addQueryParameter(
            "expanded_statuses",
            options.expandedStatuses?.let { serializeQueryParam(it) } ?: "true",
        )
        return client.executeRequest<Any, MessageAttemptOut>("GET", url.build())
    }

    /**
     * Deletes the given attempt's response body.
     *
     * Useful when an endpoint accidentally returned sensitive content. The message can't be
     * replayed or resent once its payload has been deleted or expired.
     */
    suspend fun expungeContent(appId: String, msgId: String, attemptId: String) {
        val url =
            client
                .newUrlBuilder()
                .encodedPath("/api/v1/app/$appId/msg/$msgId/attempt/$attemptId/content")
        client.executeRequest<Any, Boolean>("DELETE", url.build())
    }

    /** Resend a message to the specified endpoint. */
    suspend fun resend(
        appId: String,
        msgId: String,
        endpointId: String,
        options: MessageAttemptResendOptions = MessageAttemptResendOptions(),
    ): EmptyResponse {
        val url =
            client
                .newUrlBuilder()
                .encodedPath("/api/v1/app/$appId/msg/$msgId/endpoint/$endpointId/resend")
        val headers = Headers.Builder()
        options.idempotencyKey?.let { headers.add("idempotency-key", it) }
        return client.executeRequest<Any, EmptyResponse>(
            "POST",
            url.build(),
            headers = headers.build(),
        )
    }
}
