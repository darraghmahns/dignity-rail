import { z } from "zod";

export const appEnvSchema = z.object({
  NODE_ENV: z
    .enum(["development", "test", "production"])
    .default("development"),
  NEXT_PUBLIC_APP_ENV: z.string().default("local"),
  SOLANA_CLUSTER: z.enum(["localnet", "devnet", "mainnet-beta"]).default("devnet"),
  SOLANA_RPC_URL: z.string().url().optional(),
  DATABASE_URL: z.string().optional(),
  REDIS_URL: z.string().optional()
});

export type AppEnv = z.infer<typeof appEnvSchema>;

export function parseAppEnv(values: Record<string, string | undefined>): AppEnv {
  return appEnvSchema.parse(values);
}

