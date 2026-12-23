// this file is @generated
package com.svix.api;

import com.svix.SvixHttpClient;

import lombok.Getter;

public class ManagementAuthentication {
    private final SvixHttpClient client;

    @Getter private final ManagementAuthenticationApiKey apiKey;

    public ManagementAuthentication(SvixHttpClient client) {
        this.client = client;
        this.apiKey = new ManagementAuthenticationApiKey(client);
    }
}
