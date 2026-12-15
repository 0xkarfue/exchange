
import { config } from "dotenv";
import { resolve } from "node:path";

config({
  path: resolve(import.meta.dir, "../../../infra/.env"),
});

export const REDIS_URL = process.env.REDIS_URL!;

export const DATABASE_URL = process.env.DATABASE_URL!;

export const EVENTS_STREAM = process.env.EVENTS_STREAM!;
