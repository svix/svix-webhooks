# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class McpEventsPollIn
    # The event to poll. It must be an existing event type.
    attr_accessor :name
    # The filter arguments of the `events/poll` request, as described by the
    # event's `inputSchema`. Together with `name` and `subscriber` they
    # identify the subscription.
    #
    # They're stored in the polling endpoint's `mcpEventArguments` metadata,
    # but aren't used to filter messages; use `channels` for that.
    attr_accessor :arguments
    # The `cursor` of the previous poll's response. Omit it or set it to
    # `null` on the first poll.
    #
    # Without a cursor, the poll returns no events. The cursor of its response
    # starts with the next event. Send the cursor of each response in the next poll.
    # If a response is lost, poll again with the previous cursor to get the
    # same events.
    #
    # If Svix didn't return the cursor for this subscription, the poll starts
    # with the next event and sets `truncated` in the response. Such a cursor
    # is, for example, a cursor of a deleted subscription.
    attr_accessor :cursor
    # Only return events that are at most this old, in milliseconds. The age
    # of a scheduled message starts at its `deliverAt`. This has no effect
    # without a cursor.
    attr_accessor :max_age_ms
    # The maximum number of events to return. The default is 50.
    attr_accessor :max_events
    # Identifies the subscriber, for example the principal of the MCP client.
    # Subscribers that poll the same event with the same arguments each get
    # all events.
    attr_accessor :subscriber
    # How long the subscription lasts after the last poll, in milliseconds.
    # Omit for the default of 7 days, or set to `null` for a subscription that
    # never expires. Svix doesn't keep events for a subscription that
    # expired.
    #
    # A poll never makes the lifetime of a subscription shorter. If polls send
    # different values, the subscription lasts until the latest expiry. After
    # a poll sends `null`, only an unsubscribe ends the subscription.
    attr_accessor :ttl_ms
    # Only return messages with one of these channels, for example ones
    # derived from `arguments`. Omit to return all messages of the event
    # type.
    #
    # The channels of a subscription can't change. Each poll of a
    # subscription must send the channels of its first poll.
    attr_accessor :channels

    ALL_FIELD ||= ["name", "arguments", "cursor", "max_age_ms", "max_events", "subscriber", "ttl_ms", "channels"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::McpEventsPollIn` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::McpEventsPollIn")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["name"] = attributes["name"]
      attrs["arguments"] = attributes["arguments"]
      attrs["cursor"] = attributes["cursor"]
      attrs["max_age_ms"] = attributes["maxAgeMs"]
      attrs["max_events"] = attributes["maxEvents"]
      attrs["subscriber"] = attributes["subscriber"]
      attrs["ttl_ms"] = attributes["ttlMs"]
      attrs["channels"] = attributes["channels"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["name"] = Svix::serialize_primitive(@name) unless @name.nil?
      out["arguments"] = Svix::serialize_primitive(@arguments) unless @arguments.nil?
      out["cursor"] = Svix::serialize_primitive(@cursor) unless @cursor.nil?
      out["maxAgeMs"] = Svix::serialize_primitive(@max_age_ms) unless @max_age_ms.nil?
      out["maxEvents"] = Svix::serialize_primitive(@max_events) unless @max_events.nil?
      out["subscriber"] = Svix::serialize_primitive(@subscriber) unless @subscriber.nil?
      out["ttlMs"] = Svix::serialize_primitive(@ttl_ms) unless @ttl_ms.nil?
      out["channels"] = Svix::serialize_primitive(@channels) unless @channels.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
