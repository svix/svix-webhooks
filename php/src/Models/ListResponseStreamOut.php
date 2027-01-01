<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class ListResponseStreamOut implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param list<StreamOut> $data
     */
    private function __construct(
        public readonly array $data,
        public readonly ?string $iterator,
        public readonly bool $done,
        public readonly ?string $prevIterator = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of ListResponseStreamOut with required fields.
     */
    public static function create(
        array $data,
        ?string $iterator,
        bool $done,
    ): self {
        return new self(
            data: $data,
            iterator: $iterator,
            prevIterator: null,
            done: $done,
            setFields: ['data' => true, 'iterator' => true, 'done' => true]
        );
    }

    public function withPrevIterator(?string $prevIterator): self
    {
        $setFields = $this->setFields;
        $setFields['prevIterator'] = true;

        return new self(
            data: $this->data,
            iterator: $this->iterator,
            prevIterator: $prevIterator,
            done: $this->done,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'data' => $this->data,
            'done' => $this->done];

        if (isset($this->setFields['prevIterator'])) {
            $data['prevIterator'] = $this->prevIterator;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            data: \Svix\Utils::deserializeObjectArray($data, 'data', true, 'ListResponseStreamOut', [StreamOut::class, 'fromMixed']),
            iterator: \Svix\Utils::deserializeString($data, 'iterator', true, 'ListResponseStreamOut', nullable: true),
            prevIterator: \Svix\Utils::deserializeString($data, 'prevIterator', false, 'ListResponseStreamOut'),
            done: \Svix\Utils::deserializeBool($data, 'done', true, 'ListResponseStreamOut')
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
