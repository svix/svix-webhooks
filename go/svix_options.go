package svix

import (
	"fmt"
	"net/http"
	"net/url"
	"runtime"
	"strings"
	"time"

	"github.com/svix/svix-webhooks/v2/go/internal"
)

type SvixOptions struct {
	ServerUrl        *url.URL
	HTTPClient       *http.Client
	TransportWrapper func(http.RoundTripper) http.RoundTripper
	RetrySchedule    *[]time.Duration
	Debug            bool
}

func (options *SvixOptions) makeHttpClient(token string) (internal.SvixHttpClient, error) {
	svixHttpClient := internal.DefaultSvixHttpClient(getDefaultBaseUrl(token))

	if options != nil {
		if options.ServerUrl != nil {
			svixHttpClient.BaseURL = options.ServerUrl.String()
		}
		if options.RetrySchedule != nil {
			if len(*options.RetrySchedule) > 5 {
				return internal.SvixHttpClient{}, fmt.Errorf("number of retries must not exceed 5")
			}
			svixHttpClient.RetrySchedule = *options.RetrySchedule
		}
		if options.HTTPClient != nil {
			// Copy the caller-provided client so neither TransportWrapper nor later
			// mutations to the caller's instance affect the other.
			httpClient := *options.HTTPClient
			svixHttpClient.HTTPClient = &httpClient
		}
		if options.TransportWrapper != nil {
			svixHttpClient.HTTPClient.Transport = options.TransportWrapper(svixHttpClient.HTTPClient.Transport)
		}
		svixHttpClient.Debug = options.Debug
	}

	svixHttpClient.DefaultHeaders["Authorization"] = fmt.Sprintf("Bearer %s", token)
	svixHttpClient.DefaultHeaders["User-Agent"] = fmt.Sprintf("svix-libs/%s/go go/%s", Version, runtime.Version())

	return svixHttpClient, nil
}

func getDefaultBaseUrl(token string) string {
	var tokenParts = strings.Split(token, ".")
	var region = tokenParts[len(tokenParts)-1]
	switch region {
	case "us":
		return "https://api.us.svix.com"
	case "eu":
		return "https://api.eu.svix.com"
	case "in":
		return "https://api.in.svix.com"
	case "ca":
		return "https://api.ca.svix.com"
	case "au":
		return "https://api.au.svix.com"
	default:
		return "https://api.svix.com"
	}
}
