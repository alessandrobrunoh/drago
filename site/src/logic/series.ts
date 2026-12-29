// The history of an item as a row of equal spans of time, the empty ones too.

import type { Bucket } from "../data/types";

export const RANGES = [
  { key: "24h", name: "24 ore", source: "hours", count: 24, average: 6, least: 1 },
  { key: "7g", name: "7 giorni", source: "hours", count: 168, average: 24, least: 3 },
  { key: "30g", name: "30 giorni", source: "days", count: 30, average: 7, least: 1 },
  { key: "1a", name: "1 anno", source: "days", count: 365, average: 30, least: 1 },
] as const;

export type Range = (typeof RANGES)[number];

export const HOUR = 3_600_000;
export const DAY = 24 * HOUR;

export interface Slot {
  /** Start of the span, in milliseconds. */
  at: number;
  /** `null`: nothing was sold. */
  bucket: Omit<Bucket, "at"> | null;
  /** Moving average of the averages, over what was sold. */
  trend: number | null;
}

/** Puts together neighbouring buckets, as one longer span. */
function join(buckets: Bucket[]): Slot["bucket"] {
  if (buckets.length === 0) return null;
  const quantity = buckets.reduce((sum, one) => sum + one.quantity, 0);
  return {
    open: buckets[0]!.open,
    close: buckets.at(-1)!.close,
    high: Math.max(...buckets.map((one) => one.high)),
    low: Math.min(...buckets.map((one) => one.low)),
    average: buckets.reduce((sum, one) => sum + one.average * one.quantity, 0) / quantity,
    quantity,
    trades: buckets.reduce((sum, one) => sum + one.trades, 0),
  };
}

/**
 * The spans of a range up to `now`, `size` hours or days in each. The last one
 * holds the present.
 */
export function slots(buckets: Bucket[], range: Range, size: number, now: number): Slot[] {
  const unit = range.source === "hours" ? HOUR : DAY;
  const last = Math.floor(now / unit);
  const count = Math.ceil(range.count / size);
  const first = last - count * size + 1;
  const groups = new Map<number, Bucket[]>();
  // The average looks back before the start of the range.
  for (const bucket of buckets) {
    const index = Math.floor((Math.floor(Date.parse(bucket.at) / unit) - first) / size);
    groups.set(index, [...(groups.get(index) ?? []), bucket]);
  }
  const window = Math.max(2, Math.round(range.average / size));
  return Array.from({ length: count }, (_, index) => {
    const near = Array.from({ length: window }, (_, back) => join(groups.get(index - back) ?? []));
    const sold = near.filter((one) => one !== null);
    const quantity = sold.reduce((sum, one) => sum + one.quantity, 0);
    return {
      at: (first + index * size) * unit,
      bucket: near[0] ?? null,
      trend: near[0] ? sold.reduce((sum, one) => sum + one.average * one.quantity, 0) / quantity : null,
    };
  });
}

/** How many hours or days go in a span, so that each has `room` pixels. */
export const spanSize = (range: Range, width: number, room: number) =>
  Math.max(range.least, Math.ceil((range.count * room) / Math.max(1, width)));

export const spanName = (range: Range, size: number) => {
  const [one, many] = range.source === "hours" ? ["un'ora", "ore"] : ["un giorno", "giorni"];
  return size === 1 ? one : `${size} ${many}`;
};

/** Weighted average, lowest and highest of the buckets from `since` on. */
export function statsSince(buckets: Bucket[], since: number) {
  const kept = join(buckets.filter((one) => Date.parse(one.at) >= since));
  return kept ? { average: kept.average, low: kept.low, high: kept.high } : undefined;
}

export interface Step {
  price: number;
  /** Pieces at this price or better. */
  total: number;
}

/** Sell orders from the cheapest, buy orders from the dearest, summed up. */
export function depth(orders: { price: number; quantity: number }[], side: "sell" | "buy"): Step[] {
  const sorted = [...orders].sort((a, b) => (side === "sell" ? a.price - b.price : b.price - a.price));
  const steps: Step[] = [];
  let total = 0;
  for (const { price, quantity } of sorted) {
    total += quantity;
    if (steps.at(-1)?.price === price) steps.at(-1)!.total = total;
    else steps.push({ price, total });
  }
  return steps;
}
