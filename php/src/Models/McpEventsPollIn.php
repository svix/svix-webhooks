<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class McpEventsPollIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string     $name      The event to poll. It must be an existing event type.
     * @param array|null $arguments The filter arguments of the `events/poll` request, as described by the
     *                              event's `inputSchema`. Together with `name` and `subscriber` they
     *                              identify the subscription.
     *
     * They're stored in the polling endpoint's `mcpEventArguments` metadata,
     * but aren't used to filter messages; use `channels` for that.
     * @param string|null $cursor The `cursor` of the previous poll's response. Omit it or set it to
     *                            `null` on the first poll.
     *
     * Without a cursor, the poll returns no events. The cursor of its response
     * starts with the next event. Send the cursor of each response in the next poll.
     * If a response is lost, poll again with the previous cursor to get the
     * same events.
     *
     * If Svix didn't return the cursor for this subscription, the poll starts
     * with the next event and sets `truncated` in the response. Such a cursor
     * is, for example, a cursor of a deleted subscription.
     * @param int|null    $maxAgeMs   Only return events that are at most this old, in milliseconds. The age
     *                                of a scheduled message starts at its `deliverAt`. This has no effect
     *                                without a cursor.
     * @param int|null    $maxEvents  The maximum number of events to return. The default is 50.
     * @param string|null $subscriber Identifies the subscriber, for example the principal of the MCP client.
     *                                Subscribers that poll the same event with the same arguments each get
     *                                all events.
     * @param int|null    $ttlMs      How long the subscription lasts after the last poll, in milliseconds.
     *                                Omit for the default of 7 days, or set to `null` for a subscription that
     *                                never expires. Svix doesn't keep events for a subscription that
     *                                expired.
     *
     * A poll never makes the lifetime of a subscription shorter. If polls send
     * different values, the subscription lasts until the latest expiry. After
     * a poll sends `null`, only an unsubscribe ends the subscription.
     * @param list<string>|null $channels Only return messages with one of these channels, for example ones
     *                                    derived from `arguments`. Omit to return all messages of the event
     *                                    type.
     *
     * The channels of a subscription can't change. Each poll of a
     * subscription must send the channels of its first poll.
     */
    private function __construct(
        public readonly string $name,
        public readonly ?array $arguments = null,
        public readonly ?string $cursor = null,
        public readonly ?int $maxAgeMs = null,
        public readonly ?int $maxEvents = null,
        public readonly ?string $subscriber = null,
        public readonly ?int $ttlMs = null,
        public readonly ?array $channels = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of McpEventsPollIn with required fields.
     */
    public static function create(
        string $name,
    ): self {
        return new self(
            name: $name,
            arguments: null,
            cursor: null,
            maxAgeMs: null,
            maxEvents: null,
            subscriber: null,
            ttlMs: null,
            channels: null,
            setFields: ['name' => true]
        );
    }

    public function withArguments(?array $arguments): self
    {
        $setFields = $this->setFields;
        $setFields['arguments'] = true;

        return new self(
            name: $this->name,
            arguments: $arguments,
            cursor: $this->cursor,
            maxAgeMs: $this->maxAgeMs,
            maxEvents: $this->maxEvents,
            subscriber: $this->subscriber,
            ttlMs: $this->ttlMs,
            channels: $this->channels,
            setFields: $setFields
        );
    }

    public function withCursor(?string $cursor): self
    {
        $setFields = $this->setFields;
        $setFields['cursor'] = true;

        return new self(
            name: $this->name,
            arguments: $this->arguments,
            cursor: $cursor,
            maxAgeMs: $this->maxAgeMs,
            maxEvents: $this->maxEvents,
            subscriber: $this->subscriber,
            ttlMs: $this->ttlMs,
            channels: $this->channels,
            setFields: $setFields
        );
    }

    public function withMaxAgeMs(?int $maxAgeMs): self
    {
        $setFields = $this->setFields;
        $setFields['maxAgeMs'] = true;

        return new self(
            name: $this->name,
            arguments: $this->arguments,
            cursor: $this->cursor,
            maxAgeMs: $maxAgeMs,
            maxEvents: $this->maxEvents,
            subscriber: $this->subscriber,
            ttlMs: $this->ttlMs,
            channels: $this->channels,
            setFields: $setFields
        );
    }

    public function withMaxEvents(?int $maxEvents): self
    {
        $setFields = $this->setFields;
        $setFields['maxEvents'] = true;

        return new self(
            name: $this->name,
            arguments: $this->arguments,
            cursor: $this->cursor,
            maxAgeMs: $this->maxAgeMs,
            maxEvents: $maxEvents,
            subscriber: $this->subscriber,
            ttlMs: $this->ttlMs,
            channels: $this->channels,
            setFields: $setFields
        );
    }

    public function withSubscriber(?string $subscriber): self
    {
        $setFields = $this->setFields;
        $setFields['subscriber'] = true;

        return new self(
            name: $this->name,
            arguments: $this->arguments,
            cursor: $this->cursor,
            maxAgeMs: $this->maxAgeMs,
            maxEvents: $this->maxEvents,
            subscriber: $subscriber,
            ttlMs: $this->ttlMs,
            channels: $this->channels,
            setFields: $setFields
        );
    }

    public function withTtlMs(?int $ttlMs): self
    {
        $setFields = $this->setFields;
        $setFields['ttlMs'] = true;

        return new self(
            name: $this->name,
            arguments: $this->arguments,
            cursor: $this->cursor,
            maxAgeMs: $this->maxAgeMs,
            maxEvents: $this->maxEvents,
            subscriber: $this->subscriber,
            ttlMs: $ttlMs,
            channels: $this->channels,
            setFields: $setFields
        );
    }

    public function withChannels(?array $channels): self
    {
        $setFields = $this->setFields;
        $setFields['channels'] = true;

        return new self(
            name: $this->name,
            arguments: $this->arguments,
            cursor: $this->cursor,
            maxAgeMs: $this->maxAgeMs,
            maxEvents: $this->maxEvents,
            subscriber: $this->subscriber,
            ttlMs: $this->ttlMs,
            channels: $channels,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'name' => $this->name];

        if (null !== $this->arguments) {
            $data['arguments'] = $this->arguments;
        }
        if (isset($this->setFields['cursor'])) {
            $data['cursor'] = $this->cursor;
        }
        if (isset($this->setFields['maxAgeMs'])) {
            $data['maxAgeMs'] = $this->maxAgeMs;
        }
        if (isset($this->setFields['maxEvents'])) {
            $data['maxEvents'] = $this->maxEvents;
        }
        if (isset($this->setFields['subscriber'])) {
            $data['subscriber'] = $this->subscriber;
        }
        if (isset($this->setFields['ttlMs'])) {
            $data['ttlMs'] = $this->ttlMs;
        }
        if (isset($this->setFields['channels'])) {
            $data['channels'] = $this->channels;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            name: \Svix\Utils::deserializeString($data, 'name', true, 'McpEventsPollIn'),
            arguments: \Svix\Utils::getValFromJson($data, 'arguments', false, 'McpEventsPollIn'),
            cursor: \Svix\Utils::deserializeString($data, 'cursor', false, 'McpEventsPollIn'),
            maxAgeMs: \Svix\Utils::deserializeInt($data, 'maxAgeMs', false, 'McpEventsPollIn'),
            maxEvents: \Svix\Utils::deserializeInt($data, 'maxEvents', false, 'McpEventsPollIn'),
            subscriber: \Svix\Utils::deserializeString($data, 'subscriber', false, 'McpEventsPollIn'),
            ttlMs: \Svix\Utils::deserializeInt($data, 'ttlMs', false, 'McpEventsPollIn'),
            channels: \Svix\Utils::getValFromJson($data, 'channels', false, 'McpEventsPollIn')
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
