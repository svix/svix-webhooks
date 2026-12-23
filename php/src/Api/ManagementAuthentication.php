<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Api;

use Svix\Request\SvixHttpClient;

class ManagementAuthentication
{
    public ManagementAuthenticationApiKey $apiKey;

    public function __construct(
        private readonly SvixHttpClient $client,
    ) {
        $this->apiKey = new ManagementAuthenticationApiKey($client);
    }
}
