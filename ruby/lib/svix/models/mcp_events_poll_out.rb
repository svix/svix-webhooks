# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class McpEventsPollOut
    # The subscription's ID, which is also the UID of its polling endpoint.
    attr_accessor :id
    attr_accessor :events
    # Send this as `cursor` in the next poll. It can be different from the
    # request's cursor, also if the response has no events.
    attr_accessor :cursor
    # Whether Svix skipped events after the request's cursor. The causes are:
    # `maxAgeMs`, an expired or deleted subscription, an event whose payload
    # was deleted, or events that Svix no longer keeps. If Svix can't know
    # whether it skipped events, this is also `true`.
    attr_accessor :truncated
    # Whether more events are available now. If `true`, poll again at once.
    attr_accessor :has_more
    # How long to wait before the next poll, in milliseconds, if `hasMore`
    # is `false`.
    attr_accessor :next_poll_ms

    ALL_FIELD ||= ["id", "events", "cursor", "truncated", "has_more", "next_poll_ms"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::McpEventsPollOut` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::McpEventsPollOut")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["id"] = attributes["id"]
      attrs["events"] = attributes["events"].map { |v| Svix::McpEventOccurrenceOut.deserialize(v) }
      attrs["cursor"] = attributes["cursor"]
      attrs["truncated"] = attributes["truncated"]
      attrs["has_more"] = attributes["hasMore"]
      attrs["next_poll_ms"] = attributes["nextPollMs"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["id"] = Svix::serialize_primitive(@id) unless @id.nil?
      out["events"] = @events.map { |v| v.serialize } unless @events.nil?
      out["cursor"] = Svix::serialize_primitive(@cursor) unless @cursor.nil?
      out["truncated"] = Svix::serialize_primitive(@truncated) unless @truncated.nil?
      out["hasMore"] = Svix::serialize_primitive(@has_more) unless @has_more.nil?
      out["nextPollMs"] = Svix::serialize_primitive(@next_poll_ms) unless @next_poll_ms.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
