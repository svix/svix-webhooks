// this file is @generated

import { ManagementAuthenticationApiKey } from "./managementAuthenticationApiKey";
import type { SvixRequestContext } from "../request";

export class ManagementAuthentication {
  public constructor(private readonly requestCtx: SvixRequestContext) {}

  public get apiKey() {
    return new ManagementAuthenticationApiKey(this.requestCtx);
  }
}
