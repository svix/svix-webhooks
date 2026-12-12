<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class AzureServiceBusSasAuthIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string $sharedAccessKeyName The name of the Shared Access policy. The policy must have the `Send` claim.
     * @param string $sharedAccessKey     the primary or secondary key of the Shared Access policy
     */
    private function __construct(
        public readonly string $sharedAccessKeyName,
        public readonly string $sharedAccessKey,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of AzureServiceBusSasAuthIn with required fields.
     */
    public static function create(
        string $sharedAccessKeyName,
        string $sharedAccessKey,
    ): self {
        return new self(
            sharedAccessKeyName: $sharedAccessKeyName,
            sharedAccessKey: $sharedAccessKey,
            setFields: ['sharedAccessKeyName' => true, 'sharedAccessKey' => true]
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'sharedAccessKeyName' => $this->sharedAccessKeyName,
            'sharedAccessKey' => $this->sharedAccessKey];

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            sharedAccessKeyName: \Svix\Utils::deserializeString($data, 'sharedAccessKeyName', true, 'AzureServiceBusSasAuthIn'),
            sharedAccessKey: \Svix\Utils::deserializeString($data, 'sharedAccessKey', true, 'AzureServiceBusSasAuthIn')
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
