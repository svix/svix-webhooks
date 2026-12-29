# frozen_string_literal: true
# This file is @generated

require "net/http"

module Svix
  class ManagementAuthentication
    attr_accessor :api_key
    def initialize(client)
      @client = client
      @api_key = ManagementAuthenticationApiKey.new(client)
    end
  end
end
