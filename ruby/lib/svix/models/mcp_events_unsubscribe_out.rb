# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class McpEventsUnsubscribeOut
    # Whether the subscriber acknowledged the `terminated` envelope with a
    # 2xx response. Always `false` if `terminate` wasn't set or the
    # subscription doesn't exist.
    attr_accessor :terminated_delivered

    ALL_FIELD ||= ["terminated_delivered"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(
          ArgumentError,
          "The input argument (attributes) must be a hash in `Svix::McpEventsUnsubscribeOut` new method"
        )
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::McpEventsUnsubscribeOut")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["terminated_delivered"] = attributes["terminatedDelivered"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["terminatedDelivered"] = Svix::serialize_primitive(@terminated_delivered) unless @terminated_delivered.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
