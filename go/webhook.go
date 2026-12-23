package svix

import (
	"net/http"
	"time"

	standardwebhooks "github.com/standard-webhooks/standard-webhooks/libraries/go"
)

// Webhook verifies and signs webhooks using the Standard Webhooks library,
// accepting both the `svix-*` and the unbranded `webhook-*` headers.
type Webhook struct {
	inner *standardwebhooks.Webhook
}

func NewWebhook(secret string) (*Webhook, error) {
	inner, err := standardwebhooks.NewWebhook(secret)
	if err != nil {
		return nil, err
	}
	return &Webhook{inner: inner}, nil
}

func NewWebhookRaw(secret []byte) (*Webhook, error) {
	inner, err := standardwebhooks.NewWebhookRaw(secret)
	if err != nil {
		return nil, err
	}
	return &Webhook{inner: inner}, nil
}

// Verify validates the payload against the svix signature headers
// using the webhooks signing secret.
//
// Returns an error if the body or headers are missing/unreadable
// or if the signature doesn't match.
func (wh *Webhook) Verify(payload []byte, headers http.Header) error {
	return wh.inner.Verify(payload, toStandardHeaders(headers))
}

// VerifyIgnoringTimestamp validates the payload against the svix signature headers
// using the webhooks signing secret.
//
// Returns an error if the body or headers are missing/unreadable
// or if the signature doesn't match.
//
// WARNING: This function does not check the signature's timestamp.
// We recommend using the `Verify` function instead.
func (wh *Webhook) VerifyIgnoringTimestamp(payload []byte, headers http.Header) error {
	return wh.inner.VerifyIgnoringTimestamp(payload, toStandardHeaders(headers))
}

func (wh *Webhook) Sign(msgId string, timestamp time.Time, payload []byte) (string, error) {
	return wh.inner.Sign(msgId, timestamp, payload)
}

// toStandardHeaders returns the signature headers under their unbranded
// `webhook-*` names, preferring the `svix-*` set when it is complete.
func toStandardHeaders(headers http.Header) http.Header {
	msgId := headers.Get("svix-id")
	msgSignature := headers.Get("svix-signature")
	msgTimestamp := headers.Get("svix-timestamp")

	if msgId == "" || msgSignature == "" || msgTimestamp == "" {
		msgId = headers.Get(standardwebhooks.HeaderWebhookID)
		msgSignature = headers.Get(standardwebhooks.HeaderWebhookSignature)
		msgTimestamp = headers.Get(standardwebhooks.HeaderWebhookTimestamp)
	}

	h := http.Header{}
	h.Set(standardwebhooks.HeaderWebhookID, msgId)
	h.Set(standardwebhooks.HeaderWebhookSignature, msgSignature)
	h.Set(standardwebhooks.HeaderWebhookTimestamp, msgTimestamp)
	return h
}
