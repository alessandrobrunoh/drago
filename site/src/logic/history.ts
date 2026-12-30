// The sales of an item as a row of equal spans of days, the empty ones too.

import type { Bucket } from "../data/types";

export const DAY = 86_400_000;

export const RANGES = [
  { key: "7g", name: "7 giorni", count: 7, span: 1 },
  { key: "30g", name: "30 giorni", count: 30, span: 1 },
  { key: "1a", name: "1 anno", count: 52, span: 7 },
] as const;

export type Range = (typeof RANGES)[number];

export interface Point {
  /** Start of the span, in milliseconds. */
  at: number;
  /** Average price paid in the span, `null` if nothing was sold. */
  price: number | null;
  /** What the line shows: the price, or the last one before an empty span. */
  level: number | null;
  quantity: number;
}

/** The spans of a range up to `now`; the last one holds today. */
export function points(days: Bucket[], range: Range, now: number): Point[] {
  const first = Math.floor(now / DAY) - range.count * range.span + 1;
  const sums = new Map<number, { quantity: number; turnover: number }>();
  let level: number | null = null;
  for (const day of days) {
    const index = Math.floor((Math.floor(Date.parse(day.at) / DAY) - first) / range.span);
    // Days come oldest first: the last before the range starts the line.
    if (index < 0) level = day.average;
    const sum = sums.get(index) ?? { quantity: 0, turnover: 0 };
    sum.quantity += day.quantity;
    sum.turnover += day.average * day.quantity;
    sums.set(index, sum);
  }
  return Array.from({ length: range.count }, (_, index) => {
    const sum = sums.get(index);
    const price = sum ? sum.turnover / sum.quantity : null;
    level = price ?? level;
    return { at: (first + index * range.span) * DAY, price, level, quantity: sum?.quantity ?? 0 };
  });
}
