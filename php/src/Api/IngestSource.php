<?php

// this file is @generated
declare(strict_types=1);

namespace Svix\Api;

use Svix\Exception\ApiException;
use Svix\Models\RotateTokenIn;
use Svix\Models\RotateTokenOut;
use Svix\Request\SvixHttpClient;

class IngestSource
{
    public function __construct(
        private readonly SvixHttpClient $client,
    ) {
    }

    /**
     * Rotate the Ingest Source's Url Token.
     *
     * This will rotate the ingest source's token, which is used to
     * construct the unique `ingestUrl` for the source. Previous tokens
     * will remain valid for the specified grace period (default 24 hours).
     * At most ten previous tokens can be valid at once, so a rotation with
     * a non-zero grace period is refused while ten are still unexpired.
     *
     * @throws ApiException
     */
    public function rotateToken(
        string $sourceId,
        RotateTokenIn $rotateTokenIn,
        IngestSourceRotateTokenOptions $options = new IngestSourceRotateTokenOptions(),
    ): RotateTokenOut {
        $request = $this->client->newReq('POST', "/ingest/api/v1/source/{$sourceId}/token/rotate");
        $request->setHeaderParam('idempotency-key', $options->idempotencyKey);
        $request->setBody(json_encode($rotateTokenIn));
        $res = $this->client->send($request);

        return RotateTokenOut::fromJson($res);
    }
}
