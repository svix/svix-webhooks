<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class ApiKeyCensoredOut implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string                  $censoredToken a censored copy of the API key
     * @param string                  $id            the API key's ID
     * @param string|null             $name          the API key's name
     * @param \DateTimeImmutable      $createdAt     when the API key was created
     * @param \DateTimeImmutable|null $expiresAt     When the API key expires. Null means it does not expire.
     * @param list<string>|null       $scopes        The scopes assigned to this API key. Each scope is a `resource:Action` pair, such as `message:Read`. Null means the key is unrestricted.
     */
    private function __construct(
        public readonly string $censoredToken,
        public readonly string $id,
        public readonly \DateTimeImmutable $createdAt,
        public readonly ?string $name = null,
        public readonly ?\DateTimeImmutable $expiresAt = null,
        public readonly ?array $scopes = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of ApiKeyCensoredOut with required fields.
     */
    public static function create(
        string $censoredToken,
        string $id,
        \DateTimeImmutable $createdAt,
    ): self {
        return new self(
            censoredToken: $censoredToken,
            id: $id,
            name: null,
            createdAt: $createdAt,
            expiresAt: null,
            scopes: null,
            setFields: ['censoredToken' => true, 'id' => true, 'createdAt' => true]
        );
    }

    public function withName(?string $name): self
    {
        $setFields = $this->setFields;
        $setFields['name'] = true;

        return new self(
            censoredToken: $this->censoredToken,
            id: $this->id,
            name: $name,
            createdAt: $this->createdAt,
            expiresAt: $this->expiresAt,
            scopes: $this->scopes,
            setFields: $setFields
        );
    }

    public function withExpiresAt(?\DateTimeImmutable $expiresAt): self
    {
        $setFields = $this->setFields;
        $setFields['expiresAt'] = true;

        return new self(
            censoredToken: $this->censoredToken,
            id: $this->id,
            name: $this->name,
            createdAt: $this->createdAt,
            expiresAt: $expiresAt,
            scopes: $this->scopes,
            setFields: $setFields
        );
    }

    public function withScopes(?array $scopes): self
    {
        $setFields = $this->setFields;
        $setFields['scopes'] = true;

        return new self(
            censoredToken: $this->censoredToken,
            id: $this->id,
            name: $this->name,
            createdAt: $this->createdAt,
            expiresAt: $this->expiresAt,
            scopes: $scopes,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'censoredToken' => $this->censoredToken,
            'id' => $this->id,
            'createdAt' => $this->createdAt->format('c')];

        if (isset($this->setFields['name'])) {
            $data['name'] = $this->name;
        }
        if (isset($this->setFields['expiresAt'])) {
            $data['expiresAt'] = $this->expiresAt->format('c');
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
            censoredToken: \Svix\Utils::deserializeString($data, 'censoredToken', true, 'ApiKeyCensoredOut'),
            id: \Svix\Utils::deserializeString($data, 'id', true, 'ApiKeyCensoredOut'),
            name: \Svix\Utils::deserializeString($data, 'name', false, 'ApiKeyCensoredOut'),
            createdAt: \Svix\Utils::deserializeDt($data, 'createdAt', true, 'ApiKeyCensoredOut'),
            expiresAt: \Svix\Utils::deserializeDt($data, 'expiresAt', false, 'ApiKeyCensoredOut'),
            scopes: \Svix\Utils::getValFromJson($data, 'scopes', false, 'ApiKeyCensoredOut')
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
