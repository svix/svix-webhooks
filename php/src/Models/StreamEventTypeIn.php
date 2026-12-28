<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class StreamEventTypeIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string            $name              The event type's name
     * @param list<string>|null $featureFlags
     * @param string|null       $featureFlagsQuery Array value filter for feature flags.
     *
     * Mutually exclusive with `feature_flags`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     */
    private function __construct(
        public readonly string $name,
        public readonly ?string $description = null,
        public readonly ?array $featureFlags = null,
        public readonly ?string $featureFlagsQuery = null,
        public readonly ?bool $deprecated = null,
        public readonly ?bool $archived = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of StreamEventTypeIn with required fields.
     */
    public static function create(
        string $name,
    ): self {
        return new self(
            name: $name,
            description: null,
            featureFlags: null,
            featureFlagsQuery: null,
            deprecated: null,
            archived: null,
            setFields: ['name' => true]
        );
    }

    public function withDescription(?string $description): self
    {
        $setFields = $this->setFields;
        $setFields['description'] = true;

        return new self(
            name: $this->name,
            description: $description,
            featureFlags: $this->featureFlags,
            featureFlagsQuery: $this->featureFlagsQuery,
            deprecated: $this->deprecated,
            archived: $this->archived,
            setFields: $setFields
        );
    }

    public function withFeatureFlags(?array $featureFlags): self
    {
        $setFields = $this->setFields;
        $setFields['featureFlags'] = true;

        return new self(
            name: $this->name,
            description: $this->description,
            featureFlags: $featureFlags,
            featureFlagsQuery: $this->featureFlagsQuery,
            deprecated: $this->deprecated,
            archived: $this->archived,
            setFields: $setFields
        );
    }

    public function withFeatureFlagsQuery(?string $featureFlagsQuery): self
    {
        $setFields = $this->setFields;
        $setFields['featureFlagsQuery'] = true;

        return new self(
            name: $this->name,
            description: $this->description,
            featureFlags: $this->featureFlags,
            featureFlagsQuery: $featureFlagsQuery,
            deprecated: $this->deprecated,
            archived: $this->archived,
            setFields: $setFields
        );
    }

    public function withDeprecated(?bool $deprecated): self
    {
        $setFields = $this->setFields;
        $setFields['deprecated'] = true;

        return new self(
            name: $this->name,
            description: $this->description,
            featureFlags: $this->featureFlags,
            featureFlagsQuery: $this->featureFlagsQuery,
            deprecated: $deprecated,
            archived: $this->archived,
            setFields: $setFields
        );
    }

    public function withArchived(?bool $archived): self
    {
        $setFields = $this->setFields;
        $setFields['archived'] = true;

        return new self(
            name: $this->name,
            description: $this->description,
            featureFlags: $this->featureFlags,
            featureFlagsQuery: $this->featureFlagsQuery,
            deprecated: $this->deprecated,
            archived: $archived,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'name' => $this->name];

        if (isset($this->setFields['description'])) {
            $data['description'] = $this->description;
        }
        if (isset($this->setFields['featureFlags'])) {
            $data['featureFlags'] = $this->featureFlags;
        }
        if (isset($this->setFields['featureFlagsQuery'])) {
            $data['featureFlagsQuery'] = $this->featureFlagsQuery;
        }
        if (null !== $this->deprecated) {
            $data['deprecated'] = $this->deprecated;
        }
        if (null !== $this->archived) {
            $data['archived'] = $this->archived;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            name: \Svix\Utils::deserializeString($data, 'name', true, 'StreamEventTypeIn'),
            description: \Svix\Utils::deserializeString($data, 'description', false, 'StreamEventTypeIn'),
            featureFlags: \Svix\Utils::getValFromJson($data, 'featureFlags', false, 'StreamEventTypeIn'),
            featureFlagsQuery: \Svix\Utils::deserializeString($data, 'featureFlagsQuery', false, 'StreamEventTypeIn'),
            deprecated: \Svix\Utils::deserializeBool($data, 'deprecated', false, 'StreamEventTypeIn'),
            archived: \Svix\Utils::deserializeBool($data, 'archived', false, 'StreamEventTypeIn')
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
