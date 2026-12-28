<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

/** An event, in the format of an MCP Events `EventOccurrence`. */
class McpEventOccurrenceOut implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string $eventId the `eventId` of the message, or the message's ID if it has none
     * @param string $name    The event type's name
     * @param array  $data    the payload of the message
     */
    private function __construct(
        public readonly string $eventId,
        public readonly string $name,
        public readonly \DateTimeImmutable $timestamp,
        public readonly array $data,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of McpEventOccurrenceOut with required fields.
     */
    public static function create(
        string $eventId,
        string $name,
        \DateTimeImmutable $timestamp,
        array $data,
    ): self {
        return new self(
            eventId: $eventId,
            name: $name,
            timestamp: $timestamp,
            data: $data,
            setFields: ['eventId' => true, 'name' => true, 'timestamp' => true, 'data' => true]
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'eventId' => $this->eventId,
            'name' => $this->name,
            'timestamp' => $this->timestamp->format('c'),
            'data' => $this->data];

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            eventId: \Svix\Utils::deserializeString($data, 'eventId', true, 'McpEventOccurrenceOut'),
            name: \Svix\Utils::deserializeString($data, 'name', true, 'McpEventOccurrenceOut'),
            timestamp: \Svix\Utils::deserializeDt($data, 'timestamp', true, 'McpEventOccurrenceOut'),
            data: \Svix\Utils::getValFromJson($data, 'data', true, 'McpEventOccurrenceOut')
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
