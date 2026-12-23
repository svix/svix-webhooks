// Package svix this file is @generated DO NOT EDIT
package svix

import (
	"github.com/svix/svix-webhooks/v2/go/internal"
)

type Management struct {
	client *internal.SvixHttpClient
}

func newManagement(client *internal.SvixHttpClient) Management {
	return Management{client}
}

func (management Management) Authentication() ManagementAuthentication {
	return newManagementAuthentication(management.client)
}
