// Package svix this file is @generated DO NOT EDIT
package svix

import (
	"context"
	"time"

	"github.com/svix/svix-webhooks/v2/go/internal"
	"github.com/svix/svix-webhooks/v2/go/models"
)

type Message struct {
	client *internal.SvixHttpClient
}

func newMessage(client *internal.SvixHttpClient) Message {
	return Message{client}
}

func (message Message) Poller() MessagePoller {
	return newMessagePoller(message.client)
}

type MessageListOptions struct {
	// Limit the number of returned items
	Limit *uint64
	// The iterator returned from a prior invocation
	Iterator *string
	// Filter response based on the channel.
	//
	// Can be a plain value or an [array value filter][docs].
	//
	// [docs]: https://docs.svix.com/array-value-filters
	Channel *string
	// Only include items created before a certain date.
	Before *time.Time
	// Only include items created after a certain date.
	After *time.Time
	// When `true` message payloads are included in the response.
	//
	// Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
	// without specifying this parameter.
	WithContent *bool
	// Filter messages matching the provided tag.
	//
	// Can be a plain value or an [array value filter][docs].
	//
	// [docs]: https://docs.svix.com/array-value-filters
	Tag *string
	// Filter response based on the event type
	EventTypes *[]string
}

type MessageCreateOptions struct {
	// When `true`, message payloads are included in the response.
	//
	// Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
	// without specifying this parameter.
	WithContent    *bool
	IdempotencyKey *string
}

type MessageCreateBatchOptions struct {
	IdempotencyKey *string
}

type MessagePrecheckOptions struct {
	IdempotencyKey *string
}

type MessageGetOptions struct {
	// When `true` message payloads are included in the response.
	//
	// Defaults to `false` in v2+ of the Svix SDKs, `true` in v1 or when manually making a request
	// without specifying this parameter.
	WithContent *bool
}

type MessageBulkExpungeContentOptions struct {
	IdempotencyKey *string
}

type MessageExpungeAllContentsOptions struct {
	IdempotencyKey *string
}

// List all of the application's messages.
//
// The `before` and `after` parameters let you filter all items created before or after a certain date. These can be
// used alongside an iterator to paginate over results within a certain window.
//
// Note that by default this endpoint is limited to retrieving 90 days' worth of data
// relative to now or, if an iterator is provided, 90 days before/after the time indicated
// by the iterator ID. If you require data beyond those time ranges, you will need to explicitly
// set the `before` or `after` parameter as appropriate.
func (message Message) List(
	ctx context.Context,
	appId string,
	o *MessageListOptions,
) (*models.ListResponseMessageOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	queryMap := map[string]string{}
	if o == nil {
		opts := MessageListOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("limit", o.Limit, queryMap, &err)
	internal.SerializeParamToMap("iterator", o.Iterator, queryMap, &err)
	internal.SerializeParamToMap("channel", o.Channel, queryMap, &err)
	internal.SerializeParamToMap("before", o.Before, queryMap, &err)
	internal.SerializeParamToMap("after", o.After, queryMap, &err)
	internal.SerializeParamToMap("with_content", o.WithContent, queryMap, &err)
	internal.SerializeParamToMap("tag", o.Tag, queryMap, &err)
	internal.SerializeParamToMap("event_types", o.EventTypes, queryMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[any, models.ListResponseMessageOut](
		ctx,
		message.client,
		"GET",
		"/api/v1/app/{app_id}/msg",
		pathMap,
		queryMap,
		nil,
		nil,
	)
}

// Creates a new message and dispatches it to all of the application's endpoints.
//
// The `eventId` is an optional custom unique ID. It's verified to be unique only up to a day, after that no verification will be made.
// If a message with the same `eventId` already exists for the application, a 409 conflict error will be returned.
//
// The `eventType` indicates the type and schema of the event. All messages of a certain `eventType` are expected to have the same schema. Endpoints can choose to only listen to specific event types.
// Messages can also have `channels`, which similar to event types let endpoints filter by them. Unlike event types, messages can have multiple channels, and channels don't imply a specific message content or schema.
//
// The `payload` property is the webhook's body (the actual webhook message). Svix supports payload sizes of up to 1MiB, though it's generally a good idea to keep webhook payloads small, probably no larger than 40kb.
func (message Message) Create(
	ctx context.Context,
	appId string,
	messageIn models.MessageIn,
	o *MessageCreateOptions,
) (*models.MessageOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	queryMap := map[string]string{}
	headerMap := map[string]string{}
	if o == nil {
		opts := MessageCreateOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	internal.SerializeParamToMap("with_content", o.WithContent, queryMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.MessageIn, models.MessageOut](
		ctx,
		message.client,
		"POST",
		"/api/v1/app/{app_id}/msg",
		pathMap,
		queryMap,
		headerMap,
		&messageIn,
	)
}

// Creates one or more messages in a fire-or-forget fashion.
//
// It works much like the `v1.create.message` action but is optimized for throughput, so it
// skips per-message validation feedback (such as the `eventId` uniqueness check) and doesn't
// apply back-pressure when rate limits are reached. If you need either of those guarantees,
// use `v1.create.message` instead.
//
// The entire batch may not exceed 5MB, and each individual payload may not exceed 1MiB; it's
// generally a good idea to keep webhook payloads under 40KiB.
func (message Message) CreateBatch(
	ctx context.Context,
	appId string,
	batchCreateMessagesIn models.BatchCreateMessagesIn,
	o *MessageCreateBatchOptions,
) (*models.EmptyResponse, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := MessageCreateBatchOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.BatchCreateMessagesIn, models.EmptyResponse](
		ctx,
		message.client,
		"POST",
		"/api/v1/app/{app_id}/msg/batch",
		pathMap,
		nil,
		headerMap,
		&batchCreateMessagesIn,
	)
}

// A pre-check call for `message.create` that checks whether any active endpoints are
// listening to this message.
//
// Note: most people shouldn't be using this API. Svix doesn't bill you for
// messages not actually sent, so using this API doesn't save money.
// If unsure, please ask Svix support before using this API.
func (message Message) Precheck(
	ctx context.Context,
	appId string,
	messagePrecheckIn models.MessagePrecheckIn,
	o *MessagePrecheckOptions,
) (*models.MessagePrecheckOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := MessagePrecheckOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.MessagePrecheckIn, models.MessagePrecheckOut](
		ctx,
		message.client,
		"POST",
		"/api/v1/app/{app_id}/msg/precheck/active",
		pathMap,
		nil,
		headerMap,
		&messagePrecheckIn,
	)
}

// Get a message by its ID or eventID.
func (message Message) Get(
	ctx context.Context,
	appId string,
	msgId string,
	o *MessageGetOptions,
) (*models.MessageOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
		"msg_id": msgId,
	}
	queryMap := map[string]string{}
	if o == nil {
		opts := MessageGetOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("with_content", o.WithContent, queryMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[any, models.MessageOut](
		ctx,
		message.client,
		"GET",
		"/api/v1/app/{app_id}/msg/{msg_id}",
		pathMap,
		queryMap,
		nil,
		nil,
	)
}

// Delete the given message's payload.
//
// Useful in cases when a message was accidentally sent with sensitive content.
// The message can't be replayed or resent once its payload has been deleted
// (or has expired).
func (message Message) ExpungeContent(
	ctx context.Context,
	appId string,
	msgId string,
) error {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
		"msg_id": msgId,
	}
	_, err = internal.ExecuteRequest[any, any](
		ctx,
		message.client,
		"DELETE",
		"/api/v1/app/{app_id}/msg/{msg_id}/content",
		pathMap,
		nil,
		nil,
		nil,
	)
	return err
}

// Delete the payloads from the given messages under the current application
//
// Useful in cases when a message was accidentally sent with sensitive content.
// A message can't be replayed or resent once its payload has been deleted
// (or has expired).
func (message Message) BulkExpungeContent(
	ctx context.Context,
	appId string,
	bulkExpungeContentsIn models.BulkExpungeContentsIn,
	o *MessageBulkExpungeContentOptions,
) (*models.BulkExpungeContentsOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := MessageBulkExpungeContentOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.BulkExpungeContentsIn, models.BulkExpungeContentsOut](
		ctx,
		message.client,
		"POST",
		"/api/v1/app/{app_id}/msg/bulk-expunge",
		pathMap,
		nil,
		headerMap,
		&bulkExpungeContentsIn,
	)
}

// Delete all message payloads for the application.
//
// This operation is only available in the <a href="https://svix.com/pricing" target="_blank">Enterprise</a> plan.
//
// A completed task will return a payload like the following:
// ```json
//
//	{
//	  "id": "qtask_33qen93MNuelBAq1T9G7eHLJRsF",
//	  "status": "finished",
//	  "task": "application.purge_content",
//	  "data": {
//	    "messagesPurged": 150
//	  }
//	}
//
// ```
func (message Message) ExpungeAllContents(
	ctx context.Context,
	appId string,
	o *MessageExpungeAllContentsOptions,
) (*models.ExpungeAllContentsOut, error) {
	var err error
	pathMap := map[string]string{
		"app_id": appId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := MessageExpungeAllContentsOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[any, models.ExpungeAllContentsOut](
		ctx,
		message.client,
		"POST",
		"/api/v1/app/{app_id}/msg/expunge-all-contents",
		pathMap,
		nil,
		headerMap,
		nil,
	)
}
