# frozen_string_literal: true
# This file is @generated

module Svix
  class SvixOptions
    attr_accessor :debug
    attr_accessor :server_url

    def initialize(debug = false, server_url = nil)
      @debug = debug
      @server_url = server_url
    end
  end

  class Client
    attr_accessor :application
    attr_accessor :authentication
    attr_accessor :autoconfig_subscription
    attr_accessor :background_task
    attr_accessor :connector
    attr_accessor :destination
    attr_accessor :endpoint
    attr_accessor :environment
    attr_accessor :event_type
    attr_accessor :health
    attr_accessor :ingest
    attr_accessor :integration
    attr_accessor :management
    attr_accessor :message
    attr_accessor :message_attempt
    attr_accessor :operational_webhook
    attr_accessor :statistics
    attr_accessor :streaming

    def initialize(auth_token, options = SvixOptions.new)
      region = auth_token.split(".").last
      if region == "us"
        regional_url = "https://api.us.svix.com"
      elsif region == "eu"
        regional_url = "https://api.eu.svix.com"
      elsif region == "in"
        regional_url = "https://api.in.svix.com"
      elsif region == "ca"
        regional_url = "https://api.ca.svix.com"
      elsif region == "au"
        regional_url = "https://api.au.svix.com"
      else
        regional_url = "https://api.svix.com"
      end

      uri = URI(options.server_url || regional_url)
      api_client = SvixHttpClient.new(auth_token, uri)

      @application = Application.new(api_client)
      @authentication = Authentication.new(api_client)
      @autoconfig_subscription = AutoconfigSubscription.new(api_client)
      @background_task = BackgroundTask.new(api_client)
      @connector = Connector.new(api_client)
      @destination = Destination.new(api_client)
      @endpoint = Endpoint.new(api_client)
      @environment = Environment.new(api_client)
      @event_type = EventType.new(api_client)
      @health = Health.new(api_client)
      @ingest = Ingest.new(api_client)
      @integration = Integration.new(api_client)
      @management = Management.new(api_client)
      @message = Message.new(api_client)
      @message_attempt = MessageAttempt.new(api_client)
      @operational_webhook = OperationalWebhook.new(api_client)
      @statistics = Statistics.new(api_client)
      @streaming = Streaming.new(api_client)
    end
  end
end
