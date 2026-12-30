// this file is @generated

export interface ExportEventTypeJsonOut {
  /** The OpenAPI 3.x schema */
  openapiSchema: any;
  /** Was this result truncated due to the limit */
  truncated: boolean;
}

export const ExportEventTypeJsonOutSerializer = {
  _fromJsonObject(object: any): ExportEventTypeJsonOut {
    return {
      openapiSchema: object["openapiSchema"],
      truncated: object["truncated"],
    };
  },

  _toJsonObject(self: ExportEventTypeJsonOut): any {
    return {
      openapiSchema: self.openapiSchema,
      truncated: self.truncated,
    };
  },
};
