
import type { PoolClient } from "pg";
import { pool } from "@exchange/shared";

export interface WriterState {
    lastSeq: number;
    lastStreamId: string;
}

function parseState(row: {
    last_seq: string;
    last_stream_id: string;
} | undefined): WriterState {
    if (!row) {
        throw new Error("db-writer pipeline state not found");
    }

    const lastSeq = Number(row.last_seq);

    if (!Number.isSafeInteger(lastSeq) || lastSeq < 0) {
        throw new Error("Invalid last_seq in pipeline_state");
    }

    return {
        lastSeq,
        lastStreamId: row.last_stream_id
    };
}

export async function loadState(): Promise<WriterState> {
    const result = await pool.query(
        "SELECT last_seq, last_stream_id FROM pipeline_state WHERE name = 'db-writer'"
    );

    return parseState(result.rows[0]);
}

export async function loadStateForUpdate(client: PoolClient): Promise<WriterState> {
    const result = await client.query(
        `SELECT last_seq, last_stream_id
         FROM pipeline_state
         WHERE name = 'db-writer'
         FOR UPDATE`
    );

    return parseState(result.rows[0]);
}

export async function saveState(
    client: PoolClient,
    s: WriterState
): Promise<void> {
    const result = await client.query(
        `UPDATE pipeline_state
         SET last_seq = $1,
             last_stream_id = $2
         WHERE name = 'db-writer'`,
        [s.lastSeq, s.lastStreamId]
    );

    if (result.rowCount !== 1) {
        throw new Error("Failed to update db-writer pipeline state");
    }
}
