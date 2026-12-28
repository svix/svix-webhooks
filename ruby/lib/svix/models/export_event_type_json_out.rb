# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class ExportEventTypeJsonOut
    # The OpenAPI 3.x schema
    attr_accessor :openapi_schema
    # Was this result truncated due to the limit
    attr_accessor :truncated

    ALL_FIELD ||= ["openapi_schema", "truncated"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(
          ArgumentError,
          "The input argument (attributes) must be a hash in `Svix::ExportEventTypeJsonOut` new method"
        )
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::ExportEventTypeJsonOut")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["openapi_schema"] = attributes["openapiSchema"]
      attrs["truncated"] = attributes["truncated"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["openapiSchema"] = Svix::serialize_primitive(@openapi_schema) unless @openapi_schema.nil?
      out["truncated"] = Svix::serialize_primitive(@truncated) unless @truncated.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
