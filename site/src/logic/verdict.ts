// Is it a good moment to buy? Said as a player would.

import type { Sales } from "../data/types";

/** Fewer sales than these in the week do not tell what the usual price is. */
const ENOUGH = 3;
/** How far from the usual a price must be to be worth a word. */
const MARGIN = 0.08;

export interface Verdict {
  kind: "good" | "normal" | "dear";
  usual: number;
}

export function verdict(price: number | undefined, week: Sales | null | undefined): Verdict | undefined {
  if (price === undefined || !week || week.trades < ENOUGH) return undefined;
  const usual = Math.round(week.average);
  const kind = price < week.average * (1 - MARGIN) ? "good" : price > week.average * (1 + MARGIN) ? "dear" : "normal";
  return { kind, usual };
}
