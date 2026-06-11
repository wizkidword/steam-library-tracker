import type { Money } from "../types/domain";

export function formatMoney(value: Money | null): string {
  if (!value) return "-";
  return new Intl.NumberFormat("en-US", {
    style: "currency",
    currency: value.currency,
  }).format(value.amountCents / 100);
}

export function formatPlaytime(minutes: number): string {
  if (minutes === 0) return "Unplayed";
  const hours = Math.floor(minutes / 60);
  const remainingMinutes = minutes % 60;
  if (hours === 0) return `${remainingMinutes}m`;
  if (remainingMinutes === 0) return `${hours}h`;
  return `${hours}h ${remainingMinutes}m`;
}

export function formatPercent(percent: number): string {
  return `${Math.round(percent)}%`;
}
