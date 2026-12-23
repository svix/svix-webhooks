<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Api;

use Svix\Exception\ApiException;
use Svix\Models\ApiKeyCensoredOut;
use Svix\Models\ApiKeyExpireIn;
use Svix\Models\ApiKeyIn;
use Svix\Models\ApiKeyOut;
use Svix\Models\ApiKeyPatch;
use Svix\Models\ApiKeyUpdate;
use Svix\Models\ListResponseApiKeyCensoredOut;
use Svix\Request\SvixHttpClient;

class ManagementAuthenticationApiKey
{
    public function __construct(
        private readonly SvixHttpClient $client,
    ) {
    }

    /**
     * Expire the selected API key.
     *
     * @throws ApiException
     */
    public function expire(
        string $envId,
        string $keyId,
        ApiKeyExpireIn $apiKeyExpireIn,
        ManagementAuthenticationApiKeyExpireOptions $options = new ManagementAuthenticationApiKeyExpireOptions(),
    ): void {
        $request = $this->client->newReq('POST', "/api/v1/management/authentication/{$envId}/api-key/{$keyId}/expire");
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($apiKeyExpireIn));
        $res = $this->client->sendNoResponseBody($request);
    }

    /**
     * Get an API key.
     *
     * @throws ApiException
     */
    public function get(
        string $envId,
        string $keyId,
    ): ApiKeyCensoredOut {
        $request = $this->client->newReq('GET', "/api/v1/management/authentication/{$envId}/api-key/{$keyId}");
        $res = $this->client->send($request);

        return ApiKeyCensoredOut::fromJson($res);
    }

    /**
     * Update an API key.
     *
     * @throws ApiException
     */
    public function update(
        string $envId,
        string $keyId,
        ApiKeyUpdate $apiKeyUpdate,
    ): ApiKeyCensoredOut {
        $request = $this->client->newReq('PUT', "/api/v1/management/authentication/{$envId}/api-key/{$keyId}");
        $request->setBody(json_encode($apiKeyUpdate));
        $res = $this->client->send($request);

        return ApiKeyCensoredOut::fromJson($res);
    }

    /**
     * Patch an API key.
     *
     * @throws ApiException
     */
    public function patch(
        string $envId,
        string $keyId,
        ApiKeyPatch $apiKeyPatch,
    ): ApiKeyCensoredOut {
        $request = $this->client->newReq('PATCH', "/api/v1/management/authentication/{$envId}/api-key/{$keyId}");
        $request->setBody(json_encode($apiKeyPatch));
        $res = $this->client->send($request);

        return ApiKeyCensoredOut::fromJson($res);
    }

    /**
     * List all API keys.
     *
     * @throws ApiException
     */
    public function list(
        string $envId,
        ManagementAuthenticationApiKeyListOptions $options = new ManagementAuthenticationApiKeyListOptions(),
    ): ListResponseApiKeyCensoredOut {
        $request = $this->client->newReq('GET', "/api/v1/management/authentication/{$envId}/api-key");
        $request->setQueryParam('limit', $options->limit);
        $request->setQueryParam('iterator', $options->iterator);
        $request->setQueryParam('order', $options->order);
        $res = $this->client->send($request);

        return ListResponseApiKeyCensoredOut::fromJson($res);
    }

    /**
     * Create a new API key.
     *
     * @throws ApiException
     */
    public function create(
        string $envId,
        ApiKeyIn $apiKeyIn,
        ManagementAuthenticationApiKeyCreateOptions $options = new ManagementAuthenticationApiKeyCreateOptions(),
    ): ApiKeyOut {
        $request = $this->client->newReq('POST', "/api/v1/management/authentication/{$envId}/api-key");
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($apiKeyIn));
        $res = $this->client->send($request);

        return ApiKeyOut::fromJson($res);
    }
}
