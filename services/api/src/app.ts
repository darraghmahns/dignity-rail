import Fastify from "fastify";
import cors from "@fastify/cors";
import { registerCampaignRoutes } from "./routes/campaigns";
import { registerHealthRoutes } from "./routes/health";
import { registerMerchantRoutes } from "./routes/merchants";
import { registerRedemptionRoutes } from "./routes/redemptions";
import { registerReportRoutes } from "./routes/reports";

export async function buildApp() {
  const app = Fastify({
    logger: true
  });

  await app.register(cors, {
    origin: true
  });

  await registerHealthRoutes(app);
  await registerCampaignRoutes(app);
  await registerMerchantRoutes(app);
  await registerRedemptionRoutes(app);
  await registerReportRoutes(app);

  return app;
}

