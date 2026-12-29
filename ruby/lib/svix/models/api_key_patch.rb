# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class ApiKeyPatch
    # The API key's name. Omit to leave the current name unchanged.
    attr_accessor :name
    # Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Set to null to make the key unrestricted. Omit to leave the current scopes unchanged.
    attr_accessor :scopes

    ALL_FIELD ||= ["name", "scopes"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::ApiKeyPatch` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::ApiKeyPatch")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["name"] = attributes["name"]
      attrs["scopes"] = attributes["scopes"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["name"] = Svix::serialize_primitive(@name) if @__name_is_defined
      out["scopes"] = Svix::serialize_primitive(@scopes) if @__scopes_is_defined
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
