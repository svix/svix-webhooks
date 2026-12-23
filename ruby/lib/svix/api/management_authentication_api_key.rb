# frozen_string_literal: true
# This file is @generated

require "net/http"

module Svix
  class ManagementAuthenticationApiKey
    def initialize(client)
      @client = client
    end

    def expire(env_id, key_id, api_key_expire_in, options = {})
      options = options.transform_keys(&:to_s)
      @client.execute_request(
        "POST",
        "/api/v1/management/authentication/#{env_id}/api-key/#{key_id}/expire",
        headers: {
          "idempotency-key" => options["idempotency-key"]
        },
        body: api_key_expire_in
      )
    end

    def get(env_id, key_id)
      res = @client.execute_request(
        "GET",
        "/api/v1/management/authentication/#{env_id}/api-key/#{key_id}"
      )
      ApiKeyCensoredOut.deserialize(res)
    end

    def update(env_id, key_id, api_key_update)
      res = @client.execute_request(
        "PUT",
        "/api/v1/management/authentication/#{env_id}/api-key/#{key_id}",
        body: api_key_update
      )
      ApiKeyCensoredOut.deserialize(res)
    end

    def patch(env_id, key_id, api_key_patch)
      res = @client.execute_request(
        "PATCH",
        "/api/v1/management/authentication/#{env_id}/api-key/#{key_id}",
        body: api_key_patch
      )
      ApiKeyCensoredOut.deserialize(res)
    end

    def list(env_id, options = {})
      options = options.transform_keys(&:to_s)
      res = @client.execute_request(
        "GET",
        "/api/v1/management/authentication/#{env_id}/api-key",
        query_params: {
          "limit" => options["limit"],
          "iterator" => options["iterator"],
          "order" => options["order"]
        }
      )
      ListResponseApiKeyCensoredOut.deserialize(res)
    end

    def create(env_id, api_key_in, options = {})
      options = options.transform_keys(&:to_s)
      res = @client.execute_request(
        "POST",
        "/api/v1/management/authentication/#{env_id}/api-key",
        headers: {
          "idempotency-key" => options["idempotency-key"]
        },
        body: api_key_in
      )
      ApiKeyOut.deserialize(res)
    end

  end
end
