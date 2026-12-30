// Package svix this file is @generated DO NOT EDIT
package internalapi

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
