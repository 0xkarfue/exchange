/* 
    The Rust matching engine represents amounts as u128, which exceeds JS MAX_SAFE_INTEGER (2^53 - 1).
    Passing numbers directly risks silent precision loss.
    Funtion money() converts non-negative numbers to string.
*/

export function money(value: unknown): string {
    if (typeof value === "number") {
        if (!Number.isSafeInteger(value) || value < 0) {
            throw new Error(`Invalid money value.`)
        }
        return String(value);
    }

    if (typeof value === "string") {
        if (!/^\d+$/.test(value)) {
            throw new Error(`Invalid money value: ${value}`);
        }

        return value;
    }

    throw new Error(`Invalid money value: expected a number or digit string`);
}