import type { SequencedEvent } from "./events";
import { money } from "./guard";

export interface EventsEntry {
  streamId: string;
  req: string;
  ts: number;
  cmdId: string;
  firstSeq: number;
  lastSeq: number;
  events: SequencedEvent[];
}

const MONEY_FIELDS = new Set(["amount", "price", "qty", "remaining"]);

export function parseEntry(streamId: string, fields: Record<string, string>): EventsEntry {
  const ts = Number(fields.ts);
  const firstSeq = Number(fields.firstSeq);
  const lastSeq = Number(fields.lastSeq);

  const events = JSON.parse(fields.evs_json!);
  let payload;
  for (const event of events) {
    payload = event.payload;
  }

  throw new Error("err");
}