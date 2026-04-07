export interface ClaimDeliveryPayload {
  entitlementId: string;
  channel: "sms" | "whatsapp" | "qr_link";
  recipient: string;
}

export async function processClaimDelivery(payload: ClaimDeliveryPayload) {
  return {
    queued: true,
    payload
  };
}

