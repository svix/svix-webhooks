<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class AzureServiceBusConfigOut implements \JsonSerializable
{
    private array $setFields = [];

    private function __construct(
        public readonly string $queueOrTopic,
        public readonly AzureServiceBusAuthOut $auth,
        public readonly ?string $namespace = null,
        public readonly ?string $endpointUrl = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of AzureServiceBusConfigOut with required fields.
     */
    public static function create(
        string $queueOrTopic,
        AzureServiceBusAuthOut $auth,
    ): self {
        return new self(
            namespace: null,
            queueOrTopic: $queueOrTopic,
            auth: $auth,
            endpointUrl: null,
            setFields: ['queueOrTopic' => true, 'auth' => true]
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
            'queueOrTopic' => $this->queueOrTopic,
            'auth' => $this->auth];

        if (isset($this->setFields['namespace'])) {
            $data['namespace'] = $this->namespace;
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
            namespace: \Svix\Utils::deserializeString($data, 'namespace', false, 'AzureServiceBusConfigOut'),
            queueOrTopic: \Svix\Utils::deserializeString($data, 'queueOrTopic', true, 'AzureServiceBusConfigOut'),
            auth: \Svix\Utils::deserializeObject($data, 'auth', true, 'AzureServiceBusConfigOut', [AzureServiceBusAuthOut::class, 'fromMixed']),
            endpointUrl: \Svix\Utils::getValFromJson($data, 'endpointUrl', false, 'AzureServiceBusConfigOut')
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
