// turn amounts value to string 

export function money(value: unknown, field: string): string {
   if (typeof value === "number") {
        if (!Number.isSafeInteger(value) || value < 0) {
            throw new Error(`Invalid money value for field "${field}": ${value}`);
        }

        return String(value);
    }

    if (typeof value === "string") {
        if (!/^\d+$/.test(value)) {
            throw new Error(`Invalid money value for field "${field}": ${value}`);
        }

        return value;
    }

    throw new Error(`Invalid money value for field "${field}": expected a number or digit string`);
}