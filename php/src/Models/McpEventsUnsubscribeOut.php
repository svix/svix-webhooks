<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

class McpEventsUnsubscribeOut implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param bool|null $terminatedDelivered Whether the subscriber acknowledged the `terminated` envelope with a
     *                                       2xx response. Always `false` if `terminate` wasn't set or the
     *                                       subscription doesn't exist.
     */
    private function __construct(
        public readonly ?bool $terminatedDelivered = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of McpEventsUnsubscribeOut with required fields.
     */
    public static function create(
    ): self {
        return new self(
            terminatedDelivered: null,
            setFields: []
        );
    }

    public function withTerminatedDelivered(?bool $terminatedDelivered): self
    {
        $setFields = $this->setFields;
        $setFields['terminatedDelivered'] = true;

        return new self(
            terminatedDelivered: $terminatedDelivered,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
        ];

        if (isset($this->setFields['terminatedDelivered'])) {
            $data['terminatedDelivered'] = $this->terminatedDelivered;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            terminatedDelivered: \Svix\Utils::deserializeBool($data, 'terminatedDelivered', false, 'McpEventsUnsubscribeOut')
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
