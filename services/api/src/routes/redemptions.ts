import type { FastifyInstance } from "fastify";
import { redemptionRequestSchema } from "@dignity-rail/shared";

export async function registerRedemptionRoutes(app: FastifyInstance) {
  app.post("/redemptions", async (request) => {
    const body = redemptionRequestSchema.parse(request.body);

    return {
      accepted: true,
      redemptionId: crypto.randomUUID(),
      status: "pending_chain_confirmation",
      request: body
    };
  });
}

