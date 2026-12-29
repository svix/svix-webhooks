// this file is @generated
#nullable enable
using Microsoft.Extensions.Logging;
using Svix.Models;

namespace Svix
{
    public class ManagementAuthenticationApiKeyExpireOptions : SvixOptionsBase
    {
        public string? IdempotencyKey { get; set; }

        public new Dictionary<string, string> HeaderParams()
        {
            return SerializeParams(
                new Dictionary<string, object?> { { "idempotency-key", IdempotencyKey } }
            );
        }
    }

    public class ManagementAuthenticationApiKeyListOptions : SvixOptionsBase
    {
        public ulong? Limit { get; set; }
        public string? Iterator { get; set; }
        public Ordering? Order { get; set; }

        public new Dictionary<string, string> QueryParams()
        {
            return SerializeParams(
                new Dictionary<string, object?>
                {
                    { "limit", Limit },
                    { "iterator", Iterator },
                    { "order", Order },
                }
            );
        }
    }

    public class ManagementAuthenticationApiKeyCreateOptions : SvixOptionsBase
    {
        public string? IdempotencyKey { get; set; }

        public new Dictionary<string, string> HeaderParams()
        {
            return SerializeParams(
                new Dictionary<string, object?> { { "idempotency-key", IdempotencyKey } }
            );
        }
    }

    public class ManagementAuthenticationApiKey(SvixClient client)
    {
        readonly SvixClient _client = client;

        /// <summary>
        /// Expire the selected API key.
        /// </summary>
        public async Task<bool> ExpireAsync(
            string envId,
            string keyId,
            ApiKeyExpireIn apiKeyExpireIn,
            ManagementAuthenticationApiKeyExpireOptions? options = null,
            CancellationToken cancellationToken = default
        )
        {
            if (options == null)
            {
                options = new ManagementAuthenticationApiKeyExpireOptions();
            }
            apiKeyExpireIn =
                apiKeyExpireIn ?? throw new ArgumentNullException(nameof(apiKeyExpireIn));
            try
            {
                var response = await _client.SvixHttpClient.SendRequestAsync<bool>(
                    method: HttpMethod.Post,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}/expire",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    },
                    queryParams: options.QueryParams(),
                    headerParams: options.HeaderParams(),
                    content: apiKeyExpireIn,
                    cancellationToken: cancellationToken
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(ExpireAsync)} failed");

                throw;
            }
        }

        /// <summary>
        /// Expire the selected API key.
        /// </summary>
        public bool Expire(
            string envId,
            string keyId,
            ApiKeyExpireIn apiKeyExpireIn,
            ManagementAuthenticationApiKeyExpireOptions? options = null
        )
        {
            if (options == null)
            {
                options = new ManagementAuthenticationApiKeyExpireOptions();
            }
            apiKeyExpireIn =
                apiKeyExpireIn ?? throw new ArgumentNullException(nameof(apiKeyExpireIn));
            try
            {
                var response = _client.SvixHttpClient.SendRequest<bool>(
                    method: HttpMethod.Post,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}/expire",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    },
                    queryParams: options.QueryParams(),
                    headerParams: options.HeaderParams(),
                    content: apiKeyExpireIn
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(Expire)} failed");

                throw;
            }
        }

        /// <summary>
        /// Get an API key.
        /// </summary>
        public async Task<ApiKeyCensoredOut> GetAsync(
            string envId,
            string keyId,
            CancellationToken cancellationToken = default
        )
        {
            try
            {
                var response = await _client.SvixHttpClient.SendRequestAsync<ApiKeyCensoredOut>(
                    method: HttpMethod.Get,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    },
                    cancellationToken: cancellationToken
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(GetAsync)} failed");

                throw;
            }
        }

        /// <summary>
        /// Get an API key.
        /// </summary>
        public ApiKeyCensoredOut Get(string envId, string keyId)
        {
            try
            {
                var response = _client.SvixHttpClient.SendRequest<ApiKeyCensoredOut>(
                    method: HttpMethod.Get,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    }
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(Get)} failed");

                throw;
            }
        }

        /// <summary>
        /// Update an API key.
        /// </summary>
        public async Task<ApiKeyCensoredOut> UpdateAsync(
            string envId,
            string keyId,
            ApiKeyUpdate apiKeyUpdate,
            CancellationToken cancellationToken = default
        )
        {
            apiKeyUpdate = apiKeyUpdate ?? throw new ArgumentNullException(nameof(apiKeyUpdate));
            try
            {
                var response = await _client.SvixHttpClient.SendRequestAsync<ApiKeyCensoredOut>(
                    method: HttpMethod.Put,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    },
                    content: apiKeyUpdate,
                    cancellationToken: cancellationToken
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(UpdateAsync)} failed");

                throw;
            }
        }

        /// <summary>
        /// Update an API key.
        /// </summary>
        public ApiKeyCensoredOut Update(string envId, string keyId, ApiKeyUpdate apiKeyUpdate)
        {
            apiKeyUpdate = apiKeyUpdate ?? throw new ArgumentNullException(nameof(apiKeyUpdate));
            try
            {
                var response = _client.SvixHttpClient.SendRequest<ApiKeyCensoredOut>(
                    method: HttpMethod.Put,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    },
                    content: apiKeyUpdate
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(Update)} failed");

                throw;
            }
        }

        /// <summary>
        /// Patch an API key.
        /// </summary>
        public async Task<ApiKeyCensoredOut> PatchAsync(
            string envId,
            string keyId,
            ApiKeyPatch apiKeyPatch,
            CancellationToken cancellationToken = default
        )
        {
            apiKeyPatch = apiKeyPatch ?? throw new ArgumentNullException(nameof(apiKeyPatch));
            try
            {
                var response = await _client.SvixHttpClient.SendRequestAsync<ApiKeyCensoredOut>(
                    method: HttpMethod.Patch,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    },
                    content: apiKeyPatch,
                    cancellationToken: cancellationToken
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(PatchAsync)} failed");

                throw;
            }
        }

        /// <summary>
        /// Patch an API key.
        /// </summary>
        public ApiKeyCensoredOut Patch(string envId, string keyId, ApiKeyPatch apiKeyPatch)
        {
            apiKeyPatch = apiKeyPatch ?? throw new ArgumentNullException(nameof(apiKeyPatch));
            try
            {
                var response = _client.SvixHttpClient.SendRequest<ApiKeyCensoredOut>(
                    method: HttpMethod.Patch,
                    path: "/api/v1/management/authentication/{env_id}/api-key/{key_id}",
                    pathParams: new Dictionary<string, string>
                    {
                        { "env_id", envId },
                        { "key_id", keyId },
                    },
                    content: apiKeyPatch
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(Patch)} failed");

                throw;
            }
        }

        /// <summary>
        /// List all API keys.
        /// </summary>
        public async Task<ListResponseApiKeyCensoredOut> ListAsync(
            string envId,
            ManagementAuthenticationApiKeyListOptions? options = null,
            CancellationToken cancellationToken = default
        )
        {
            if (options == null)
            {
                options = new ManagementAuthenticationApiKeyListOptions();
            }
            try
            {
                var response =
                    await _client.SvixHttpClient.SendRequestAsync<ListResponseApiKeyCensoredOut>(
                        method: HttpMethod.Get,
                        path: "/api/v1/management/authentication/{env_id}/api-key",
                        pathParams: new Dictionary<string, string> { { "env_id", envId } },
                        queryParams: options.QueryParams(),
                        headerParams: options.HeaderParams(),
                        cancellationToken: cancellationToken
                    );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(ListAsync)} failed");

                throw;
            }
        }

        /// <summary>
        /// List all API keys.
        /// </summary>
        public ListResponseApiKeyCensoredOut List(
            string envId,
            ManagementAuthenticationApiKeyListOptions? options = null
        )
        {
            if (options == null)
            {
                options = new ManagementAuthenticationApiKeyListOptions();
            }
            try
            {
                var response = _client.SvixHttpClient.SendRequest<ListResponseApiKeyCensoredOut>(
                    method: HttpMethod.Get,
                    path: "/api/v1/management/authentication/{env_id}/api-key",
                    pathParams: new Dictionary<string, string> { { "env_id", envId } },
                    queryParams: options.QueryParams(),
                    headerParams: options.HeaderParams()
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(List)} failed");

                throw;
            }
        }

        /// <summary>
        /// Create a new API key.
        /// </summary>
        public async Task<ApiKeyOut> CreateAsync(
            string envId,
            ApiKeyIn apiKeyIn,
            ManagementAuthenticationApiKeyCreateOptions? options = null,
            CancellationToken cancellationToken = default
        )
        {
            if (options == null)
            {
                options = new ManagementAuthenticationApiKeyCreateOptions();
            }
            apiKeyIn = apiKeyIn ?? throw new ArgumentNullException(nameof(apiKeyIn));
            try
            {
                var response = await _client.SvixHttpClient.SendRequestAsync<ApiKeyOut>(
                    method: HttpMethod.Post,
                    path: "/api/v1/management/authentication/{env_id}/api-key",
                    pathParams: new Dictionary<string, string> { { "env_id", envId } },
                    queryParams: options.QueryParams(),
                    headerParams: options.HeaderParams(),
                    content: apiKeyIn,
                    cancellationToken: cancellationToken
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(CreateAsync)} failed");

                throw;
            }
        }

        /// <summary>
        /// Create a new API key.
        /// </summary>
        public ApiKeyOut Create(
            string envId,
            ApiKeyIn apiKeyIn,
            ManagementAuthenticationApiKeyCreateOptions? options = null
        )
        {
            if (options == null)
            {
                options = new ManagementAuthenticationApiKeyCreateOptions();
            }
            apiKeyIn = apiKeyIn ?? throw new ArgumentNullException(nameof(apiKeyIn));
            try
            {
                var response = _client.SvixHttpClient.SendRequest<ApiKeyOut>(
                    method: HttpMethod.Post,
                    path: "/api/v1/management/authentication/{env_id}/api-key",
                    pathParams: new Dictionary<string, string> { { "env_id", envId } },
                    queryParams: options.QueryParams(),
                    headerParams: options.HeaderParams(),
                    content: apiKeyIn
                );
                return response.Data;
            }
            catch (ApiException e)
            {
                _client.Logger?.LogError(e, $"{nameof(Create)} failed");

                throw;
            }
        }
    }
}
