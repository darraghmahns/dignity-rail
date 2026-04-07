import type { FastifyInstance } from "fastify";

export async function registerReportRoutes(app: FastifyInstance) {
  app.get("/reports/campaign-summary", async () => ({
    fundedMinor: 0,
    redeemedMinor: 0,
    remainingMinor: 0,
    merchantTotals: []
  }));
}

