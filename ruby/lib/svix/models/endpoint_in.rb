# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class EndpointIn
    attr_accessor :url
    attr_accessor :description
    # Maximum messages per second to send to this endpoint.
    #
    # Outgoing messages will be throttled to this rate.
    attr_accessor :throttle_rate
    # Optional unique identifier for the endpoint.
    attr_accessor :uid
    attr_accessor :disabled
    attr_accessor :event_types
    # List of message channels this endpoint listens to (omit for all).
    #
    # Mutually exclusive with `channels_query`.
    attr_accessor :channels
    # Array value filter for message channels this endpoint listens to.
    #
    # Mutually exclusive with `channels`. See [docs] for the filter syntax.
    #
    # [docs]: https://docs.svix.com/array-value-filters
    attr_accessor :channels_query
    # The endpoint's verification secret.
    #
    # Format: `base64` encoded random bytes optionally prefixed with `whsec_`.
    # It is recommended to not set this and let the server generate the secret.
    attr_accessor :secret
    attr_accessor :metadata
    attr_accessor :headers

    ALL_FIELD ||= [
      "url",
      "description",
      "throttle_rate",
      "uid",
      "disabled",
      "event_types",
      "channels",
      "channels_query",
      "secret",
      "metadata",
      "headers"
    ].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::EndpointIn` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::EndpointIn")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["url"] = attributes["url"]
      attrs["description"] = attributes["description"]
      attrs["throttle_rate"] = attributes["throttleRate"]
      attrs["uid"] = attributes["uid"]
      attrs["disabled"] = attributes["disabled"]
      attrs["event_types"] = attributes["eventTypes"]
      attrs["channels"] = attributes["channels"]
      attrs["channels_query"] = attributes["channelsQuery"]
      attrs["secret"] = attributes["secret"]
      attrs["metadata"] = attributes["metadata"]
      attrs["headers"] = attributes["headers"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["url"] = Svix::serialize_primitive(@url) unless @url.nil?
      out["description"] = Svix::serialize_primitive(@description) unless @description.nil?
      out["throttleRate"] = Svix::serialize_primitive(@throttle_rate) unless @throttle_rate.nil?
      out["uid"] = Svix::serialize_primitive(@uid) unless @uid.nil?
      out["disabled"] = Svix::serialize_primitive(@disabled) unless @disabled.nil?
      out["eventTypes"] = Svix::serialize_primitive(@event_types) unless @event_types.nil?
      out["channels"] = Svix::serialize_primitive(@channels) unless @channels.nil?
      out["channelsQuery"] = Svix::serialize_primitive(@channels_query) unless @channels_query.nil?
      out["secret"] = Svix::serialize_primitive(@secret) unless @secret.nil?
      out["metadata"] = Svix::serialize_primitive(@metadata) unless @metadata.nil?
      out["headers"] = Svix::serialize_primitive(@headers) unless @headers.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
