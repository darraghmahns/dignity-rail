import { processClaimDelivery } from "./jobs/claim-delivery";

async function start() {
  const sample = await processClaimDelivery({
    entitlementId: "demo-entitlement",
    channel: "sms",
    recipient: "+10000000000"
  });

  console.log("worker booted", sample);
}

start().catch((error) => {
  console.error(error);
  process.exit(1);
});

