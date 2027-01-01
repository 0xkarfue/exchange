
/*
    The DB writer uses PostgreSQL to store events and update database records.
    Pool manages reusable database connections instead of creating a new connection for every query.
    Function connectPg() checks the database connection.
    Function withTransaction() executes multiple queries as a single transaction.
    Function closePg() closes the connection pool when the service shuts down.
*/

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
        await client.query("BEGIN");
        const result = await callback(client);
        await client.query("COMMIT");

        return result;
    } catch (error) {
        try {
            await client.query("ROLLBACK");
        } catch (rollbackError) {
            console.error("[pg] Rollback failed:", rollbackError);
        }

        throw error;
    } finally {
        client.release()
    }
}

export async function closePg(): Promise<void> {
    await pool.end();
    console.info("[pg] connection pool closed");
}