<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

/**
 * Configuration for an Azure Service Bus sink.
 *
 * Messages are sent with the Service Bus REST API.
 */
class AzureServiceBusConfigIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string|null $namespace The Service Bus namespace name, e.g. `my-namespace` for
     *                               `my-namespace.servicebus.windows.net`.
     *
     * Exactly one of `namespace` and `endpointUrl` must be set.
     * @param string                $queueOrTopic the name of the queue or topic to send messages to, without a trailing `/messages`
     * @param AzureServiceBusAuthIn $auth         how to authenticate with Service Bus
     * @param string|null           $endpointUrl  The URL of the namespace, for namespaces not at
     *                                            `https://{namespace}.servicebus.windows.net`, e.g. in national clouds.
     *
     * Exactly one of `namespace` and `endpointUrl` must be set.
     */
    private function __construct(
        public readonly string $queueOrTopic,
        public readonly AzureServiceBusAuthIn $auth,
        public readonly ?string $namespace = null,
        public readonly ?string $endpointUrl = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of AzureServiceBusConfigIn with required fields.
     */
    public static function create(
        string $queueOrTopic,
        AzureServiceBusAuthIn $auth,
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
            namespace: \Svix\Utils::deserializeString($data, 'namespace', false, 'AzureServiceBusConfigIn'),
            queueOrTopic: \Svix\Utils::deserializeString($data, 'queueOrTopic', true, 'AzureServiceBusConfigIn'),
            auth: \Svix\Utils::deserializeObject($data, 'auth', true, 'AzureServiceBusConfigIn', [AzureServiceBusAuthIn::class, 'fromMixed']),
            endpointUrl: \Svix\Utils::getValFromJson($data, 'endpointUrl', false, 'AzureServiceBusConfigIn')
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
