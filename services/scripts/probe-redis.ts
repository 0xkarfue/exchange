import { redis } from "bun";
import { closeRedis, connectRedis } from "../shared/src/redis";


await connectRedis();

const reply = redis.xread("COUNT", 1, "STREAMS", "events", "0");

console.log(JSON.stringify(reply));

closeRedis();