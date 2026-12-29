// Package svix this file is @generated DO NOT EDIT
package internalapi

import (
	"github.com/svix/svix-webhooks/v2/go/internal"
)

type ManagementAuthentication struct {
	client *internal.SvixHttpClient
}

func newManagementAuthentication(client *internal.SvixHttpClient) ManagementAuthentication {
	return ManagementAuthentication{client}
}

func (managementAuthentication ManagementAuthentication) ApiKey() ManagementAuthenticationApiKey {
	return newManagementAuthenticationApiKey(managementAuthentication.client)
}
