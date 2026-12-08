# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class AzureServiceBusConfigPatch
    attr_accessor :namespace
    attr_accessor :queue_or_topic
    attr_accessor :auth
    attr_accessor :endpoint_url

    ALL_FIELD ||= ["namespace", "queue_or_topic", "auth", "endpoint_url"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(
          ArgumentError,
          "The input argument (attributes) must be a hash in `Svix::AzureServiceBusConfigPatch` new method"
        )
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::AzureServiceBusConfigPatch")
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
      attrs["auth"] = Svix::AzureServiceBusAuthIn.deserialize(attributes["auth"]) if attributes["auth"]
      attrs["endpoint_url"] = attributes["endpointUrl"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["namespace"] = Svix::serialize_primitive(@namespace) if @__namespace_is_defined
      out["queueOrTopic"] = Svix::serialize_primitive(@queue_or_topic) unless @queue_or_topic.nil?
      out["auth"] = Svix::serialize_schema_ref(@auth) unless @auth.nil?
      out["endpointUrl"] = Svix::serialize_primitive(@endpoint_url) if @__endpoint_url_is_defined
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
