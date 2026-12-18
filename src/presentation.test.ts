import { describe, expect, it } from "vitest";
import { shortReceipt, safePercent } from "./presentation";
describe("presentation helpers", () => {
  it("bounds percentages", () => expect(safePercent(4)).toBe("100%"));
  it("shortens receipts without changing short values", () => {
    expect(shortReceipt("abc")).toBe("abc");
    expect(shortReceipt("12345678901234567")).toBe("1234567890123456");
  });
});
