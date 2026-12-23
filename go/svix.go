// Package svix this file is @generated DO NOT EDIT
package svix

import (
	"fmt"
	"regexp"
	"runtime"

	"github.com/svix/svix-webhooks/v2/go/internal"
)

type Svix struct {
	// hidden field. allows me to override the user agent in `SvixHttpClient.DefaultHeaders["User-Agent"]`
	// to override the user agent use `SetUseragentSuffix`
	client *internal.SvixHttpClient
}

func New(token string, options *SvixOptions) (*Svix, error) {
	httpClient, err := options.makeHttpClient(token)
	if err != nil {
		return nil, err
	}

	svx := Svix{
		client: httpClient,
	}
	return &svx, nil
}

func (svix Svix) Application() Application {
	return newApplication(svix.client)
}

func (svix Svix) Authentication() Authentication {
	return newAuthentication(svix.client)
}

func (svix Svix) AutoconfigSubscription() AutoconfigSubscription {
	return newAutoconfigSubscription(svix.client)
}

func (svix Svix) BackgroundTask() BackgroundTask {
	return newBackgroundTask(svix.client)
}

func (svix Svix) Connector() Connector {
	return newConnector(svix.client)
}

func (svix Svix) Destination() Destination {
	return newDestination(svix.client)
}

func (svix Svix) Endpoint() Endpoint {
	return newEndpoint(svix.client)
}

func (svix Svix) Environment() Environment {
	return newEnvironment(svix.client)
}

func (svix Svix) EventType() EventType {
	return newEventType(svix.client)
}

func (svix Svix) Health() Health {
	return newHealth(svix.client)
}

func (svix Svix) Ingest() Ingest {
	return newIngest(svix.client)
}

func (svix Svix) Integration() Integration {
	return newIntegration(svix.client)
}

func (svix Svix) Management() Management {
	return newManagement(svix.client)
}

func (svix Svix) Message() Message {
	return newMessage(svix.client)
}

func (svix Svix) MessageAttempt() MessageAttempt {
	return newMessageAttempt(svix.client)
}

func (svix Svix) OperationalWebhook() OperationalWebhook {
	return newOperationalWebhook(svix.client)
}

func (svix Svix) Statistics() Statistics {
	return newStatistics(svix.client)
}

func (svix Svix) Streaming() Streaming {
	return newStreaming(svix.client)
}

// Add a custom suffix to the default user-agent
//
// The default user agent is `svix-libs/<version>/go go/<goversion>`.
// The suffix will be separated from the base svix-libs component of the user agent with a `/`
//
// The suffix must be less then 50 chars, And must match this regex `^[A-Za-z\d\.\-]+$`
//
// Deprecated: Please call the method with the same name instead of this free function.
func SetUserAgentSuffix(s *Svix, userAgentSuffix string) error {
	return s.SetUserAgentSuffix(userAgentSuffix)
}

// Add a custom suffix to the default user-agent
//
// The default user agent is `svix-libs/<version>/go go/<goversion>`.
// The suffix will be separated from the base svix-libs component of the user agent with a `/`
//
// The suffix must be less then 50 chars, And must match this regex `^[A-Za-z\d\.\-]+$`
func (s Svix) SetUserAgentSuffix(userAgentSuffix string) error {
	if len(userAgentSuffix) > 50 {
		return fmt.Errorf("user agent suffix must be less then 50 chars")
	}
	validateStr := regexp.MustCompile(`^[A-Za-z\d\.\-]+$`).MatchString
	if !validateStr(userAgentSuffix) {
		return fmt.Errorf("invalid user agent suffix")
	}

	s.client.DefaultHeaders["User-Agent"] = fmt.Sprintf("svix-libs/%s/go/%s go/%s", Version, userAgentSuffix, runtime.Version())
	return nil
}
