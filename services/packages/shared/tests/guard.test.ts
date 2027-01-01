import { describe, expect, test } from "bun:test";
import { money } from "../src/guard";

describe("money()", () => {
    test("converts number to string", () => {
        expect(money(100)).toBe("100");
    });

    test("accepts digit strings", () => {
        expect(money("12345678901234567890")).toBe("12345678901234567890");
    });

    test("rejects negative numbers", () => {
        expect(() => money(-10)).toThrow();
    });

    test("rejects unsafe numbers", () => {
        expect(() => money(Number.MAX_SAFE_INTEGER + 1)).toThrow();
    });

    test("rejects invalid strings", () => {
        expect(() => money("12.5")).toThrow();
    });
});