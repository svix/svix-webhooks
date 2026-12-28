<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class ExportEventTypeJsonOut implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param array $openapiSchema The OpenAPI 3.x schema
     * @param bool  $truncated     Was this result truncated due to the limit
     */
    private function __construct(
        public readonly array $openapiSchema,
        public readonly bool $truncated,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of ExportEventTypeJsonOut with required fields.
     */
    public static function create(
        array $openapiSchema,
        bool $truncated,
    ): self {
        return new self(
            openapiSchema: $openapiSchema,
            truncated: $truncated,
            setFields: ['openapiSchema' => true, 'truncated' => true]
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'openapiSchema' => $this->openapiSchema,
            'truncated' => $this->truncated];

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            openapiSchema: \Svix\Utils::getValFromJson($data, 'openapiSchema', true, 'ExportEventTypeJsonOut'),
            truncated: \Svix\Utils::deserializeBool($data, 'truncated', true, 'ExportEventTypeJsonOut')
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
