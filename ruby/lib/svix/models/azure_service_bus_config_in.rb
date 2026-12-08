# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  # Configuration for an Azure Service Bus sink.
  #
  # Messages are sent with the Service Bus REST API.
  class AzureServiceBusConfigIn
    # The Service Bus namespace name, e.g. `my-namespace` for
    # `my-namespace.servicebus.windows.net`.
    #
    # Exactly one of `namespace` and `endpointUrl` must be set.
    attr_accessor :namespace
    # The name of the queue or topic to send messages to, without a trailing `/messages`.
    attr_accessor :queue_or_topic
    # How to authenticate with Service Bus.
    attr_accessor :auth
    # The URL of the namespace, for namespaces not at
    # `https://{namespace}.servicebus.windows.net`, e.g. in national clouds.
    #
    # Exactly one of `namespace` and `endpointUrl` must be set.
    attr_accessor :endpoint_url

    ALL_FIELD ||= ["namespace", "queue_or_topic", "auth", "endpoint_url"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(
          ArgumentError,
          "The input argument (attributes) must be a hash in `Svix::AzureServiceBusConfigIn` new method"
        )
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::AzureServiceBusConfigIn")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["namespace"] = attributes["namespace"]
      attrs["queue_or_topic"] = attributes["queueOrTopic"]
      attrs["auth"] = Svix::AzureServiceBusAuthIn.deserialize(attributes["auth"])
      attrs["endpoint_url"] = attributes["endpointUrl"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["namespace"] = Svix::serialize_primitive(@namespace) unless @namespace.nil?
      out["queueOrTopic"] = Svix::serialize_primitive(@queue_or_topic) unless @queue_or_topic.nil?
      out["auth"] = Svix::serialize_schema_ref(@auth) unless @auth.nil?
      out["endpointUrl"] = Svix::serialize_primitive(@endpoint_url) unless @endpoint_url.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
