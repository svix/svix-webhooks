# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class MessageEndpointOut
    # The Endpoint's ID.
    attr_accessor :id
    attr_accessor :status
    attr_accessor :status_text
    attr_accessor :next_attempt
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
    attr_accessor :channels
    # Array value filter for message channels this endpoint listens to.
    #
    # Mutually exclusive with `channels`. See [docs] for the filter syntax.
    #
    # [docs]: https://docs.svix.com/array-value-filters
    attr_accessor :channels_query
    attr_accessor :created_at
    attr_accessor :updated_at
    # When the endpoint expires, if ever.
    #
    # No messages are sent to the endpoint after this time.
    attr_accessor :expiry

    ALL_FIELD ||= [
      "id",
      "status",
      "status_text",
      "next_attempt",
      "url",
      "description",
      "throttle_rate",
      "uid",
      "disabled",
      "event_types",
      "channels",
      "channels_query",
      "created_at",
      "updated_at",
      "expiry"
    ].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::MessageEndpointOut` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::MessageEndpointOut")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["id"] = attributes["id"]
      attrs["status"] = Svix::MessageStatus.deserialize(attributes["status"])
      attrs["status_text"] = Svix::MessageStatusText.deserialize(attributes["statusText"])
      attrs["next_attempt"] = DateTime.rfc3339(attributes["nextAttempt"]).to_time if attributes["nextAttempt"]
      attrs["url"] = attributes["url"]
      attrs["description"] = attributes["description"]
      attrs["throttle_rate"] = attributes["throttleRate"]
      attrs["uid"] = attributes["uid"]
      attrs["disabled"] = attributes["disabled"]
      attrs["event_types"] = attributes["eventTypes"]
      attrs["channels"] = attributes["channels"]
      attrs["channels_query"] = attributes["channelsQuery"]
      attrs["created_at"] = DateTime.rfc3339(attributes["createdAt"]).to_time
      attrs["updated_at"] = DateTime.rfc3339(attributes["updatedAt"]).to_time
      attrs["expiry"] = DateTime.rfc3339(attributes["expiry"]).to_time if attributes["expiry"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["id"] = Svix::serialize_primitive(@id) unless @id.nil?
      out["status"] = Svix::serialize_schema_ref(@status) unless @status.nil?
      out["statusText"] = Svix::serialize_schema_ref(@status_text) unless @status_text.nil?
      out["nextAttempt"] = Svix::serialize_primitive(@next_attempt) unless @next_attempt.nil?
      out["url"] = Svix::serialize_primitive(@url) unless @url.nil?
      out["description"] = Svix::serialize_primitive(@description) unless @description.nil?
      out["throttleRate"] = Svix::serialize_primitive(@throttle_rate) unless @throttle_rate.nil?
      out["uid"] = Svix::serialize_primitive(@uid) unless @uid.nil?
      out["disabled"] = Svix::serialize_primitive(@disabled) unless @disabled.nil?
      out["eventTypes"] = Svix::serialize_primitive(@event_types) unless @event_types.nil?
      out["channels"] = Svix::serialize_primitive(@channels) unless @channels.nil?
      out["channelsQuery"] = Svix::serialize_primitive(@channels_query) unless @channels_query.nil?
      out["createdAt"] = Svix::serialize_primitive(@created_at) unless @created_at.nil?
      out["updatedAt"] = Svix::serialize_primitive(@updated_at) unless @updated_at.nil?
      out["expiry"] = Svix::serialize_primitive(@expiry) unless @expiry.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
