# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class McpEventsPollUnsubscribeIn
    # The event that the polls were made for.
    attr_accessor :name
    # The filter arguments that the polls were made with.
    attr_accessor :arguments
    # The `subscriber` that the polls were made with. Omit it if the polls
    # didn't have one.
    attr_accessor :subscriber

    ALL_FIELD ||= ["name", "arguments", "subscriber"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(
          ArgumentError,
          "The input argument (attributes) must be a hash in `Svix::McpEventsPollUnsubscribeIn` new method"
        )
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::McpEventsPollUnsubscribeIn")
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
      attrs["subscriber"] = attributes["subscriber"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["name"] = Svix::serialize_primitive(@name) unless @name.nil?
      out["arguments"] = Svix::serialize_primitive(@arguments) unless @arguments.nil?
      out["subscriber"] = Svix::serialize_primitive(@subscriber) unless @subscriber.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
