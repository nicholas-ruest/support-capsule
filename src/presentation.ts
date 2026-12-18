export function shortReceipt(receipt: string): string {
  return receipt.length > 16 ? receipt.slice(0, 16) : receipt;
}
export function safePercent(value: number): string {
  return `${Math.round(Math.max(0, Math.min(1, value)) * 100)}%`;
}
