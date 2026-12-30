<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class ApiKeyIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string            $name   the API key's name
     * @param list<string>|null $scopes Limits what the API key can do. Each entry is a `resource:Action` scope, such as `message:Read`. Omit this field or set it to null for unrestricted access.
     */
    private function __construct(
        public readonly string $name,
        public readonly ?array $scopes = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of ApiKeyIn with required fields.
     */
    public static function create(
        string $name,
    ): self {
        return new self(
            name: $name,
            scopes: null,
            setFields: ['name' => true]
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
            'name' => $this->name];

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
            name: \Svix\Utils::deserializeString($data, 'name', true, 'ApiKeyIn'),
            scopes: \Svix\Utils::getValFromJson($data, 'scopes', false, 'ApiKeyIn')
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
