// Package svix this file is @generated DO NOT EDIT
package svix

import (
	"context"

	"github.com/svix/svix-webhooks/v2/go/internal"
	"github.com/svix/svix-webhooks/v2/go/models"
)

type ManagementAuthenticationApiKey struct {
	client *internal.SvixHttpClient
}

func newManagementAuthenticationApiKey(client *internal.SvixHttpClient) ManagementAuthenticationApiKey {
	return ManagementAuthenticationApiKey{client}
}

type ManagementAuthenticationApiKeyExpireOptions struct {
	IdempotencyKey *string
}

type ManagementAuthenticationApiKeyListOptions struct {
	// Limit the number of returned items
	Limit *uint64
	// The iterator returned from a prior invocation
	Iterator *string

	// The sorting order of the returned items
	Order *models.Ordering
}

type ManagementAuthenticationApiKeyCreateOptions struct {
	IdempotencyKey *string
}

// Expire the selected API key.
func (managementAuthenticationApiKey ManagementAuthenticationApiKey) Expire(
	ctx context.Context,
	envId string,
	keyId string,
	apiKeyExpireIn models.ApiKeyExpireIn,
	o *ManagementAuthenticationApiKeyExpireOptions,
) error {
	var err error
	pathMap := map[string]string{
		"env_id": envId,
		"key_id": keyId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := ManagementAuthenticationApiKeyExpireOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return err
	}
	_, err = internal.ExecuteRequest[models.ApiKeyExpireIn, any](
		ctx,
		managementAuthenticationApiKey.client,
		"POST",
		"/api/v1/management/authentication/{env_id}/api-key/{key_id}/expire",
		pathMap,
		nil,
		headerMap,
		&apiKeyExpireIn,
	)
	return err
}

// Get an API key.
func (managementAuthenticationApiKey ManagementAuthenticationApiKey) Get(
	ctx context.Context,
	envId string,
	keyId string,
) (*models.ApiKeyCensoredOut, error) {
	pathMap := map[string]string{
		"env_id": envId,
		"key_id": keyId,
	}
	return internal.ExecuteRequest[any, models.ApiKeyCensoredOut](
		ctx,
		managementAuthenticationApiKey.client,
		"GET",
		"/api/v1/management/authentication/{env_id}/api-key/{key_id}",
		pathMap,
		nil,
		nil,
		nil,
	)
}

// Update an API key.
func (managementAuthenticationApiKey ManagementAuthenticationApiKey) Update(
	ctx context.Context,
	envId string,
	keyId string,
	apiKeyUpdate models.ApiKeyUpdate,
) (*models.ApiKeyCensoredOut, error) {
	pathMap := map[string]string{
		"env_id": envId,
		"key_id": keyId,
	}
	return internal.ExecuteRequest[models.ApiKeyUpdate, models.ApiKeyCensoredOut](
		ctx,
		managementAuthenticationApiKey.client,
		"PUT",
		"/api/v1/management/authentication/{env_id}/api-key/{key_id}",
		pathMap,
		nil,
		nil,
		&apiKeyUpdate,
	)
}

// Patch an API key.
func (managementAuthenticationApiKey ManagementAuthenticationApiKey) Patch(
	ctx context.Context,
	envId string,
	keyId string,
	apiKeyPatch models.ApiKeyPatch,
) (*models.ApiKeyCensoredOut, error) {
	pathMap := map[string]string{
		"env_id": envId,
		"key_id": keyId,
	}
	return internal.ExecuteRequest[models.ApiKeyPatch, models.ApiKeyCensoredOut](
		ctx,
		managementAuthenticationApiKey.client,
		"PATCH",
		"/api/v1/management/authentication/{env_id}/api-key/{key_id}",
		pathMap,
		nil,
		nil,
		&apiKeyPatch,
	)
}

// List all API keys.
func (managementAuthenticationApiKey ManagementAuthenticationApiKey) List(
	ctx context.Context,
	envId string,
	o *ManagementAuthenticationApiKeyListOptions,
) (*models.ListResponseApiKeyCensoredOut, error) {
	var err error
	pathMap := map[string]string{
		"env_id": envId,
	}
	queryMap := map[string]string{}
	if o == nil {
		opts := ManagementAuthenticationApiKeyListOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("limit", o.Limit, queryMap, &err)
	internal.SerializeParamToMap("iterator", o.Iterator, queryMap, &err)
	internal.SerializeParamToMap("order", o.Order, queryMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[any, models.ListResponseApiKeyCensoredOut](
		ctx,
		managementAuthenticationApiKey.client,
		"GET",
		"/api/v1/management/authentication/{env_id}/api-key",
		pathMap,
		queryMap,
		nil,
		nil,
	)
}

// Create a new API key.
func (managementAuthenticationApiKey ManagementAuthenticationApiKey) Create(
	ctx context.Context,
	envId string,
	apiKeyIn models.ApiKeyIn,
	o *ManagementAuthenticationApiKeyCreateOptions,
) (*models.ApiKeyOut, error) {
	var err error
	pathMap := map[string]string{
		"env_id": envId,
	}
	headerMap := map[string]string{}
	if o == nil {
		opts := ManagementAuthenticationApiKeyCreateOptions{}
		o = &opts
	}
	internal.SerializeParamToMap("idempotency-key", o.IdempotencyKey, headerMap, &err)
	if err != nil {
		return nil, err
	}
	return internal.ExecuteRequest[models.ApiKeyIn, models.ApiKeyOut](
		ctx,
		managementAuthenticationApiKey.client,
		"POST",
		"/api/v1/management/authentication/{env_id}/api-key",
		pathMap,
		nil,
		headerMap,
		&apiKeyIn,
	)
}
