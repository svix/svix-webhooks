import { timingSafeEqual } from "node:crypto";

import { Webhook as StdWh, WebhookVerificationError } from "standardwebhooks";
export { WebhookVerificationError } from "standardwebhooks";

export interface WebhookRequiredHeaders {
  "svix-id": string;
  "svix-timestamp": string;
  "svix-signature": string;
}

export interface WebhookUnbrandedRequiredHeaders {
  "webhook-id": string;
  "webhook-timestamp": string;
  "webhook-signature": string;
}

export interface WebhookOptions {
  format?: "raw";
}

export class Webhook {
  private readonly inner: StdWh;

  constructor(secret: string | Uint8Array, options?: WebhookOptions) {
    this.inner = new StdWh(secret, options);
  }

  public verify(
    payload: string | Buffer,
    headers_:
      | WebhookRequiredHeaders
      | WebhookUnbrandedRequiredHeaders
      | Record<string, string>
  ): undefined {
    this.inner.verify(payload, Webhook.standardHeaders(headers_), { jsonParse: false });
  }

  public verifyIgnoringTimestamp(
    payload: string | Buffer,
    headers_:
      | WebhookRequiredHeaders
      | WebhookUnbrandedRequiredHeaders
      | Record<string, string>
  ): undefined {
    const headers = Webhook.standardHeaders(headers_);
    const msgId = headers["webhook-id"];
    const msgSignature = headers["webhook-signature"];
    const msgTimestamp = headers["webhook-timestamp"];
    if (!msgSignature || !msgId || !msgTimestamp) {
      throw new WebhookVerificationError("Missing required headers");
    }
    const timestampSec = Number.parseInt(msgTimestamp, 10);
    if (Number.isNaN(timestampSec)) {
      throw new WebhookVerificationError("Invalid Signature Headers");
    }
    const timestamp = new Date(timestampSec * 1000);
    const encoder = new TextEncoder();
    const expectedSignature = encoder.encode(this.inner.sign(msgId, timestamp, payload));
    const passedSignatures = msgSignature.split(" ");
    if (
      !passedSignatures.some((versionedSignature) =>
        timingSafeEqual(encoder.encode(versionedSignature), expectedSignature)
      )
    ) {
      throw new WebhookVerificationError("No matching signature found");
    }
    return undefined;
  }

  private static standardHeaders(
    headers_:
      | WebhookRequiredHeaders
      | WebhookUnbrandedRequiredHeaders
      | Record<string, string>
  ): Record<string, string> {
    const headers: Record<string, string> = {};
    for (const key of Object.keys(headers_)) {
      headers[key.toLowerCase()] = (headers_ as Record<string, string>)[key];
    }

    headers["webhook-id"] = headers["svix-id"] ?? headers["webhook-id"] ?? "";
    headers["webhook-signature"] =
      headers["svix-signature"] ?? headers["webhook-signature"] ?? "";
    headers["webhook-timestamp"] =
      headers["svix-timestamp"] ?? headers["webhook-timestamp"] ?? "";
    return headers;
  }

  public sign(msgId: string, timestamp: Date, payload: string | Buffer): string {
    return this.inner.sign(msgId, timestamp, payload);
  }
}
