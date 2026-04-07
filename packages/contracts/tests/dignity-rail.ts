import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";

describe("dignity-rail", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  it("boots the test harness", async () => {
    expect(anchor.getProvider()).to.exist;
  });
});

