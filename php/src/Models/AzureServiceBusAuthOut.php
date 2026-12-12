<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class AzureServiceBusAuthOut implements \JsonSerializable
{
    private array $setFields = [];

    private function __construct(
        public readonly AzureServiceBusAuthOutConfig $config,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of AzureServiceBusAuthOut with required fields.
     */
    public static function create(
        AzureServiceBusAuthOutConfig $config,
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
            config: AzureServiceBusAuthOutConfig::fromTypeAndConfig(
                \Svix\Utils::deserializeString($data, 'type', true, 'AzureServiceBusAuthOut'),
                \Svix\Utils::getValFromJson($data, 'config', false, 'AzureServiceBusAuthOut') ?? []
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

abstract class AzureServiceBusAuthOutConfig implements \JsonSerializable
{
    abstract public function variantName(): string;

    abstract public function configPayload(): mixed;

    public static function sas(AzureServiceBusSasAuthOut $sas): AzureServiceBusAuthOutConfig\Sas
    {
        return new AzureServiceBusAuthOutConfig\Sas($sas);
    }

    public static function fromTypeAndConfig(string $type, mixed $config): self
    {
        $config ??= [];

        return match ($type) {
            'sas' => self::sas(AzureServiceBusSasAuthOut::fromMixed($config)),
            default => throw new \InvalidArgumentException("Unknown type: {$type}"),
        };
    }

    public function jsonSerialize(): mixed
    {
        return \Svix\Utils::newStdClassIfArrayIsEmpty($this->configPayload());
    }
}

namespace Svix\Models\AzureServiceBusAuthOutConfig;

final class Sas extends \Svix\Models\AzureServiceBusAuthOutConfig
{
    public function __construct(public readonly \Svix\Models\AzureServiceBusSasAuthOut $sas)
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
