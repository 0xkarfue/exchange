import { describe, expect, test } from "bun:test";
import { parseEntry } from "../src/entry";

const fields = {
    req: "req-1",
    ts: "1000",
    cmdId: "cmd-1",
    firstSeq: "1",
    lastSeq: "2",
    events: JSON.stringify([
        { seq: 1, event: {} },
        { seq: 2, event: {} },
    ]),
};

describe("parseEntry()", () => {
    test("parses a valid entry", () => {
        const result = parseEntry("1-0", fields);

        expect(result.events.length).toBe(2);
        expect(result.firstSeq).toBe(1);
    });

    test("rejects missing fields", () => {
        expect(() => parseEntry("1-0", {
            ...fields,
            req: "",
        })).toThrow();
    });

    test("rejects invalid JSON", () => {
        expect(() => parseEntry("1-0", {
            ...fields,
            events: "invalid",
        })).toThrow();
    });

    test("rejects discontinuous sequences", () => {
        expect(() => parseEntry("1-0", {
            ...fields,
            events: JSON.stringify([
                { seq: 1, event: {} },
                { seq: 3, event: {} },
            ]),
        })).toThrow();
    });
});