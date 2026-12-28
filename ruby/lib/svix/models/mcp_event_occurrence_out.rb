# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  # An event, in the format of an MCP Events `EventOccurrence`.
  class McpEventOccurrenceOut
    # The `eventId` of the message, or the message's ID if it has none.
    attr_accessor :event_id
    # The event type's name
    attr_accessor :name
    attr_accessor :timestamp
    # The payload of the message.
    attr_accessor :data

    ALL_FIELD ||= ["event_id", "name", "timestamp", "data"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(
          ArgumentError,
          "The input argument (attributes) must be a hash in `Svix::McpEventOccurrenceOut` new method"
        )
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::McpEventOccurrenceOut")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["event_id"] = attributes["eventId"]
      attrs["name"] = attributes["name"]
      attrs["timestamp"] = DateTime.rfc3339(attributes["timestamp"]).to_time
      attrs["data"] = attributes["data"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["eventId"] = Svix::serialize_primitive(@event_id) unless @event_id.nil?
      out["name"] = Svix::serialize_primitive(@name) unless @name.nil?
      out["timestamp"] = Svix::serialize_primitive(@timestamp) unless @timestamp.nil?
      out["data"] = Svix::serialize_primitive(@data) unless @data.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
