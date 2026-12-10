<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Models;

/** A JSON-RPC error, as sent in MCP Events' `terminated` envelope. */
class McpEventsErrorIn implements \JsonSerializable
{
    private array $setFields = [];

    /**
     * @param int        $code    The error's code, e.g. `-32024` (`Forbidden`) when the subscriber's
     *                            access was revoked.
     * @param string     $message The error's message, e.g. `Forbidden`.
     * @param array|null $data    More information about the error, e.g.
     *                            `{"reason": "Access revoked"}`. Its JSON serialization must not be
     *                            larger than 4096 bytes.
     */
    private function __construct(
        public readonly int $code,
        public readonly string $message,
        public readonly ?array $data = null,
        array $setFields = [],
    ) {
        $this->setFields = $setFields;
    }

    /**
     * Create an instance of McpEventsErrorIn with required fields.
     */
    public static function create(
        int $code,
        string $message,
    ): self {
        return new self(
            code: $code,
            message: $message,
            data: null,
            setFields: ['code' => true, 'message' => true]
        );
    }

    public function withData(?array $data): self
    {
        $setFields = $this->setFields;
        $setFields['data'] = true;

        return new self(
            code: $this->code,
            message: $this->message,
            data: $data,
            setFields: $setFields
        );
    }

    public function jsonSerialize(): mixed
    {
        $data = [
            'code' => $this->code,
            'message' => $this->message];

        if (isset($this->setFields['data'])) {
            $data['data'] = $this->data;
        }

        return \Svix\Utils::newStdClassIfArrayIsEmpty($data);
    }

    /**
     * Create an instance from a mixed obj.
     */
    public static function fromMixed(mixed $data): self
    {
        return new self(
            code: \Svix\Utils::deserializeInt($data, 'code', true, 'McpEventsErrorIn'),
            message: \Svix\Utils::deserializeString($data, 'message', true, 'McpEventsErrorIn'),
            data: \Svix\Utils::getValFromJson($data, 'data', false, 'McpEventsErrorIn')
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
