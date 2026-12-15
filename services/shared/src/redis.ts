import { RedisClient } from "bun";
import { REDIS_URL } from "./env";

const redis = new RedisClient(REDIS_URL, {
    connectionTimeout: 5_000,

    //bun handle reconnection here
    autoReconnect: true,
    maxRetries: 10,
});

redis.onconnect = () => {
    console.info("[redis] Connected successfully");
};

redis.onclose = (error) => {
    if (error) {
        console.error("[redis] Connection closed:", error.message);
    } else {
        console.warn("[redis] Connection closed");
    }
};

export async function connectRedis(): Promise<void> {
    try {
        await redis.connect();

        await redis.send("PING", []);

        console.info("[redis] Health check passed");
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

export { redis };
