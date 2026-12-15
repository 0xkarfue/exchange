import { readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pool, withTransaction } from "../shared/src/pg";

const SQL_DIR = resolve(import.meta.dir, "../../infra/sql");

try {
    await pool.query(`CREATE TABLE IF NOT EXISTS schema_migrations (
            name TEXT PRIMARY KEY,
            applied_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )`);


    const files = (await readdir(SQL_DIR)).filter((file) => file.endsWith('.sql')).sort();

    const setOfFiles = new Set<string>();

    const result = await pool.query(
        "SELECT name FROM schema_migrations"
    );

    for (const row of result.rows) {
        setOfFiles.add(row.name);
    }

    for (const file of files) {
        if (setOfFiles.has(file)) {
            continue;
        }
        const sql = await readFile(resolve(SQL_DIR, file), 'utf-8');
        await withTransaction(async (client) => {
            await client.query(sql);
            await client.query(
                "INSERT INTO schema_migrations (name) VALUES ($1)",
                [file]
            );
        })
        console.log("[migrate] applied:", file);
    }
} catch (error) {
    console.error("[migrate] failed:", error);
    process.exitCode = 1;
} finally {
    await pool.end();
}

