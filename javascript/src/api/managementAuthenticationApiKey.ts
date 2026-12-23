// this file is @generated

import {
  type ApiKeyCensoredOut,
  ApiKeyCensoredOutSerializer,
} from "../models/apiKeyCensoredOut";
import { type ApiKeyExpireIn, ApiKeyExpireInSerializer } from "../models/apiKeyExpireIn";
import { type ApiKeyIn, ApiKeyInSerializer } from "../models/apiKeyIn";
import { type ApiKeyOut, ApiKeyOutSerializer } from "../models/apiKeyOut";
import { type ApiKeyPatch, ApiKeyPatchSerializer } from "../models/apiKeyPatch";
import { type ApiKeyUpdate, ApiKeyUpdateSerializer } from "../models/apiKeyUpdate";
import {
  type ListResponseApiKeyCensoredOut,
  ListResponseApiKeyCensoredOutSerializer,
} from "../models/listResponseApiKeyCensoredOut";
import type { Ordering } from "../models/ordering";
import { HttpMethod, SvixRequest, type SvixRequestContext } from "../request";

export interface ManagementAuthenticationApiKeyExpireOptions {
  idempotencyKey?: string;
}

export interface ManagementAuthenticationApiKeyListOptions {
  /** Limit the number of returned items */
  limit?: number;
  /** The iterator returned from a prior invocation */
  iterator?: string | null;
  /** The sorting order of the returned items */
  order?: Ordering;
}

export interface ManagementAuthenticationApiKeyCreateOptions {
  idempotencyKey?: string;
}

export class ManagementAuthenticationApiKey {
  public constructor(private readonly requestCtx: SvixRequestContext) {}

  /** Expire the selected API key. */
  public async expire(
    envId: string,
    keyId: string,
    apiKeyExpireIn: ApiKeyExpireIn = {},
    options?: ManagementAuthenticationApiKeyExpireOptions
  ): Promise<void> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/management/authentication/{env_id}/api-key/{key_id}/expire"
    );

    request.setPathParam("env_id", envId);
    request.setPathParam("key_id", keyId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(ApiKeyExpireInSerializer._toJsonObject(apiKeyExpireIn));

    return await request.sendNoResponseBody(this.requestCtx);
  }

  /** Get an API key. */
  public async get(envId: string, keyId: string): Promise<ApiKeyCensoredOut> {
    const request = new SvixRequest(
      HttpMethod.GET,
      "/api/v1/management/authentication/{env_id}/api-key/{key_id}"
    );

    request.setPathParam("env_id", envId);
    request.setPathParam("key_id", keyId);

    return await request.send(
      this.requestCtx,
      ApiKeyCensoredOutSerializer._fromJsonObject
    );
  }

  /** Update an API key. */
  public async update(
    envId: string,
    keyId: string,
    apiKeyUpdate: ApiKeyUpdate
  ): Promise<ApiKeyCensoredOut> {
    const request = new SvixRequest(
      HttpMethod.PUT,
      "/api/v1/management/authentication/{env_id}/api-key/{key_id}"
    );

    request.setPathParam("env_id", envId);
    request.setPathParam("key_id", keyId);
    request.setBody(ApiKeyUpdateSerializer._toJsonObject(apiKeyUpdate));

    return await request.send(
      this.requestCtx,
      ApiKeyCensoredOutSerializer._fromJsonObject
    );
  }

  /** Patch an API key. */
  public async patch(
    envId: string,
    keyId: string,
    apiKeyPatch: ApiKeyPatch
  ): Promise<ApiKeyCensoredOut> {
    const request = new SvixRequest(
      HttpMethod.PATCH,
      "/api/v1/management/authentication/{env_id}/api-key/{key_id}"
    );

    request.setPathParam("env_id", envId);
    request.setPathParam("key_id", keyId);
    request.setBody(ApiKeyPatchSerializer._toJsonObject(apiKeyPatch));

    return await request.send(
      this.requestCtx,
      ApiKeyCensoredOutSerializer._fromJsonObject
    );
  }

  /** List all API keys. */
  public async list(
    envId: string,
    options?: ManagementAuthenticationApiKeyListOptions
  ): Promise<ListResponseApiKeyCensoredOut> {
    const request = new SvixRequest(
      HttpMethod.GET,
      "/api/v1/management/authentication/{env_id}/api-key"
    );

    request.setPathParam("env_id", envId);
    request.setQueryParams({
      limit: options?.limit,
      iterator: options?.iterator,
      order: options?.order,
    });

    return await request.send(
      this.requestCtx,
      ListResponseApiKeyCensoredOutSerializer._fromJsonObject
    );
  }

  /** Create a new API key. */
  public async create(
    envId: string,
    apiKeyIn: ApiKeyIn,
    options?: ManagementAuthenticationApiKeyCreateOptions
  ): Promise<ApiKeyOut> {
    const request = new SvixRequest(
      HttpMethod.POST,
      "/api/v1/management/authentication/{env_id}/api-key"
    );

    request.setPathParam("env_id", envId);
    request.setHeaderParam("idempotency-key", options?.idempotencyKey);
    request.setBody(ApiKeyInSerializer._toJsonObject(apiKeyIn));

    return await request.send(this.requestCtx, ApiKeyOutSerializer._fromJsonObject);
  }
}
