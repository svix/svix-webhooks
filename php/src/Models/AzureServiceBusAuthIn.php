<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class AzureServiceBusAuthIn implements \JsonSerializable
{
    private array $setFields = [];

    private function __construct(
        public readonly AzureServiceBusAuthInConfig $config,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of AzureServiceBusAuthIn with required fields.
     */
    public static function create(
        AzureServiceBusAuthInConfig $config,
    ): self {
        return new self(
            config: $config,
            setFields: [
                'config' => true, ]
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'type' => $this->config->variantName(),
            'config' => $this->config,
        ];

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            config: AzureServiceBusAuthInConfig::fromTypeAndConfig(
                \Svix\Utils::deserializeString($data, 'type', true, 'AzureServiceBusAuthIn'),
                \Svix\Utils::getValFromJson($data, 'config', false, 'AzureServiceBusAuthIn') ?? []
            ),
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

abstract class AzureServiceBusAuthInConfig implements \JsonSerializable
{
    abstract public function variantName(): string;

    abstract public function configPayload(): mixed;

    public static function sas(AzureServiceBusSasAuthIn $sas): AzureServiceBusAuthInConfig\Sas
    {
        return new AzureServiceBusAuthInConfig\Sas($sas);
    }

    public static function fromTypeAndConfig(string $type, mixed $config): self
    {
        $config ??= [];

        return match ($type) {
            'sas' => self::sas(AzureServiceBusSasAuthIn::fromMixed($config)),
            default => throw new \InvalidArgumentException("Unknown type: {$type}"),
        };
    }

    public function jsonSerialize(): mixed
    {
        return \Svix\Utils::newStdClassIfArrayIsEmpty($this->configPayload());
    }
}

namespace Svix\Models\AzureServiceBusAuthInConfig;

final class Sas extends \Svix\Models\AzureServiceBusAuthInConfig
{
    public function __construct(public readonly \Svix\Models\AzureServiceBusSasAuthIn $sas)
    {
    }

    public function variantName(): string
    {
        return 'sas';
    }

    public function configPayload(): mixed
    {
        return $this->sas;
    }
}
