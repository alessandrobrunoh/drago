// The money of the markets, as the game counts it (crates/rules/src/market):
// whoever sells pays the fee of the market plus the one of the merchant, on the
// value sold; whoever leaves an order waiting pays the order fee at once, on its
// value; buying at once costs only the price. Fees are rounded up to whole Gold.

import type { Market } from "../data/types";

/**
 * The merchant's part, in hundredths of percent. It goes from 2% in the middle of
 * the city to nothing at its border (`Rate::of_merchant`); each market has a
 * merchant about 12 tiles from the middle (Livia, Corvo), who asks for 0.79%.
 * These figures take that one, the cheapest.
 */
export const MERCHANT_RATE = 79;

/** `rate` is in hundredths of percent. */
const part = (value: number, rate: number) => Math.ceil((value * rate) / 10_000);

export const saleRate = (market: Market) => Math.round(market.fee * 100) + MERCHANT_RATE;
export const saleFee = (value: number, market: Market) => part(value, saleRate(market));
export const orderFee = (value: number, market: Market) => part(value, Math.round(market.order_fee * 100));

export interface Gain {
  /** What must be spent, and what comes back after the fees. */
  cost: number;
  revenue: number;
  gain: number;
  percent: number;
}

const gainOf = (cost: number, revenue: number): Gain => ({
  cost,
  revenue,
  gain: revenue - cost,
  percent: cost > 0 ? ((revenue - cost) / cost) * 100 : 0,
});

/**
 * Buying the materials at once and putting what they make on sale at `price`:
 * both fees are paid. `undefined` if a material has no price.
 */
export function craftGain(
  recipe: { item: string; count: number }[],
  price: number | undefined,
  priceOf: (item: string) => number | undefined,
  market: Market,
): Gain | undefined {
  if (price === undefined || recipe.length === 0) return undefined;
  let cost = 0;
  for (const { item, count } of recipe) {
    const each = priceOf(item);
    if (each === undefined) return undefined;
    cost += each * count;
  }
  return gainOf(cost, price - saleFee(price, market) - orderFee(price, market));
}

/**
 * Buying one piece at once in a market and giving it at once to a request of the
 * other: the sale fee of the second is paid, no order waits.
 */
export function resaleGain(buyAt: number | undefined, sellAt: number | undefined, there: Market): Gain | undefined {
  if (buyAt === undefined || sellAt === undefined) return undefined;
  return gainOf(buyAt, sellAt - saleFee(sellAt, there));
}
