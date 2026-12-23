# frozen_string_literal: true
# This file is @generated
require "json"

module Svix
  class ApiKeyCensoredOut
    # A censored copy of the API key.
    attr_accessor :censored_token
    # The API key's ID.
    attr_accessor :id
    # The API key's name.
    attr_accessor :name
    # When the API key was created.
    attr_accessor :created_at
    # When the API key expires. Null means it does not expire.
    attr_accessor :expires_at
    # The scopes assigned to this API key. Each scope is a `resource:Action` pair, such as `message:Read`. Null means the key is unrestricted.
    attr_accessor :scopes

    ALL_FIELD ||= ["censored_token", "id", "name", "created_at", "expires_at", "scopes"].freeze
    private_constant :ALL_FIELD

    def initialize(attributes = {})
      unless attributes.is_a?(Hash)
        fail(ArgumentError, "The input argument (attributes) must be a hash in `Svix::ApiKeyCensoredOut` new method")
      end

      attributes.each do |k, v|
        unless ALL_FIELD.include?(k.to_s)
          fail(ArgumentError, "The field #{k} is not part of Svix::ApiKeyCensoredOut")
        end

        instance_variable_set("@#{k}", v)
        instance_variable_set("@__#{k}_is_defined", true)
      end
    end

    def self.deserialize(attributes = {})
      attributes = attributes.transform_keys(&:to_s)
      attrs = Hash.new
      attrs["censored_token"] = attributes["censoredToken"]
      attrs["id"] = attributes["id"]
      attrs["name"] = attributes["name"]
      attrs["created_at"] = DateTime.rfc3339(attributes["createdAt"]).to_time
      attrs["expires_at"] = DateTime.rfc3339(attributes["expiresAt"]).to_time if attributes["expiresAt"]
      attrs["scopes"] = attributes["scopes"]
      new(attrs)
    end

    def serialize
      out = Hash.new
      out["censoredToken"] = Svix::serialize_primitive(@censored_token) unless @censored_token.nil?
      out["id"] = Svix::serialize_primitive(@id) unless @id.nil?
      out["name"] = Svix::serialize_primitive(@name) unless @name.nil?
      out["createdAt"] = Svix::serialize_primitive(@created_at) unless @created_at.nil?
      out["expiresAt"] = Svix::serialize_primitive(@expires_at) unless @expires_at.nil?
      out["scopes"] = Svix::serialize_primitive(@scopes) unless @scopes.nil?
      out
    end

    # Serializes the object to a json string
    # @return String
    def to_json(*args)
      serialize.to_json(*args)
    end
  end
end
