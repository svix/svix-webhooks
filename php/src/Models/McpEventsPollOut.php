<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class McpEventsPollOut implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string                      $id         the subscription's ID, which is also the UID of its polling endpoint
     * @param list<McpEventOccurrenceOut> $events
     * @param string                      $cursor     Send this as `cursor` in the next poll. It can be different from the
     *                                                request's cursor, also if the response has no events.
     * @param bool                        $truncated  Whether Svix skipped events after the request's cursor. The causes are:
     *                                                `maxAgeMs`, an expired or deleted subscription, an event whose payload
     *                                                was deleted, or events that Svix no longer keeps. If Svix can't know
     *                                                whether it skipped events, this is also `true`.
     * @param bool                        $hasMore    Whether more events are available now. If `true`, poll again at once.
     * @param int                         $nextPollMs how long to wait before the next poll, in milliseconds, if `hasMore`
     *                                                is `false`
     */
    private function __construct(
        public readonly string $id,
        public readonly array $events,
        public readonly string $cursor,
        public readonly bool $truncated,
        public readonly bool $hasMore,
        public readonly int $nextPollMs,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of McpEventsPollOut with required fields.
     */
    public static function create(
        string $id,
        array $events,
        string $cursor,
        bool $truncated,
        bool $hasMore,
        int $nextPollMs,
    ): self {
        return new self(
            id: $id,
            events: $events,
            cursor: $cursor,
            truncated: $truncated,
            hasMore: $hasMore,
            nextPollMs: $nextPollMs,
            setFields: ['id' => true, 'events' => true, 'cursor' => true, 'truncated' => true, 'hasMore' => true, 'nextPollMs' => true]
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'id' => $this->id,
            'events' => $this->events,
            'cursor' => $this->cursor,
            'truncated' => $this->truncated,
            'hasMore' => $this->hasMore,
            'nextPollMs' => $this->nextPollMs];

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            id: \Svix\Utils::deserializeString($data, 'id', true, 'McpEventsPollOut'),
            events: \Svix\Utils::deserializeObjectArray($data, 'events', true, 'McpEventsPollOut', [McpEventOccurrenceOut::class, 'fromMixed']),
            cursor: \Svix\Utils::deserializeString($data, 'cursor', true, 'McpEventsPollOut'),
            truncated: \Svix\Utils::deserializeBool($data, 'truncated', true, 'McpEventsPollOut'),
            hasMore: \Svix\Utils::deserializeBool($data, 'hasMore', true, 'McpEventsPollOut'),
            nextPollMs: \Svix\Utils::deserializeInt($data, 'nextPollMs', true, 'McpEventsPollOut')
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
