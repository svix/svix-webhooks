# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class AzureServiceBusSasAuthIn
    # The name of the Shared Access policy. The policy must have the `Send` claim.
    attr_accessor :shared_access_key_name
    # The primary or secondary key of the Shared Access policy.
    attr_accessor :shared_access_key

    ALL_FIELD ||= ["shared_access_key_name", "shared_access_key"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(
          ArgumentError,
          "The input argument (attributes) must be a hash in `Svix::AzureServiceBusSasAuthIn` new method"
        )
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::AzureServiceBusSasAuthIn")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["shared_access_key_name"] = attributes["sharedAccessKeyName"]
      attrs["shared_access_key"] = attributes["sharedAccessKey"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      unless @shared_access_key_name.nil?
        out["sharedAccessKeyName"] = Svix::serialize_primitive(@shared_access_key_name)
      end

      out["sharedAccessKey"] = Svix::serialize_primitive(@shared_access_key) unless @shared_access_key.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
