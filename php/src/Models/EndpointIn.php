<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class EndpointIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param int|null $throttleRate Maximum messages per second to send to this endpoint.
     *
     * Outgoing messages will be throttled to this rate.
     * @param string|null       $uid        optional unique identifier for the endpoint
     * @param list<string>|null $eventTypes
     * @param list<string>|null $channels   List of message channels this endpoint listens to (omit for all).
     *
     * Mutually exclusive with `channels_query`.
     * @param string|null $channelsQuery Array value filter for message channels this endpoint listens to.
     *
     * Mutually exclusive with `channels`. See [docs] for the filter syntax.
     *
     * [docs]: https://docs.svix.com/array-value-filters
     * @param string|null $secret The endpoint's verification secret.
     *
     * Format: `base64` encoded random bytes optionally prefixed with `whsec_`.
     * It is recommended to not set this and let the server generate the secret.
     * @param array<string, string>|null $metadata
     * @param array<string, string>|null $headers
     */
    private function __construct(
        public readonly string $url,
        public readonly ?string $description = null,
        public readonly ?int $throttleRate = null,
        public readonly ?string $uid = null,
        public readonly ?bool $disabled = null,
        public readonly ?array $eventTypes = null,
        public readonly ?array $channels = null,
        public readonly ?string $channelsQuery = null,
        public readonly ?string $secret = null,
        public readonly ?array $metadata = null,
        public readonly ?array $headers = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of EndpointIn with required fields.
     */
    public static function create(
        string $url,
    ): self {
        return new self(
            url: $url,
            description: null,
            throttleRate: null,
            uid: null,
            disabled: null,
            eventTypes: null,
            channels: null,
            channelsQuery: null,
            secret: null,
            metadata: null,
            headers: null,
            setFields: ['url' => true]
        );
    }

    public function withDescription(?string $description): self
    {
        $setFields = $this->setFields;
        $setFields['description'] = true;

        return new self(
            url: $this->url,
            description: $description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withThrottleRate(?int $throttleRate): self
    {
        $setFields = $this->setFields;
        $setFields['throttleRate'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withUid(?string $uid): self
    {
        $setFields = $this->setFields;
        $setFields['uid'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withDisabled(?bool $disabled): self
    {
        $setFields = $this->setFields;
        $setFields['disabled'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withEventTypes(?array $eventTypes): self
    {
        $setFields = $this->setFields;
        $setFields['eventTypes'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withChannels(?array $channels): self
    {
        $setFields = $this->setFields;
        $setFields['channels'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withChannelsQuery(?string $channelsQuery): self
    {
        $setFields = $this->setFields;
        $setFields['channelsQuery'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withSecret(?string $secret): self
    {
        $setFields = $this->setFields;
        $setFields['secret'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $secret,
            metadata: $this->metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withMetadata(?array $metadata): self
    {
        $setFields = $this->setFields;
        $setFields['metadata'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $metadata,
            headers: $this->headers,
            setFields: $setFields
        );
    }

    public function withHeaders(?array $headers): self
    {
        $setFields = $this->setFields;
        $setFields['headers'] = true;

        return new self(
            url: $this->url,
            description: $this->description,
            throttleRate: $this->throttleRate,
            uid: $this->uid,
            disabled: $this->disabled,
            eventTypes: $this->eventTypes,
            channels: $this->channels,
            channelsQuery: $this->channelsQuery,
            secret: $this->secret,
            metadata: $this->metadata,
            headers: $headers,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'url' => $this->url];

        if (null !== $this->description) {
            $data['description'] = $this->description;
        }
        if (isset($this->setFields['throttleRate'])) {
            $data['throttleRate'] = $this->throttleRate;
        }
        if (isset($this->setFields['uid'])) {
            $data['uid'] = $this->uid;
        }
        if (null !== $this->disabled) {
            $data['disabled'] = $this->disabled;
        }
        if (isset($this->setFields['eventTypes'])) {
            $data['eventTypes'] = $this->eventTypes;
        }
        if (isset($this->setFields['channels'])) {
            $data['channels'] = $this->channels;
        }
        if (isset($this->setFields['channelsQuery'])) {
            $data['channelsQuery'] = $this->channelsQuery;
        }
        if (isset($this->setFields['secret'])) {
            $data['secret'] = $this->secret;
        }
        if (null !== $this->metadata) {
            $data['metadata'] = $this->metadata;
        }
        if (isset($this->setFields['headers'])) {
            $data['headers'] = $this->headers;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            url: \Svix\Utils::getValFromJson($data, 'url', true, 'EndpointIn'),
            description: \Svix\Utils::deserializeString($data, 'description', false, 'EndpointIn'),
            throttleRate: \Svix\Utils::deserializeInt($data, 'throttleRate', false, 'EndpointIn'),
            uid: \Svix\Utils::deserializeString($data, 'uid', false, 'EndpointIn'),
            disabled: \Svix\Utils::deserializeBool($data, 'disabled', false, 'EndpointIn'),
            eventTypes: \Svix\Utils::getValFromJson($data, 'eventTypes', false, 'EndpointIn'),
            channels: \Svix\Utils::getValFromJson($data, 'channels', false, 'EndpointIn'),
            channelsQuery: \Svix\Utils::deserializeString($data, 'channelsQuery', false, 'EndpointIn'),
            secret: \Svix\Utils::deserializeString($data, 'secret', false, 'EndpointIn'),
            metadata: \Svix\Utils::getValFromJson($data, 'metadata', false, 'EndpointIn'),
            headers: \Svix\Utils::getValFromJson($data, 'headers', false, 'EndpointIn')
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
