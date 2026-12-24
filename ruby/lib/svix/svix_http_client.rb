# frozen_string_literal: true

require "cgi"
require "uri"
require "net/http"
require "openssl"
require "securerandom"

module Svix
  class SvixHttpClient
    TIMEOUT_SECONDS = 15

    def initialize(token, base_url)
      @token = token
      # Strip trailing slashes so that `https://api.svix.com/` does not
      # produce request URLs such as `https://api.svix.com//api/v1/app`.
      @base_url = base_url.to_s.sub(%r{/+\z}, "")
    end

    def execute_request(method, path, **kwargs)
      query_params = kwargs[:query_params] || {}
      headers = kwargs[:headers] || {}
      body = kwargs[:body] || {}

      uri = URI("#{@base_url}#{path}")
      encoded_query = encode_query_params(query_params)
      if encoded_query != ""
        uri.query = encoded_query
      end

      http = Net::HTTP.new(uri.host, uri.port)
      http.use_ssl = (uri.scheme == "https")
      http.open_timeout = TIMEOUT_SECONDS
      http.read_timeout = TIMEOUT_SECONDS
      http.write_timeout = TIMEOUT_SECONDS

      # Dynamically select the request class based on method
      request_class = case method.to_s.upcase
      when "GET"
        Net::HTTP::Get
      when "POST"
        Net::HTTP::Post
      when "PUT"
        Net::HTTP::Put
      when "DELETE"
        Net::HTTP::Delete
      when "PATCH"
        Net::HTTP::Patch
      when "HEAD"
        Net::HTTP::Head
      else
        raise ArgumentError, "Unsupported HTTP method: #{method}"
      end

      user_agent_fields = [
        "svix-libs/#{VERSION}/ruby",
        "ruby/#{RUBY_VERSION}",
        "#{RbConfig::CONFIG["host_os"]}/#{RbConfig::CONFIG["host_cpu"]}"
      ]

      # Create request object
      request = request_class.new(uri.request_uri)
      request["Authorization"] = "Bearer #{@token}"
      request["User-Agent"] = user_agent_fields.join(" ")
      request["svix-req-id"] = rand(0...(2**64))

      # Add headers
      headers.each { |key, value| request[key] = value }

      # Check if idempotency-key header already exists
      if !request.key?("idempotency-key") && method.to_s.upcase == "POST"
        request["idempotency-key"] = "auto_" + SecureRandom.uuid.to_s
      end

      # Add body for non-GET requests
      if %w[POST PUT PATCH].include?(method.to_s.upcase) && !body.nil?
        request.body = body.to_json
        request["Content-Type"] = "application/json"
      end

      res = execute_request_with_retries(request, http)

      # Execute request
      if Integer(res.code) == 204
        nil
      elsif Integer(res.code) >= 200 && Integer(res.code) <= 299
        JSON.parse(res.body)
      else
        fail(
          ApiError.new(
            code: Integer(res.code),
            response_headers: res.each_header.to_h,
            response_body: res.body
          )
        )
      end
    end

    # Network-level errors (timeouts, connection failures, etc.) that are retried
    RETRYABLE_ERRORS = [
      Timeout::Error,
      SocketError,
      SystemCallError,
      IOError,
      Net::ProtocolError,
      Net::HTTPBadResponse,
      OpenSSL::SSL::SSLError
    ].freeze

    private def execute_request_with_retries(request, http)
      [0.05, 0.1, 0.2].each_with_index do |sleep_duration, index|
        begin
          res = http.request(request)
          return res unless Integer(res.code).then { |c| c == 408 || c == 423 || c >= 500 }
        rescue *RETRYABLE_ERRORS
          # retried below
        end

        sleep(sleep_duration)
        request["svix-retry-count"] = index + 1
      end

      http.request(request)
    end

    private def encode_query_params(query_params = {})
      encoded_query_pairs = []
      query_params.each do |k, v|
        if !v.nil?
          if v.is_a?(Array)
            encoded_query_pairs.append("#{k}=" + CGI.escape(v.sort.join(",")))
          elsif v.is_a?(Time)
            encoded_query_pairs.append("#{k}=#{CGI.escape(v.getutc.to_datetime.rfc3339)}")
          else
            encoded_query_pairs.append("#{k}=#{CGI.escape(v.to_s)}")
          end
        elsif k == "with_content"
          # default with_content to false, it only defaults to true
          # server-side because of backwards-compatibility
          encoded_query_pairs.append("#{k}=false")
        elsif k == "expanded_statuses"
          # default expanded_statuses to true, it only defaults to false
          # server-side because of backwards-compatibility
          encoded_query_pairs.append("#{k}=true")
        end
      end

      encoded_query_pairs.join("&")
    end
  end
end
