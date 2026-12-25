# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  # A JSON-RPC error, as sent in MCP Events' `terminated` envelope.
  class McpEventsErrorIn
    # The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's
    # access was revoked.
    attr_accessor :code
    # The error's message, e.g. `Forbidden`.
    attr_accessor :message
    # More information about the error, e.g.
    # `{"reason": "Access revoked"}`. Its JSON serialization must not be
    # larger than 4096 bytes.
    attr_accessor :data

    ALL_FIELD ||= ["code", "message", "data"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::McpEventsErrorIn` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::McpEventsErrorIn")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["code"] = attributes["code"]
      attrs["message"] = attributes["message"]
      attrs["data"] = attributes["data"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["code"] = Svix::serialize_primitive(@code) unless @code.nil?
      out["message"] = Svix::serialize_primitive(@message) unless @message.nil?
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
