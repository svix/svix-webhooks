# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class EventTypeFromOpenApi
    # The event type's name
    attr_accessor :name
    attr_accessor :description
    attr_accessor :schemas
    attr_accessor :deprecated
    # The event type group's name
    attr_accessor :group_name
    attr_accessor :feature_flags
    attr_accessor :feature_flags_query

    ALL_FIELD ||= ["name", "description", "schemas", "deprecated", "group_name", "feature_flags", "feature_flags_query"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::EventTypeFromOpenApi` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::EventTypeFromOpenApi")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["name"] = attributes["name"]
      attrs["description"] = attributes["description"]
      attrs["schemas"] = attributes["schemas"]
      attrs["deprecated"] = attributes["deprecated"]
      attrs["group_name"] = attributes["groupName"]
      attrs["feature_flags"] = attributes["featureFlags"]
      attrs["feature_flags_query"] = attributes["featureFlagsQuery"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["name"] = Svix::serialize_primitive(@name) unless @name.nil?
      out["description"] = Svix::serialize_primitive(@description) unless @description.nil?
      out["schemas"] = Svix::serialize_primitive(@schemas) unless @schemas.nil?
      out["deprecated"] = Svix::serialize_primitive(@deprecated) unless @deprecated.nil?
      out["groupName"] = Svix::serialize_primitive(@group_name) unless @group_name.nil?
      out["featureFlags"] = Svix::serialize_primitive(@feature_flags) unless @feature_flags.nil?
      out["featureFlagsQuery"] = Svix::serialize_primitive(@feature_flags_query) unless @feature_flags_query.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
