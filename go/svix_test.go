package svix_test

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math/rand"
	"net/http"
	"net/url"
	"os"
	"reflect"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/jarcoal/httpmock"
	svix "github.com/svix/svix-webhooks/v2/go"
	"github.com/svix/svix-webhooks/v2/go/models"
	"github.com/svix/svix-webhooks/v2/go/utils"
)

var endpointOurStr = `
{
  "id": "ep_1srOrx2ZWZBpBUvZwXKQmoEYga2",
  "metadata": {
    "property1": "string",
    "property2": "string"
  },
  "description": "string",
  "throttleRate": 0,
  "uid": "unique-identifier",
  "url": "https://example.com/webhook/",
  "version": 1,
  "disabled": false,
  "eventTypes": [
    "user.signup",
    "user.deleted"
  ],
  "channels": [
    "project_123",
    "group_2"
  ],
  "createdAt": "2019-08-24T14:15:22Z",
  "updatedAt": "2019-08-24T14:15:22Z"
}`

var listAttemptOut = `{
  "data": [
    {
      "url": "https://example.com/webhook/",
      "response": "{}",
      "responseStatusCode": 200,
      "responseDurationMs": 0,
      "status": 0,
      "statusText": "success",
      "triggerType": 0,
      "msgId": "msg_1srOrx2ZWZBpBUvZwXKQmoEYga2",
      "endpointId": "ep_1srOrx2ZWZBpBUvZwXKQmoEYga2",
      "id": "atmpt_1srOrx2ZWZBpBUvZwXKQmoEYga2",
      "timestamp": "2019-08-24T14:15:22Z",
      "msg": {
        "eventId": "unique-identifier",
        "eventType": "user.signup",
        "payload": {
          "email": "test@example.com",
          "type": "user.created",
          "username": "test_user"
        },
        "channels": [
          "project_123",
          "group_2"
        ],
        "id": "msg_1srOrx2ZWZBpBUvZwXKQmoEYga2",
        "timestamp": "2019-08-24T14:15:22Z",
        "tags": [
          "project_1337"
        ]
      }
    }
  ],
  "iterator": "iterator",
  "prevIterator": "-iterator",
  "done": true
}`
var MsgOut = `{
  "eventId": "unique-identifier",
  "eventType": "user.signup",
  "payload": {
    "email": "test@example.com",
    "type": "user.created",
    "username": "test_user"
  },
  "channels": [
    "project_123",
    "group_2"
  ],
  "application": {
    "name": "My first application",
    "throttleRate": 1,
    "uid": "unique-identifier",
    "metadata": {}
  },
  "tags": [
    "my_tag",
    "other"
  ],
  "transformationsParams": {},
  "payloadRetentionPeriod": 90,
  "payloadRetentionHours": null
}`

// Builds an API client for testing against an arbitrary API server with an arbitrary token.
//
// The connection details are pulled from the environment, e.g. `SVIX_TOKEN` and `SVIX_SERVER_URL`.
// In the case that either are unset, a test that calls this function will automatically skip.
func getTestClient(t *testing.T) *svix.Svix {
	t.Helper()

	token, exists := os.LookupEnv("SVIX_TOKEN")
	if !exists {
		t.Skipf("Unable to construct test client (`SVIX_TOKEN` unset)")
		return nil
	}
	rawServerUrl, exists := os.LookupEnv("SVIX_SERVER_URL")
	if !exists {
		t.Skipf("Unable to construct test client (`SVIX_SERVER_URL` unset)")
		return nil
	}
	serverUrl, err := url.Parse(rawServerUrl)
	if err != nil {
		panic(err)
	}
	svx, err := svix.New(token, &svix.SvixOptions{
		ServerUrl: serverUrl,
		// need to explicitly use the default, which httpmock.Activate() modifies
		HTTPClient: http.DefaultClient,
	})
	if err != nil {
		panic(err)
	}
	return svx
}

// Suppresses a request error response if it's a 409
func isNotConflict(err error) error {
	if err != nil {
		var svixError *svix.Error
		if errors.As(err, &svixError) {
			if svixError.Status() == http.StatusConflict {
				// Pass if we see the suppressed status
				return nil
			}
		}
	}
	return err
}

func deleteApp(t *testing.T, ctx context.Context, client svix.Svix, app_id string) {
	err := client.Application().Delete(ctx, app_id)
	if err != nil {
		t.Error(err)
	}

}

// Runs through some common API interactions.
func TestKitchenSink(t *testing.T) {
	ctx := context.Background()
	client := getTestClient(t)

	app, err := client.Application().Create(ctx, models.ApplicationIn{
		Name: "test",
	}, nil)
	if err != nil {
		t.Fatal(err)
	}
	defer deleteApp(t, ctx, *client, app.Id)

	_, err = client.EventType().Create(ctx, models.EventTypeIn{Name: "event.started", Description: "Something started"}, nil)

	if isNotConflict(err) != nil {
		t.Fatal(err)
	}

	_, err = client.EventType().Create(ctx, models.EventTypeIn{Name: "event.ended", Description: "Something ended"}, nil)
	if isNotConflict(err) != nil {
		t.Fatal(err)
	}

	endp, err := client.Endpoint().Create(ctx, app.Id, models.EndpointIn{
		Url: "https://example.svix.com/",
	}, nil)
	if err != nil {
		t.Fatal(err)
	}

	endpPatch := models.EndpointPatch{
		EventTypes: utils.NewNullable([]string{"event.started", "event.ended"}),
	}

	patched, err := client.Endpoint().Patch(ctx, app.Id, endp.Id, endpPatch)
	if err != nil {
		t.Fatal(err)
	}

	for _, typ := range patched.EventTypes {
		if typ != "event.started" && typ != "event.ended" {
			t.Fatalf("unexpected filter type: `%s`", typ)
		}
	}
}

func TestStaticNullableString(t *testing.T) {
	app := &models.ApplicationPatch{
		Uid: utils.NewNullable("my-uid"),
	}

	if !app.Uid.IsSet() {
		t.Fatalf("app.Uid is not set but should be")
	}

	if *app.Uid.Get() != "my-uid" {
		t.Fatalf("app.Uid has unexpected value: `%s`", *app.Uid.Get())
	}

	app.Uid.Unset()
	if app.Uid.IsSet() {
		t.Fatalf("app.Uid is set but shouldn't be")
	}
}

func assertMarshalEq(v any, expected string, t *testing.T) {
	bytes, err := json.Marshal(v)
	if err != nil {
		t.Error("JSON serialization failed", err)
		return
	}

	s := string(bytes)
	if s != expected {
		t.Errorf("Unexpected serialization expected: `%s`  got: `%s`", expected, s)
	}
}

func TestModelSerialization(t *testing.T) {
	ep_in := models.EndpointIn{
		Url: "http://example.local",
	}
	assertMarshalEq(ep_in, `{"url":"http://example.local"}`, t)

	uid := "test"
	ep_in.Uid = &uid
	assertMarshalEq(ep_in, `{"url":"http://example.local","uid":"test"}`, t)

	uid = ""
	ep_in.Uid = &uid
	assertMarshalEq(ep_in, `{"url":"http://example.local","uid":""}`, t)

	metadata := make(map[string]string)
	ep_in.Uid = nil
	ep_in.Metadata = &metadata
	assertMarshalEq(ep_in, `{"url":"http://example.local","metadata":{}}`, t)

	ep_patch := models.EndpointPatch{}
	assertMarshalEq(ep_patch, `{}`, t)

	// FIXME: setting channels to `null` not currently possible
	ep_patch.Channels = utils.NewNullable([]string{})
	assertMarshalEq(ep_patch, `{"channels":[]}`, t)

	ep_patch.Channels = utils.NewNullable([]string{"foo"})
	assertMarshalEq(ep_patch, `{"channels":["foo"]}`, t)

	ep_patch.Channels = utils.NewUnsetNullable[[]string]()
	disabled := false
	ep_patch.Disabled = &disabled
	assertMarshalEq(ep_patch, `{"disabled":false}`, t)

	ep_patch.Disabled = nil
	ep_patch.Uid = utils.NewNullableFromPtr[string](nil)
	assertMarshalEq(ep_patch, `{"uid":null}`, t)
}

func TestEndpointPatchNullableListSerialization(t *testing.T) {
	// if nullable field is set, marshal should serialize that field
	ep_patch1 := models.EndpointPatch{
		Channels: utils.NewNullable([]string{"asd"}),
	}
	assertMarshalEq(ep_patch1, `{"channels":["asd"]}`, t)

	// if nullable field is explicitly set null, marshal should emit a null
	ep_patch2 := models.EndpointPatch{
		Channels: utils.NewNullableFromPtr[[]string](nil),
	}
	assertMarshalEq(ep_patch2, `{"channels":null}`, t)

	// if nullable field is omitted, marshal should omitted that field
	ep_patch3 := models.EndpointPatch{}
	assertMarshalEq(ep_patch3, `{}`, t)

}
func TestEndpointPatchNullableStringSerialization(t *testing.T) {
	// if nullable field is set, marshal should serialize that field
	ep_patch1 := models.EndpointPatch{
		Uid: utils.NewNullable("asd"),
	}
	assertMarshalEq(ep_patch1, `{"uid":"asd"}`, t)

	// if nullable field is explicitly set null, marshal should emit a null
	ep_patch2 := models.EndpointPatch{
		Uid: utils.NewNullableFromPtr[string](nil),
	}
	assertMarshalEq(ep_patch2, `{"uid":null}`, t)

	// if nullable field is omitted, marshal should omitted that field
	ep_patch3 := models.EndpointPatch{}
	assertMarshalEq(ep_patch3, `{}`, t)

}

func TestModelDeserialization(t *testing.T) {
	var ep_out models.EndpointOut

	// only required properties
	err := json.Unmarshal(
		[]byte(`{
			"id": "ep_foo",
			"metadata": {"foo": "bar"},
			"description": "x",
			"url": "http://example.local",
			"version": 1,
			"createdAt": "2019-08-24T14:15:22Z",
			"updatedAt": "2019-08-24T14:15:22Z"
		}`),
		&ep_out,
	)
	if err != nil {
		t.Fatal("JSON deserialization failed", err)
	}
	if len(ep_out.Channels) != 0 {
		t.Error("unexpected value for channels", ep_out.Channels)
	}
	if ep_out.Id != "ep_foo" {
		t.Error("unexpected value for id", ep_out.Id)
	}
	if len(ep_out.Metadata) != 1 {
		t.Error("unexpected value for metadata", ep_out.Metadata)
	}
	if ep_out.Metadata["foo"] != "bar" {
		t.Error("unexpected value for metadata", ep_out.Metadata)
	}
	if ep_out.Description != "x" {
		t.Error("unexpected value for description", ep_out.Description)
	}
	if ep_out.Disabled != nil {
		t.Error("unexpected value for disabled", ep_out.Disabled)
	}
	if len(ep_out.EventTypes) != 0 {
		t.Error("unexpected value for eventTypes", ep_out.EventTypes)
	}
	if ep_out.ThrottleRate != nil {
		t.Error("unexpected value for throttleRate", ep_out.ThrottleRate)
	}
	if ep_out.Uid != nil {
		t.Error("unexpected value for uid", ep_out.Uid)
	}
	if ep_out.Url != "http://example.local" {
		t.Error("unexpected value for url", ep_out.Url)
	}

	ep_out = models.EndpointOut{}
	// full example from API docs
	err = json.Unmarshal(
		[]byte(`{
			"id": "ep_1srOrx2ZWZBpBUvZwXKQmoEYga2",
			"metadata": {
				"property1": "string",
				"property2": "string"
			},
			"description": "string",
			"throttleRate": 0,
			"uid": "unique-ep-identifier",
			"url": "https://example.com/webhook/",
			"version": 1,
			"disabled": false,
			"eventTypes": [
				"user.signup",
				"user.deleted"
			],
			"channels": [
				"project_123",
				"group_2"
			],
			"createdAt": "2019-08-24T14:15:22Z",
			"updatedAt": "2019-08-24T14:15:22Z"
		}`),
		&ep_out,
	)
	if err != nil {
		t.Fatal("JSON deserialization failed", err)
	}
	if ep_out.Id != "ep_1srOrx2ZWZBpBUvZwXKQmoEYga2" {
		t.Error("unexpected value for id", ep_out.Id)
	}
	if len(ep_out.Metadata) != 2 {
		t.Error("unexpected value for metadata", ep_out.Metadata)
	}
	if ep_out.Metadata["property1"] != "string" {
		t.Error("unexpected value for metadata", ep_out.Metadata)
	}
	if ep_out.Metadata["property2"] != "string" {
		t.Error("unexpected value for metadata", ep_out.Metadata)
	}
	if ep_out.Description != "string" {
		t.Error("unexpected value for description", ep_out.Description)
	}
	if *ep_out.ThrottleRate != 0 {
		t.Error("unexpected value for throttleRate", ep_out.ThrottleRate)
	}
	if *ep_out.Uid != "unique-ep-identifier" {
		t.Error("unexpected value for uid", ep_out.Uid)
	}
	if ep_out.Url != "https://example.com/webhook/" {
		t.Error("unexpected value for url", ep_out.Url)
	}
	if *ep_out.Disabled != false {
		t.Error("unexpected value for disabled", ep_out.Disabled)
	}
	if len(ep_out.EventTypes) != 2 {
		t.Error("unexpected value for eventTypes", ep_out.EventTypes)
	}
	if ep_out.EventTypes[0] != "user.signup" {
		t.Error("unexpected value for eventTypes", ep_out.EventTypes)
	}
	if ep_out.EventTypes[1] != "user.deleted" {
		t.Error("unexpected value for eventTypes", ep_out.EventTypes)
	}
	if len(ep_out.Channels) != 2 {
		t.Error("unexpected value for channels", ep_out.Channels)
	}
	if ep_out.Channels[0] != "project_123" {
		t.Error("unexpected value for channels", ep_out.Channels)
	}
	if ep_out.Channels[1] != "group_2" {
		t.Error("unexpected value for channels", ep_out.Channels)
	}

	ep_out = models.EndpointOut{}
	// same example with optional / nullable fields set to null explicitly
	// (and empty metadata)
	err = json.Unmarshal(
		[]byte(`{
			"id": "ep_1srOrx2ZWZBpBUvZwXKQmoEYga2",
			"metadata": {},
			"description": "string",
			"throttleRate": null,
			"uid": null,
			"url": "https://example.com/webhook/",
			"version": 1,
			"disabled": null,
			"eventTypes": null,
			"channels": null,
			"createdAt": "2019-08-24T14:15:22Z",
			"updatedAt": "2019-08-24T14:15:22Z"
		}`),
		&ep_out,
	)
	if err != nil {
		t.Fatal("JSON deserialization failed", err)
	}
	if ep_out.Id != "ep_1srOrx2ZWZBpBUvZwXKQmoEYga2" {
		t.Error("unexpected value for id", ep_out.Id)
	}
	if len(ep_out.Metadata) != 0 {
		t.Error("unexpected value for metadata", ep_out.Metadata)
	}
	if ep_out.Description != "string" {
		t.Error("unexpected value for description", ep_out.Description)
	}
	if ep_out.ThrottleRate != nil {
		t.Error("unexpected value for throttleRate", ep_out.ThrottleRate)
	}
	if ep_out.Uid != nil {
		t.Error("unexpected value for uid", ep_out.Uid)
	}
	if ep_out.Url != "https://example.com/webhook/" {
		t.Error("unexpected value for url", ep_out.Url)
	}
	if ep_out.Disabled != nil {
		t.Error("unexpected value for disabled", ep_out.Disabled)
	}
	if len(ep_out.EventTypes) != 0 {
		t.Error("unexpected value for eventTypes", ep_out.EventTypes)
	}
	if len(ep_out.Channels) != 0 {
		t.Error("unexpected value for channels", ep_out.Channels)
	}
}

func TestUTCTimeSerialization(t *testing.T) {
	timeSince := time.Date(2025, 2, 11, 9, 12, 42, 514420438, time.UTC)
	timeUntil := time.Date(1980, 12, 30, 18, 12, 42, 438420514, time.UTC)

	appUsage := models.AppUsageStatsIn{
		Since: timeSince,
		Until: timeUntil,
	}
	assertMarshalEq(appUsage, `{"since":"2025-02-11T09:12:42.514420438Z","until":"1980-12-30T18:12:42.438420514Z"}`, t)
}

func TestUTCTimeDeserialization(t *testing.T) {
	timeSince := time.Date(2025, 2, 11, 9, 12, 42, 514420438, time.UTC)
	timeUntil := time.Date(1980, 12, 30, 18, 12, 42, 438420514, time.UTC)

	appUsageJson := `{"since":"2025-02-11T09:12:42.514420438Z","until":"1980-12-30T18:12:42.438420514Z"}`
	var appUsage models.AppUsageStatsIn
	err := json.Unmarshal([]byte(appUsageJson), &appUsage)
	if err != nil {
		t.Error(err)
	}

	if appUsage.Since != timeSince {
		t.Error("unexpected value for since", appUsage.Since)
	}
	if appUsage.Until != timeUntil {
		t.Error("unexpected value for until", appUsage.Until)
	}
}

func TestApplicationPatchNullableAgainstServer(t *testing.T) {
	ctx := context.Background()
	client := getTestClient(t)
	origUid := strconv.FormatUint(rand.Uint64(), 10)
	app, err := client.Application().Create(ctx, models.ApplicationIn{Name: "test app", Metadata: &map[string]string{"key1": "old val1", "key3": "untouched"}, Uid: &origUid}, nil)
	if err != nil {
		t.Fatal(err)
	}
	defer deleteApp(t, ctx, *client, app.Id)

	// uid is unset
	appPatch1 := models.ApplicationPatch{
		Metadata: &map[string]string{
			"key1": "val1",
			"key2": "val2",
		},
	}
	patchRes1, err := client.Application().Patch(ctx, app.Id, appPatch1)
	if err != nil {
		t.Fatal(err)
	}
	if patchRes1.Uid == nil {
		t.Errorf("Unexpected Uid %v", patchRes1)
	}
	if *patchRes1.Uid != origUid {
		t.Errorf("Unexpected Uid %v", patchRes1)
	}

	// uid is explicitly set to null
	appPatch2 := models.ApplicationPatch{
		Uid: utils.NewNullableFromPtr[string](nil),
	}
	patchRes2, err := client.Application().Patch(ctx, app.Id, appPatch2)
	if err != nil {
		t.Fatal(err)
	}
	if patchRes2.Uid != nil {
		t.Errorf("Unexpected, Uid should be null %v", patchRes2)
	}

	// new uid to override server uid
	newUid := strconv.FormatUint(rand.Uint64(), 10)
	appPatch3 := models.ApplicationPatch{
		Uid: utils.NewNullable(newUid),
	}
	patchRes3, err := client.Application().Patch(ctx, app.Id, appPatch3)
	if err != nil {
		t.Fatal(err)
	}
	if patchRes3.Uid == nil {
		t.Errorf("Unexpected Uid %v", patchRes3)
	}
	if *patchRes3.Uid != newUid {
		t.Errorf("Unexpected Uid %v", patchRes3)
	}
}

func TestEndpointPatchNullableAgainstServer(t *testing.T) {
	ctx := context.Background()
	client := getTestClient(t)
	app, err := client.Application().Create(ctx, models.ApplicationIn{Name: "test app", Metadata: &map[string]string{"key1": "old val1", "key3": "untouched"}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	defer deleteApp(t, ctx, *client, app.Id)
	endp, err := client.Endpoint().Create(ctx, app.Id, models.EndpointIn{
		Url: "https://play.svix.com",
	}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if endp.Channels != nil {
		t.Errorf("Unexpected Channels %v", endp.Channels)
	}

	// Patching channels should send the list to the server
	patch1 := models.EndpointPatch{
		Channels: utils.NewNullable([]string{"non-sorted-text", "ch2", "ch7"}),
	}
	endp2, err := client.Endpoint().Patch(ctx, app.Id, endp.Id, patch1)
	if err != nil {
		t.Fatal(err)
	}

	sort.Slice(endp2.Channels, func(i, j int) bool { return strings.ToLower(endp2.Channels[i]) < strings.ToLower(endp2.Channels[j]) })
	if !reflect.DeepEqual(endp2.Channels, []string{"ch2", "ch7", "non-sorted-text"}) {
		t.Errorf("Unexpected  Channels %v", endp2.Channels)
	}

	// Patching channels with nil should send a null to the server
	patch2 := models.EndpointPatch{
		Channels: utils.NewNullable[[]string](nil),
	}
	endp3, err := client.Endpoint().Patch(ctx, app.Id, endp.Id, patch2)
	if err != nil {
		t.Fatal(err)
	}
	// an empty slice becomes nil
	if endp3.Channels != nil {
		t.Errorf("Unexpected Channels %v", endp3.Channels)
	}
}

func TestEndpointPatchSerialization(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("PATCH", "http://testapi.test/api/v1/app/app1/endpoint/endp1",
		func(r *http.Request) (*http.Response, error) {
			defer r.Body.Close()
			body, err := io.ReadAll(r.Body)
			if err != nil {
				t.Error(err)
			}
			bodyStr := string(body)
			if bodyStr != `{"channels":null}` {
				t.Errorf("Unexpected body %s", bodyStr)
			}
			return httpmock.NewStringResponse(200, endpointOurStr), nil
		},
	)
	patch := models.EndpointPatch{
		Channels: utils.NewNullable[[]string](nil),
	}

	_, err := svx.Endpoint().Patch(ctx, "app1", "endp1", patch)
	if err != nil {
		t.Error(err)
	}
}

func TestEndpointPatchUnsetNotSentToServer(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("PATCH", "http://testapi.test/api/v1/app/app1/endpoint/endp1",
		func(r *http.Request) (*http.Response, error) {
			defer r.Body.Close()
			body, err := io.ReadAll(r.Body)
			if err != nil {
				t.Error(err)
			}
			bodyStr := string(body)
			if bodyStr != `{"uid":"here so a body is sent"}` {
				t.Errorf("Unexpected body %s", bodyStr)
			}
			return httpmock.NewStringResponse(200, endpointOurStr), nil
		},
	)
	patch := models.EndpointPatch{
		Uid: utils.NewNullable("here so a body is sent"),
		// this will not be sent to server
		Channels: utils.NewUnsetNullable[[]string](),
	}

	_, err := svx.Endpoint().Patch(ctx, "app1", "endp1", patch)
	if err != nil {
		t.Error(err)
	}
}

func TestAbleToPassNilAsSvixOptions(t *testing.T) {
	_, err := svix.New("token.eu", nil)
	if err != nil {
		t.Error(err)
	}

}

type roundTripper func(*http.Request) (*http.Response, error)

func (f roundTripper) RoundTrip(req *http.Request) (*http.Response, error) {
	return f(req)
}

func TestTransportWrapperCanModifyRequests(t *testing.T) {
	svx, err := svix.New("token.eu", &svix.SvixOptions{
		ServerUrl:  mustParseURL("http://testapi.test"),
		HTTPClient: http.DefaultClient,
		TransportWrapper: func(rt http.RoundTripper) http.RoundTripper {
			return roundTripper(func(req *http.Request) (*http.Response, error) {
				req.Header.Set("X-Custom-Header", "test-value")
				return http.DefaultTransport.RoundTrip(req)
			})
		},
	})
	if err != nil {
		t.Fatal(err)
	}

	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			if r.Header.Get("X-Custom-Header") != "test-value" {
				t.Errorf("Expected X-Custom-Header to be 'test-value', got '%s'", r.Header.Get("X-Custom-Header"))
			}
			return httpmock.NewStringResponse(200, `{"data":[],"done":true,"iterator":null,"prevIterator":null}`), nil
		},
	)

	_, err = svx.Application().List(context.Background(), nil)
	if err != nil {
		t.Error(err)
	}
}

func TestTransportWrapperDoesNotModifyProvidedHTTPClient(t *testing.T) {
	transport := &http.Transport{}
	httpClient := &http.Client{Transport: transport}
	var wrapped []http.RoundTripper
	options := &svix.SvixOptions{
		HTTPClient: httpClient,
		TransportWrapper: func(rt http.RoundTripper) http.RoundTripper {
			wrapped = append(wrapped, rt)
			return roundTripper(rt.RoundTrip)
		},
	}

	for i := 0; i < 2; i++ {
		if _, err := svix.New("token.eu", options); err != nil {
			t.Fatal(err)
		}
	}

	if httpClient.Transport != http.RoundTripper(transport) {
		t.Errorf("Expected the provided client's Transport to be unchanged, got %T", httpClient.Transport)
	}
	for i, rt := range wrapped {
		if rt != http.RoundTripper(transport) {
			t.Errorf("Expected call %d to wrap the original Transport, got %T", i, rt)
		}
	}
}

func TestMutatingProvidedHTTPClientDoesNotAffectSvixClient(t *testing.T) {
	originalCalled := false
	originalTransport := roundTripper(func(req *http.Request) (*http.Response, error) {
		originalCalled = true
		return httpmock.NewStringResponse(200, `{"data":[],"done":true,"iterator":null,"prevIterator":null}`), nil
	})
	httpClient := &http.Client{Transport: originalTransport}

	svx, err := svix.New("token.eu", &svix.SvixOptions{
		ServerUrl:  mustParseURL("http://testapi.test"),
		HTTPClient: httpClient,
	})
	if err != nil {
		t.Fatal(err)
	}

	httpClient.Transport = roundTripper(func(req *http.Request) (*http.Response, error) {
		return nil, errors.New("mutated transport should not be used")
	})

	if _, err := svx.Application().List(context.Background(), nil); err != nil {
		t.Fatalf("Expected request to use the copied HTTPClient, got error: %v", err)
	}
	if !originalCalled {
		t.Errorf("Expected original transport to be called")
	}
}

func mustParseURL(raw string) *url.URL {
	u, err := url.Parse(raw)
	if err != nil {
		panic(err)
	}
	return u
}

func TestListResponseOutModels(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()
	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			return httpmock.NewStringResponse(200, `{"data":[],"done":true,"iterator":null,"prevIterator":null}`), nil
		},
	)
	res, err := svx.Application().List(ctx, nil)
	if err != nil {
		t.Error(err)
	}
	if res.Iterator != nil {
		t.Errorf("Expected res.Iterator to be nil")
	}

}

func TestStructEnumWithFields(t *testing.T) {
	expectedJson := `{"name":"Mendy","type":"cron","config":{"schedule":"0 0 0 * *","payload":"Hello from space"}}`
	sourceIn := models.IngestSourceIn{
		Name: "Mendy",
		Type: models.IngestSourceInTypeCron,
		Config: models.CronConfig{
			Payload:  "Hello from space",
			Schedule: "0 0 0 * *",
		},
	}
	sourceInJson, err := json.Marshal(sourceIn)
	if err != nil {
		t.Fatal(err)
	}
	if string(sourceInJson) != expectedJson {
		t.Errorf("Expected dumped json to match")
	}
}

func TestStructEnumWithNoFields(t *testing.T) {
	expectedJson := `{"name":"Mendy","uid":"very unique","type":"generic-webhook","config":{}}`
	uid := "very unique"
	sourceIn := models.IngestSourceIn{
		Name: "Mendy",
		Uid:  &uid,
		Type: models.IngestSourceInTypeGenericWebhook,
	}
	sourceInJson, err := json.Marshal(sourceIn)
	if err != nil {
		t.Fatal(err)
	}
	if string(sourceInJson) != expectedJson {
		t.Errorf("Expected dumped json to match")
	}
}

func TestStructEnumWithNoFieldsNilConfig(t *testing.T) {
	expectedJson := `{"name":"Mendy","uid":"very unique","type":"generic-webhook","config":{}}`
	uid := "very unique"
	sourceIn := models.IngestSourceIn{
		Name:   "Mendy",
		Uid:    &uid,
		Type:   models.IngestSourceInTypeGenericWebhook,
		Config: nil,
	}
	sourceInJson, err := json.Marshal(sourceIn)
	if err != nil {
		t.Fatal(err)
	}
	if string(sourceInJson) != expectedJson {
		t.Errorf("Expected dumped json to match")
	}
}

func TestReadStructEnumField(t *testing.T) {
	jsonSourceIn := `{"name":"Mendy","type":"cron","config":{"payload":"Hello from space","schedule":"0 0 0 * *"}}`
	var sourceIn models.IngestSourceIn
	err := json.Unmarshal([]byte(jsonSourceIn), &sourceIn)
	if err != nil {
		t.Fatal(err)
	}
	if sourceIn.Name != "Mendy" {
		t.Fatal("Unexpected Name")
	}
	if sourceIn.Type != models.IngestSourceInTypeCron {
		t.Fatal("Unexpected Type")
	}
	if sourceIn.Uid != nil {
		t.Fatal("Unexpected Uid")
	}
	if cronConfig, ok := sourceIn.Config.(models.CronConfig); ok {
		if cronConfig.Payload != "Hello from space" {
			t.Fatal("Unexpected payload")
		}
		if cronConfig.Schedule != "0 0 0 * *" {
			t.Fatal("Unexpected Schedule")
		}
	} else {
		t.Fatal("Unexpected type for Config")
	}

}

func TestUnknownKeysAreIgnored(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()
	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			return httpmock.NewStringResponse(200, `{"data":[],"done":true,"iterator":null,"prevIterator":null,"extra-key":"ignored"}`), nil
		},
	)
	_, err := svx.Application().List(ctx, nil)
	if err != nil {
		t.Error(err)
	}

}

func TestDatetimeInQueryParam(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	expectedTime := time.Date(2019, 8, 24, 14, 15, 22, 0, time.UTC)

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app/app1/attempt/endpoint/endp",
		func(r *http.Request) (*http.Response, error) {
			queryParams := r.URL.Query()
			beforeParam := queryParams.Get("before")
			if beforeParam != "2019-08-24T14:15:22Z" {
				t.Errorf("Expected before param to be '2019-08-24T14:15:22Z', got '%s'", beforeParam)
			}
			return httpmock.NewStringResponse(200, listAttemptOut), nil
		},
	)

	opts := svix.MessageAttemptListByEndpointOptions{
		Before: &expectedTime,
	}
	_, err := svx.MessageAttempt().ListByEndpoint(ctx, "app1", "endp", &opts)
	if err != nil {
		t.Error(err)
	}
}

func TestMsgInRaw(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("POST", "http://testapi.test/api/v1/app/app1/msg", func(r *http.Request) (*http.Response, error) {
		defer r.Body.Close()
		body, err := io.ReadAll(r.Body)
		if err != nil {
			t.Error(err)
		}
		bodyStr := string(body)
		expectedBody := `{"eventType":"ev-ty","payload":{},"transformationsParams":{"headers":{"content-type":"custom/non-standard"},"rawPayload":"raw payload"}}`
		if bodyStr != expectedBody {
			t.Errorf("Unexpected body %s", bodyStr)
		}
		return httpmock.NewStringResponse(200, MsgOut), nil

	})

	contentType := "custom/non-standard"
	_, err := svx.Message().Create(ctx, "app1", *svix.NewMessageInRaw("ev-ty", "raw payload", &contentType), nil)
	if err != nil {
		t.Error(err)
	}
}

func TestUserAgent(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app", func(r *http.Request) (*http.Response, error) {
		defer r.Body.Close()
		userAgent := r.Header.Get("User-Agent")

		rxp := regexp.MustCompile("^svix-libs/[0-9.]+(-[a-z]+.[0-9]+)?/go go/go[0-9.]+$")

		if !rxp.Match([]byte(userAgent)) {
			t.Errorf("Unexpected UA %s", userAgent)
		}
		return httpmock.NewStringResponse(200, "{\"data\": [], \"iterator\": \"app_3Ead4bUeXzV2bCjMcrHYjHHzf1w\", \"prevIterator\": \"-app_3Ead4bUeXzV2bCjMcrHYjHHzf1w\"}"), nil
	})
	_, err := svx.Application().List(ctx, nil)
	if err != nil {
		t.Error(err)
	}
}

func TestSetUserAgentSuffix(t *testing.T) {
	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app", func(r *http.Request) (*http.Response, error) {
		defer r.Body.Close()
		userAgent := r.Header.Get("User-Agent")

		rxp := regexp.MustCompile("^svix-libs/[0-9.]+(-[a-z]+.[0-9]+)?/go/foo go/go[0-9.]+$")

		if !rxp.Match([]byte(userAgent)) {
			t.Errorf("Unexpected UA %s", userAgent)
		}
		return httpmock.NewStringResponse(200, "{\"data\": [], \"iterator\": \"app_3Ead4bUeXzV2bCjMcrHYjHHzf1w\", \"prevIterator\": \"-app_3Ead4bUeXzV2bCjMcrHYjHHzf1w\"}"), nil
	})
	err := svx.SetUserAgentSuffix("foo")
	if err != nil {
		t.Error(err)
	}
	_, err = svx.Application().List(ctx, nil)
	if err != nil {
		t.Error(err)
	}
	err = svx.SetUserAgentSuffix("g\nr")
	if err == nil {
		t.Errorf("expected invalid characters to fail")
	}
	err = svx.SetUserAgentSuffix("very long stringaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
	if err == nil {
		t.Errorf("expected invalid characters to fail")
	}

}

func TestCmgWithContentDefault(t *testing.T) {
	var messageCreateNoContentOut = `{
		"channels": null,
		"deliverAt": null,
		"eventId": null,
		"eventType": "user.signup",
		"id": "msg_2srOrx2ZWZBpBUvZwXKQmoEYga2",
		"payload": { "m": "FILTERED" },
		"tags": null,
		"timestamp": "2026-06-08T09:25:17.864Z"}
	`

	ctx := context.Background()
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	appId := "app_1srOrx2ZWZBpBUvZwXKQmoEYga2"
	url := fmt.Sprintf("http://testapi.test/api/v1/app/%s/msg", appId)
	httpmock.RegisterResponder("POST", url, func(r *http.Request) (*http.Response, error) {
		defer r.Body.Close()
		withContent := r.URL.Query().Get("with_content")
		if withContent != "false" {
			t.Error("expected with_content=false")
		}
		return httpmock.NewStringResponse(202, messageCreateNoContentOut), nil
	})

	payload := map[string]any{
		"type":     "user.created",
		"email":    "test@example.com",
		"username": "test_user",
	}
	out, err := svx.Message().Create(
		ctx,
		appId,
		svix.MessageIn{
			EventType: "user.signup",
			Payload:   payload,
		},
		nil,
	)
	if err != nil {
		info := httpmock.GetCallCountInfo()
		t.Fatal(err, info)
	}

	expectedPayload := map[string]any{
		"m": "FILTERED",
	}
	if !reflect.DeepEqual(out.Payload, expectedPayload) {
		t.Error("Wrong output payload: ", out.Payload)
	}
}
