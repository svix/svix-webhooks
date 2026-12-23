// this file is @generated

import { ManagementAuthentication } from "./managementAuthentication";
import type { SvixRequestContext } from "../request";

export class Management {
  public constructor(private readonly requestCtx: SvixRequestContext) {}

  public get authentication() {
    return new ManagementAuthentication(this.requestCtx);
  }
}
