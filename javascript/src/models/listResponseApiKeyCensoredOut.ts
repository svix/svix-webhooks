// this file is @generated
import { type ApiKeyCensoredOut, ApiKeyCensoredOutSerializer } from "./apiKeyCensoredOut";

export interface ListResponseApiKeyCensoredOut {
  data: ApiKeyCensoredOut[];
  iterator: string | null;
  prevIterator?: string | null;
  done: boolean;
}

export const ListResponseApiKeyCensoredOutSerializer = {
  _fromJsonObject(object: any): ListResponseApiKeyCensoredOut {
    return {
      data: object["data"].map((item: ApiKeyCensoredOut) =>
        ApiKeyCensoredOutSerializer._fromJsonObject(item)
      ),
      iterator: object["iterator"],
      prevIterator: object["prevIterator"],
      done: object["done"],
    };
  },

  _toJsonObject(self: ListResponseApiKeyCensoredOut): any {
    return {
      data: self.data.map((item) => ApiKeyCensoredOutSerializer._toJsonObject(item)),
      iterator: self.iterator,
      prevIterator: self.prevIterator,
      done: self.done,
    };
  },
};
