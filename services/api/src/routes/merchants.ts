import type { FastifyInstance } from "fastify";

export async function registerMerchantRoutes(app: FastifyInstance) {
  app.get("/merchants", async () => ({
    items: [],
    note: "Merchant persistence will be added after campaign storage."
  }));
}

