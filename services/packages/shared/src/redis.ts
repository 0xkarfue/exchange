
/*
    The DB writer needs a Redis connection to consume engine events.
    Function connectRedis() initializes the connection and verifies it with a PING health check.
    Function closeRedis() closes the connection when the service shuts down.
    Redis client is configured to reconnect automatically if the connection drops.
*/

import { RedisClient } from "bun";
import { REDIS_URL } from "./env";

const redis = new RedisClient(REDIS_URL, {
    connectionTimeout: 5_000,
    autoReconnect: true,
    maxRetries: 10,
})

redis.onconnect = () => {
    console.log("[redis] Connected Successfully");
};

redis.onclose = (error) => {
    if (error) {
        console.error("[redis] Connection closed:", error.message);
    } else {
        console.warn("[redis] Connection closed");
    }
}

export async function connectRedis(): Promise<void> {
    try {
        await redis.connect();
        await redis.send("PING", []);
        console.log("[redis] Health check passed");
    } catch (error) {
        console.error("[redis] Initial connection failed:");

        redis.close();

        throw new Error("Failed to initialize Redis connection", {
            cause: error,
        });
    }
}

export function closeRedis(): void {
    console.info("[redis] Closing connection");
    redis.close();
}
