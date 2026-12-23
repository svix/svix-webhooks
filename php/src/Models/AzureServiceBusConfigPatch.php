<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class AzureServiceBusConfigPatch implements \JsonSerializable
{
    private array $setFields = [];

    private function __construct(
        public readonly ?string $namespace = null,
        public readonly ?string $queueOrTopic = null,
        public readonly ?AzureServiceBusAuthIn $auth = null,
        public readonly ?string $endpointUrl = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of AzureServiceBusConfigPatch with required fields.
     */
    public static function create(
    ): self {
        return new self(
            namespace: null,
            queueOrTopic: null,
            auth: null,
            endpointUrl: null,
            setFields: []
        );
    }

    public function withNamespace(?string $namespace): self
    {
        $setFields = $this->setFields;
        $setFields['namespace'] = true;

        return new self(
            namespace: $namespace,
            queueOrTopic: $this->queueOrTopic,
            auth: $this->auth,
            endpointUrl: $this->endpointUrl,
            setFields: $setFields
        );
    }

    public function withQueueOrTopic(?string $queueOrTopic): self
    {
        $setFields = $this->setFields;
        $setFields['queueOrTopic'] = true;

        return new self(
            namespace: $this->namespace,
            queueOrTopic: $queueOrTopic,
            auth: $this->auth,
            endpointUrl: $this->endpointUrl,
            setFields: $setFields
        );
    }

    public function withAuth(?AzureServiceBusAuthIn $auth): self
    {
        $setFields = $this->setFields;
        $setFields['auth'] = true;

        return new self(
            namespace: $this->namespace,
            queueOrTopic: $this->queueOrTopic,
            auth: $auth,
            endpointUrl: $this->endpointUrl,
            setFields: $setFields
        );
    }

    public function withEndpointUrl(?string $endpointUrl): self
    {
        $setFields = $this->setFields;
        $setFields['endpointUrl'] = true;

        return new self(
            namespace: $this->namespace,
            queueOrTopic: $this->queueOrTopic,
            auth: $this->auth,
            endpointUrl: $endpointUrl,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
        ];

        if (isset($this->setFields['namespace'])) {
            $data['namespace'] = $this->namespace;
        }
        if (null !== $this->queueOrTopic) {
            $data['queueOrTopic'] = $this->queueOrTopic;
        }
        if (null !== $this->auth) {
            $data['auth'] = $this->auth;
        }
        if (isset($this->setFields['endpointUrl'])) {
            $data['endpointUrl'] = $this->endpointUrl;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            namespace: \Svix\Utils::deserializeString($data, 'namespace', false, 'AzureServiceBusConfigPatch'),
            queueOrTopic: \Svix\Utils::deserializeString($data, 'queueOrTopic', false, 'AzureServiceBusConfigPatch'),
            auth: \Svix\Utils::deserializeObject($data, 'auth', false, 'AzureServiceBusConfigPatch', [AzureServiceBusAuthIn::class, 'fromMixed']),
            endpointUrl: \Svix\Utils::getValFromJson($data, 'endpointUrl', false, 'AzureServiceBusConfigPatch')
        );
    }

    /**
     * Create an instance from a json string.
     */
    public static function fromJson(string $json): self
    {
        $data = json_decode(json: $json, associative: true, depth: 512, flags: JSON_THROW_ON_ERROR);

        return self::fromMixed($data);
    }
}
