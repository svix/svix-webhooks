<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class McpEventsPollUnsubscribeIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param string      $name       the event that the polls were made for
     * @param array|null  $arguments  the filter arguments that the polls were made with
     * @param string|null $subscriber The `subscriber` that the polls were made with. Omit it if the polls
     *                                didn't have one.
     */
    private function __construct(
        public readonly string $name,
        public readonly ?array $arguments = null,
        public readonly ?string $subscriber = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of McpEventsPollUnsubscribeIn with required fields.
     */
    public static function create(
        string $name,
    ): self {
        return new self(
            name: $name,
            arguments: null,
            subscriber: null,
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
            subscriber: $this->subscriber,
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
            subscriber: $subscriber,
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
        if (isset($this->setFields['subscriber'])) {
            $data['subscriber'] = $this->subscriber;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            name: \Svix\Utils::deserializeString($data, 'name', true, 'McpEventsPollUnsubscribeIn'),
            arguments: \Svix\Utils::getValFromJson($data, 'arguments', false, 'McpEventsPollUnsubscribeIn'),
            subscriber: \Svix\Utils::deserializeString($data, 'subscriber', false, 'McpEventsPollUnsubscribeIn')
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
