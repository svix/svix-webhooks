# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class StreamEventTypePatch
    attr_accessor :description
    attr_accessor :feature_flags
    # Array value filter for feature flags.
    #
    # Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
    #
    # [docs]: https://docs.svix.com/array-value-filters
    attr_accessor :feature_flags_query
    attr_accessor :deprecated
    attr_accessor :archived

    ALL_FIELD ||= ["description", "feature_flags", "feature_flags_query", "deprecated", "archived"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::StreamEventTypePatch` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::StreamEventTypePatch")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["description"] = attributes["description"]
      attrs["feature_flags"] = attributes["featureFlags"]
      attrs["feature_flags_query"] = attributes["featureFlagsQuery"]
      attrs["deprecated"] = attributes["deprecated"]
      attrs["archived"] = attributes["archived"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["description"] = Svix::serialize_primitive(@description) if @__description_is_defined
      out["featureFlags"] = Svix::serialize_primitive(@feature_flags) if @__feature_flags_is_defined
      out["featureFlagsQuery"] = Svix::serialize_primitive(@feature_flags_query) if @__feature_flags_query_is_defined
      out["deprecated"] = Svix::serialize_primitive(@deprecated) unless @deprecated.nil?
      out["archived"] = Svix::serialize_primitive(@archived) unless @archived.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
