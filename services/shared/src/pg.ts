import { Pool, type PoolClient } from "pg";
import { DATABASE_URL } from "./env";

export const pool = new Pool({
    connectionString: DATABASE_URL,
});

export async function connectPg(): Promise<void> {
    await pool.query("SELECT 1");
    console.info("[pg] connected");
}

export async function withTransaction<T>(callback: (client: PoolClient) => Promise<T>): Promise<T> {
    const client = await pool.connect();

    try {
        await client.query('BEGIN');

        const result = await callback(client);

        await client.query('COMMIT');

        return result;
    } catch (error) {
        await client.query('ROLLBACK');
        throw error;
    } finally {
        client.release();
    }
}

