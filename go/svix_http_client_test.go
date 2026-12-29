package svix_test

import (
	"context"
	"net/http"
	"net/url"
	"reflect"
	"sort"
	"strings"
	"testing"
	"time"

	"github.com/jarcoal/httpmock"
	svix "github.com/svix/svix-webhooks/v2/go"
	"github.com/svix/svix-webhooks/v2/go/models"
)

var msgListOut = `{
  "data": [
    {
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
  ],
  "iterator": "iterator",
  "prevIterator": "-iterator",
  "done": true
}`

var appListOut = `{
  "data": [
    {
      "uid": "unique-identifier",
      "name": "My first application",
      "throttleRate": 0,
      "id": "app_1srOrx2ZWZBpBUvZwXKQmoEYga2",
      "createdAt": "2019-08-24T14:15:22Z",
      "updatedAt": "2019-08-24T14:15:22Z",
      "metadata": {
        "property1": "string",
        "property2": "string"
      }
    }
  ],
  "iterator": "iterator",
  "prevIterator": "-iterator",
  "done": true
}`

var appCreateOut = `{
	"uid": "unique-identifier",
	"name": "My first application",
	"throttleRate": 0,
	"id": "app_1srOrx2ZWZBpBUvZwXKQmoEYga2",
	"createdAt": "2019-08-24T14:15:22Z",
	"updatedAt": "2019-08-24T14:15:22Z",
	"metadata": {
		"property1": "string",
		"property2": "string"
	}
}`

func newMockClient() svix.Svix {
	url, err := url.Parse("http://testapi.test")
	if err != nil {
		panic(err)
	}
	svx, err := svix.New("randomToken", &svix.SvixOptions{
		ServerUrl: url,
		// need to explicitly use the default, which httpmock.Activate() modifies
		HTTPClient: http.DefaultClient,
	})
	if err != nil {
		panic(err)
	}
	return *svx

}
func assertExpectedError(t *testing.T, err error, expected string) {
	if err == nil {
		t.Error("Expected to get error")
	}
	if err.Error() != expected {
		t.Errorf("Unexpected error, expected: `%s` got `%s`", expected, err.Error())
	}
}

func TestReqIdHeaderIsSetCorrectly(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()
	var req_id string

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			if r.Header.Get("svix-req-id") == "" {
				t.Errorf("Requests must send a `svix-req-id` header")
			}
			if req_id == "" {
				req_id = r.Header.Get("svix-req-id")
			} else {
				if req_id != r.Header.Get("svix-req-id") {
					t.Errorf("Requests in the retry loop must have the same svix-req-id, expected: `%s` got: `%s`", req_id, r.Header.Get("svix-req-id"))
				}
			}
			return httpmock.NewStringResponse(500, ""), nil
		},
	)

	_, err := svx.Application().List(context.Background(), nil)
	assertExpectedError(t, err, "status code 500")

	if httpmock.GetTotalCallCount() != 4 {
		t.Errorf("Expected client to send 4 requests (1 original and 3 retries) got %v", httpmock.GetTotalCallCount())
	}

}

func TestRetryCountHeadersIsSetCorrectly(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	retryCounts := []string{}

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			if r.Header.Get("svix-retry-count") != "" {
				retryCounts = append(retryCounts, r.Header.Get("svix-retry-count"))
			}
			return httpmock.NewStringResponse(500, ""), nil
		},
	)

	_, err := svx.Application().List(context.Background(), nil)
	assertExpectedError(t, err, "status code 500")

	if httpmock.GetTotalCallCount() != 4 {
		t.Errorf("Expected client to send 4 requests (1 original and 3 retries) got %v", httpmock.GetTotalCallCount())
	}
	if len(retryCounts) != 3 {
		t.Errorf("Expected client to send 3 requests with svix-retry-count header, got: %v", len(retryCounts))
	}

	sort.Slice(retryCounts, func(i, j int) bool { return strings.ToLower(retryCounts[i]) < strings.ToLower(retryCounts[j]) })
	if !reflect.DeepEqual(retryCounts, []string{"1", "2", "3"}) {
		t.Errorf("Expected client to incorrect the svix-retry-count header by one each request, got: %v", retryCounts)

	}
}

func TestRetriesHttp408ThenSucceeds(t *testing.T) {
	serverURL, err := url.Parse("http://testapi.test")
	if err != nil {
		t.Fatal(err)
	}
	schedule := []time.Duration{time.Millisecond}
	svx, err := svix.New("randomToken", &svix.SvixOptions{
		ServerUrl:     serverURL,
		HTTPClient:    http.DefaultClient,
		RetrySchedule: &schedule,
	})
	if err != nil {
		t.Fatal(err)
	}

	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	calls := 0
	retryCounts := []string{}
	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			calls++
			retryCounts = append(retryCounts, r.Header.Get("svix-retry-count"))
			if calls == 1 {
				return httpmock.NewStringResponse(http.StatusRequestTimeout, `{"code":"REQUEST_TIMEOUT","detail":"Timed out reading request body after 9.2s"}`), nil
			}
			return httpmock.NewStringResponse(http.StatusOK, appListOut), nil
		},
	)

	res, err := svx.Application().List(context.Background(), nil)
	if err != nil {
		t.Fatalf("expected success after HTTP 408, got %v", err)
	}
	if res.Iterator == nil || *res.Iterator != "iterator" {
		t.Fatalf("unexpected list iterator: %v", res.Iterator)
	}
	if calls != 2 {
		t.Fatalf("expected 2 requests, got %d", calls)
	}
	if !reflect.DeepEqual(retryCounts, []string{"", "1"}) {
		t.Fatalf("svix-retry-count headers: got %v", retryCounts)
	}
}

func TestRetriesHttp423ThenSucceeds(t *testing.T) {
	serverURL, err := url.Parse("http://testapi.test")
	if err != nil {
		t.Fatal(err)
	}
	schedule := []time.Duration{time.Millisecond}
	svx, err := svix.New("randomToken", &svix.SvixOptions{
		ServerUrl:     serverURL,
		HTTPClient:    http.DefaultClient,
		RetrySchedule: &schedule,
	})
	if err != nil {
		t.Fatal(err)
	}

	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	calls := 0
	retryCounts := []string{}
	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			calls++
			retryCounts = append(retryCounts, r.Header.Get("svix-retry-count"))
			if calls == 1 {
				return httpmock.NewStringResponse(http.StatusLocked, `{"code":"LOCKED","detail":"locked"}`), nil
			}
			return httpmock.NewStringResponse(http.StatusOK, appListOut), nil
		},
	)

	res, err := svx.Application().List(context.Background(), nil)
	if err != nil {
		t.Fatalf("expected success after HTTP 423, got %v", err)
	}
	if res.Iterator == nil || *res.Iterator != "iterator" {
		t.Fatalf("unexpected list iterator: %v", res.Iterator)
	}
	if calls != 2 {
		t.Fatalf("expected 2 requests, got %d", calls)
	}
	if !reflect.DeepEqual(retryCounts, []string{"", "1"}) {
		t.Fatalf("svix-retry-count headers: got %v", retryCounts)
	}
}

func TestDoesNotRetryHttp409(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			return httpmock.NewStringResponse(http.StatusConflict, `{"code":"CONFLICT"}`), nil
		},
	)

	_, err := svx.Application().List(context.Background(), nil)
	assertExpectedError(t, err, "status code 409")
	if httpmock.GetTotalCallCount() != 1 {
		t.Errorf("expected a single request for HTTP 409, got %v", httpmock.GetTotalCallCount())
	}
}

func TestOptionsSerialization(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			if !reflect.DeepEqual(r.URL.RawQuery, "iterator=asd%5E%26%2A1223&limit=12&order=ascending") {
				t.Errorf("Unexpected ApplicationListOptions serialization, got: %v", r.URL.RawQuery)
			}

			return httpmock.NewStringResponse(200, appListOut), nil
		},
	)
	limit := uint64(12)
	order := models.ORDERING_ASCENDING
	iter := "asd^&*1223"
	listOpts := svix.ApplicationListOptions{
		Limit:    &limit,
		Order:    &order,
		Iterator: &iter,
	}
	_, err := svx.Application().List(context.Background(), &listOpts)
	if err != nil {
		t.Error(err)
	}
}

func TestQueryParamListSerialization(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app/random_app_id/msg",
		func(r *http.Request) (*http.Response, error) {
			if !reflect.DeepEqual(r.URL.RawQuery, "event_types=asd13%2C123asd&with_content=false") {
				t.Errorf("Unexpected MessageListOptions serialization, got: %v", r.URL.RawQuery)
			}

			return httpmock.NewStringResponse(200, msgListOut), nil
		},
	)
	listOpts := svix.MessageListOptions{
		EventTypes: &[]string{"asd13", "123asd"},
	}
	_, err := svx.Message().List(context.Background(), "random_app_id", &listOpts)
	if err != nil {
		t.Error(err)
	}
}

func TestOctothorpeUrlParam(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("GET", "http://testapi.test/api/v1/app/random_app_id/msg",
		func(r *http.Request) (*http.Response, error) {
			if !reflect.DeepEqual(r.URL.RawQuery, "tag=test%23test&with_content=false") {
				t.Errorf("Unexpected MessageListOptions serialization, got: %v", r.URL.RawQuery)
			}

			return httpmock.NewStringResponse(200, msgListOut), nil
		},
	)
	tag := "test#test"
	listOpts := svix.MessageListOptions{
		Tag: &tag,
	}
	_, err := svx.Message().List(context.Background(), "random_app_id", &listOpts)
	if err != nil {
		t.Error(err)
	}
}

func TestIdempotencyKeyIsSentForCreateRequest(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	httpmock.RegisterResponder("POST", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			idempotencyKey := r.Header.Get("idempotency-key")
			if idempotencyKey == "" {
				t.Errorf("Expected idempotency-key header to be set")
			}
			if !strings.HasPrefix(idempotencyKey, "auto_") {
				t.Errorf("Expected idempotency-key to start with 'auto_', got: %s", idempotencyKey)
			}
			return httpmock.NewStringResponse(200, appCreateOut), nil
		},
	)

	appIn := models.ApplicationIn{
		Name: "test app",
	}
	_, err := svx.Application().Create(context.Background(), appIn, nil)
	if err != nil {
		t.Error(err)
	}

	if httpmock.GetTotalCallCount() != 1 {
		t.Errorf("Expected 1 request, got %v", httpmock.GetTotalCallCount())
	}
}

func TestClientProvidedIdempotencyKeyIsNotOverridden(t *testing.T) {
	svx := newMockClient()
	httpmock.Activate()
	defer httpmock.DeactivateAndReset()

	clientProvidedKey := "test-key-123"

	httpmock.RegisterResponder("POST", "http://testapi.test/api/v1/app",
		func(r *http.Request) (*http.Response, error) {
			idempotencyKey := r.Header.Get("idempotency-key")
			if idempotencyKey == "" {
				t.Errorf("Expected idempotency-key header to be set")
			}
			if idempotencyKey != clientProvidedKey {
				t.Errorf("Expected idempotency-key to be %s, got: %s", clientProvidedKey, idempotencyKey)
			}
			return httpmock.NewStringResponse(200, appCreateOut), nil
		},
	)

	appIn := models.ApplicationIn{
		Name: "test app",
	}
	createOpts := svix.ApplicationCreateOptions{
		IdempotencyKey: &clientProvidedKey,
	}
	_, err := svx.Application().Create(context.Background(), appIn, &createOpts)
	if err != nil {
		t.Error(err)
	}

	if httpmock.GetTotalCallCount() != 1 {
		t.Errorf("Expected 1 request, got %v", httpmock.GetTotalCallCount())
	}
}

func TestServerUrlTrailingSlashIsStripped(t *testing.T) {
	serverUrl, err := url.Parse("http://testapi.test/")
	if err != nil {
		t.Fatalf("failed to parse url: %v", err)
	}
	svx, err := svix.New("randomToken", &svix.SvixOptions{
		ServerUrl:  serverUrl,
		HTTPClient: http.DefaultClient,
	})
	if err != nil {
		t.Fatalf("failed to construct client: %v", err)
	}

	httpmock.Activate()
	defer httpmock.DeactivateAndReset()
	var requestedPath string

	// Matches both the correct path and the double-slash one, so a regression
	// fails on the assertion below rather than on a missing responder.
	httpmock.RegisterResponder("GET", `=~^http://testapi\.test/+api/v1/app$`,
		func(r *http.Request) (*http.Response, error) {
			requestedPath = r.URL.Path
			return httpmock.NewStringResponse(200, appListOut), nil
		},
	)

	_, err = svx.Application().List(context.Background(), nil)
	if err != nil {
		t.Fatalf("request failed: %v", err)
	}

	if requestedPath != "/api/v1/app" {
		t.Errorf("Expected path `/api/v1/app` got `%s`", requestedPath)
	}
}

func TestDefaultAndRegionalServerUrlsAreUsedAsIs(t *testing.T) {
	tests := []struct {
		name     string
		token    string
		expected string
	}{
		{name: "default", token: "randomToken", expected: "https://api.svix.com/api/v1/app"},
		{name: "regional", token: "testsk.eu", expected: "https://api.eu.svix.com/api/v1/app"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			svx, err := svix.New(tt.token, &svix.SvixOptions{HTTPClient: http.DefaultClient})
			if err != nil {
				t.Fatalf("failed to construct client: %v", err)
			}

			httpmock.Activate()
			defer httpmock.DeactivateAndReset()

			var requestedURL string
			httpmock.RegisterNoResponder(func(r *http.Request) (*http.Response, error) {
				requestedURL = r.URL.String()
				return httpmock.NewStringResponse(200, appListOut), nil
			})

			if _, err := svx.Application().List(context.Background(), nil); err != nil {
				t.Fatalf("request failed: %v", err)
			}
			if requestedURL != tt.expected {
				t.Errorf("Expected %q got %q", tt.expected, requestedURL)
			}
		})
	}
}

func TestPathParamsAreEscaped(t *testing.T) {
	t.Run("application get escapes reserved characters", func(t *testing.T) {
		tests := []struct {
			id              string
			wantEscapedPath string
		}{
			{id: "org/team", wantEscapedPath: "/api/v1/app/org%2Fteam"},
			{id: "../other", wantEscapedPath: "/api/v1/app/..%2Fother"},
			{id: "app?admin=1", wantEscapedPath: "/api/v1/app/app%3Fadmin=1"},
			{id: "app#frag", wantEscapedPath: "/api/v1/app/app%23frag"},
			{id: "100%", wantEscapedPath: "/api/v1/app/100%25"},
			{id: "my app", wantEscapedPath: "/api/v1/app/my%20app"},
		}

		for _, tt := range tests {
			t.Run(tt.id, func(t *testing.T) {
				svx := newMockClient()
				httpmock.Activate()
				defer httpmock.DeactivateAndReset()

				var gotPath string
				var gotRawQuery string
				httpmock.RegisterNoResponder(func(r *http.Request) (*http.Response, error) {
					gotPath = r.URL.EscapedPath()
					gotRawQuery = r.URL.RawQuery
					return httpmock.NewStringResponse(200, appCreateOut), nil
				})

				if _, err := svx.Application().Get(context.Background(), tt.id); err != nil {
					t.Fatalf("Application.Get(%q) failed: %v", tt.id, err)
				}
				if gotPath != tt.wantEscapedPath {
					t.Errorf("EscapedPath() = %q, want %q", gotPath, tt.wantEscapedPath)
				}
				if gotRawQuery != "" {
					t.Errorf("RawQuery = %q, want empty", gotRawQuery)
				}
			})
		}
	})

	t.Run("endpoint get does not expand placeholder text from earlier params", func(t *testing.T) {
		svx := newMockClient()
		httpmock.Activate()
		defer httpmock.DeactivateAndReset()

		var gotPath string
		httpmock.RegisterNoResponder(func(r *http.Request) (*http.Response, error) {
			gotPath = r.URL.EscapedPath()
			return httpmock.NewStringResponse(200, `{"id":"ep_1","url":"https://example.com","version":1,"disabled":false,"createdAt":"2019-08-24T14:15:22Z","updatedAt":"2019-08-24T14:15:22Z"}`), nil
		})

		if _, err := svx.Endpoint().Get(context.Background(), "{endpoint_id}", "ep_1"); err != nil {
			t.Fatalf("Endpoint.Get failed: %v", err)
		}
		want := "/api/v1/app/%7Bendpoint_id%7D/endpoint/ep_1"
		if gotPath != want {
			t.Errorf("EscapedPath() = %q, want %q", gotPath, want)
		}
	})
}
