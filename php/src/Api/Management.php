<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Api;

use Svix\Request\SvixHttpClient;

class Management
{
    public ManagementAuthentication $authentication;

    public function __construct(
        private readonly SvixHttpClient $client,
    ) {
        $this->authentication = new ManagementAuthentication($client);
    }
}
