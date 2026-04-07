import type { FastifyInstance } from "fastify";
import { campaignInputSchema } from "@dignity-rail/shared";

export async function registerCampaignRoutes(app: FastifyInstance) {
  app.get("/campaigns", async () => ({
    items: [],
    nextSteps: [
      "Wire database-backed campaign listing",
      "Connect create campaign form in NGO portal"
    ]
  }));

  app.post("/campaigns", async (request) => {
    const body = campaignInputSchema.parse(request.body);

    return {
      id: crypto.randomUUID(),
      ...body,
      status: "draft",
      createdAt: new Date().toISOString()
    };
  });
}

