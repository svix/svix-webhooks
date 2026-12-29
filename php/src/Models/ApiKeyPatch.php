<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class ApiKeyPatch implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string|null       $name   The API key's name. Omit to leave the current name unchanged.
     * @param list<string>|null $scopes Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Set to null to make the key unrestricted. Omit to leave the current scopes unchanged.
     */
    private function __construct(
        public readonly ?string $name = null,
        public readonly ?array $scopes = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of ApiKeyPatch with required fields.
     */
    public static function create(
    ): self {
        return new self(
            name: null,
            scopes: null,
            setFields: []
        );
    }

    public function withName(?string $name): self
    {
        $setFields = $this->setFields;
        $setFields['name'] = true;

        return new self(
            name: $name,
            scopes: $this->scopes,
            setFields: $setFields
        );
    }

    public function withScopes(?array $scopes): self
    {
        $setFields = $this->setFields;
        $setFields['scopes'] = true;

        return new self(
            name: $this->name,
            scopes: $scopes,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
        ];

        if (isset($this->setFields['name'])) {
            $data['name'] = $this->name;
        }
        if (isset($this->setFields['scopes'])) {
            $data['scopes'] = $this->scopes;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            name: \Svix\Utils::deserializeString($data, 'name', false, 'ApiKeyPatch'),
            scopes: \Svix\Utils::getValFromJson($data, 'scopes', false, 'ApiKeyPatch')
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
