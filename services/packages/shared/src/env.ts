import z from "zod";

const envSchema = z.object({
    REDIS_URL: z.string().url(),
    DATABASE_URL: z.string().url(),
    EVENTS_STREAM: z.string()
});

// type Env = z.infer<typeof envSchema>;

const result = envSchema.safeParse(Bun.env);

if (!result.success) {
    throw new Error(z.prettifyError(result.error));
}

export const {
    REDIS_URL,
    DATABASE_URL,
    EVENTS_STREAM
} = result.data;
