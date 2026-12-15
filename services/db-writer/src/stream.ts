import { redis, EVENTS_STREAM, parseEntry, type EventsEntry } from "@exchange/shared";


export async function nextEntry(afterId: string): Promise<EventsEntry> {
    const reply = await redis.send("XREAD", [
        "COUNT", "1",
        "BLOCK", "0",
        "STREAM", EVENTS_STREAM,
        afterId
    ]);

    const entry = reply?.[0]?.[1]?.[0];

    if (!entry) {
        throw new Error("No entry returned from Redis");
    }

    const [id, flatFields] = entry;

    if (flatFields.length % 2 !== 0) {
        throw new Error(`Invalid Redis fields for entry ${id}`);
    }

    const fields: Record<string, string> = {};

    for (let i = 0; i < flatFields.length; i += 2) {
        fields[flatFields[i]!] = flatFields[i + 1]!;
    }

    return parseEntry(id, fields);
}
