
/*
    Redis stream entries contain metadata and serialized events as strings.
    Before processing them, the DB writer needs to validate the required fields,
    convert numeric metadata, and check that event sequences are continuous.
    Function parseEntry() converts the raw stream fields into a validated EventsEntry.
*/

import type { SequencedEvent } from "./events";

export interface EventsEntry {
    streamId: string;
    req: string;
    ts: number;
    cmdId: string;
    firstSeq: number;
    lastSeq: number;
    events: SequencedEvent[];
}

export function parseEntry(streamId: string, fields: Record<string, string>): EventsEntry {

    const requiredFields = [
        "req",
        "ts",
        "cmdId",
        "firstSeq",
        "lastSeq",
        "events",
    ];

    for (const field of requiredFields) {
        if (fields[field] === undefined || fields[field] === "") {
            throw new Error(`Missing required field: ${field}`);
        }
    }

    const ts = Number(fields.ts);
    const firstSeq = Number(fields.firstSeq);
    const lastSeq = Number(fields.lastSeq);

    if (
        !Number.isSafeInteger(ts) ||
        !Number.isSafeInteger(firstSeq) ||
        !Number.isSafeInteger(lastSeq)
    ) {
        throw new Error(`Invalid Numeric Data`);
    }

    if (ts < 0 || firstSeq < 0 || firstSeq > lastSeq) {
        throw new Error("Invalid timestamp or sequence range");
    }

    let events: SequencedEvent[];

    try {
        events = JSON.parse(fields.events!) as SequencedEvent[]
    } catch (error) {
        throw new Error("Invalid events JSON");
    }

    if (!Array.isArray(events) || events.length === 0) {
        throw new Error("Events must be a non-empty array");
    }

    for (let i = 0; i < events.length; i++) {
        const event = events[i];

        if (typeof event !== "object" || event === null || !Number.isSafeInteger(event.seq)) {
            throw new Error(`Invalid event at index ${i}`);
        }

        if (i > 0 && event.seq !== events[i - 1]?.seq! + 1) {
            throw new Error(`Event sequence discontinuity at index ${i}`);
        }
    }

    if (
        events[0]?.seq !== firstSeq ||
        events[events.length - 1]?.seq !== lastSeq
    ) {
        throw new Error("Event sequence does not match metadata");
    }

    return {
        streamId,
        req: fields.req!,
        ts,
        cmdId: fields.cmdId!,
        firstSeq,
        lastSeq,
        events
    };

}