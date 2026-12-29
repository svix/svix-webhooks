<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class ApiKeyExpireIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param int|null $expiry How many seconds until the API key is expired. Set to 0 to expire it immediately.
     */
    private function __construct(
        public readonly ?int $expiry = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of ApiKeyExpireIn with required fields.
     */
    public static function create(
    ): self {
        return new self(
            expiry: null,
            setFields: []
        );
    }

    public function withExpiry(?int $expiry): self
    {
        $setFields = $this->setFields;
        $setFields['expiry'] = true;

        return new self(
            expiry: $expiry,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
        ];

        if (null !== $this->expiry) {
            $data['expiry'] = $this->expiry;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            expiry: \Svix\Utils::deserializeInt($data, 'expiry', false, 'ApiKeyExpireIn')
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
