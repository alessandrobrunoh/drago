// The markets of the demonstration: a year of invented sales for each item,
// always the same ones for the same item. Lists, pages and charts are all
// counted from these sales, so that they agree.

import { ApiError } from "./api";
import type { Bucket, Item, MarketDetail, MarketHistory, MarketOverview, MarketSummary, Offer, Sales, Wiki } from "./types";

const HOUR = 3_600_000;
const DAY = 24 * HOUR;

interface Trade {
  price: number;
  quantity: number;
  at: number;
}

interface Listing {
  sell: Offer[];
  buy: { price: number; quantity: number }[];
  /** Oldest first. */
  trades: Trade[];
}

/** Always the same numbers, from 0 to 1, from the same words. */
function dice(words: string) {
  let seed = 0;
  for (const letter of words) seed = (Math.imul(seed, 31) + letter.charCodeAt(0)) | 0;
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const whole = (price: number) => (price > 100 ? Math.round(price / 5) * 5 : Math.max(1, Math.round(price)));

/** What an item is worth in these markets. Gear is worth about its materials. */
function worth(data: Wiki, item: Item): number {
  const tier = item.tier ?? 1;
  if (item.rune) return 1500;
  if (item.recipe.length > 0 && item.slot !== null) {
    const cost = item.recipe.reduce((sum, part) => {
      const material = data.items.find((one) => one.key === part.item);
      return sum + part.count * (material ? worth(data, material) : 14);
    }, 0);
    return cost * (0.8 + dice(`worth ${item.key}`)() * 0.8);
  }
  if (item.slot === null) return 14 * tier * tier;
  if (item.slot === "mount") return 9000 * tier;
  return (item.slot === "tool" ? 250 : 600) * tier * tier;
}

/** A year of sales: a slow trend, some noise, days when nobody buys. */
function year(words: string, base: number, pace: number, stacks: boolean, now: number): Trade[] {
  const roll = dice(words);
  const first = Math.floor((now - 365 * DAY) / HOUR);
  const last = Math.floor(now / HOUR);
  const drift = (roll() - 0.5) * 0.7;
  const phase = roll() * 7;
  const trades: Trade[] = [];
  let level = base;
  let quiet = false;
  for (let hour = first; hour <= last; hour++) {
    if (hour % 96 === 0) quiet = roll() < 0.06;
    // The trend ends at the base price: today's prices are the ones chosen.
    const aim = base * (1 - drift * ((last - hour) / (last - first)) + 0.07 * Math.sin((last - hour) / 400 + phase));
    level += (aim - level) * 0.02 + level * (roll() - 0.5) * 0.035;
    if (quiet || roll() > pace) continue;
    const count = roll() < 0.25 ? 2 : 1;
    for (let one = 0; one < count; one++) {
      const at = hour * HOUR + Math.floor(((one + roll()) / count) * HOUR);
      const price = whole(level * (0.96 + roll() * 0.08));
      const quantity = stacks ? 1 + Math.floor(roll() * 60) : 1;
      if (at <= now) trades.push({ price, quantity, at });
    }
  }
  return trades;
}

const RARITIES = ["normal", "normal", "normal", "good", "good", "outstanding", "excellent"];

function listing(data: Wiki, market: string, item: Item, place: number, now: number): Listing {
  const roll = dice(`${market} ${item.key}`);
  const upTo = (count: number) => 1 + Math.floor(roll() * count);
  const stacks = item.slot === null;
  const pieces = () => (stacks ? upTo(120) : upTo(2));
  // The second market is dearer for some things and cheaper for others.
  const factor = market === "market" ? 1 : 0.85 + roll() * 0.5;
  const base = worth(data, item) * factor;

  // Something has never been sold, something only once.
  let trades = year(`sales ${market} ${item.key}`, base, 0.1 + roll() * 0.5, stacks, now);
  if (place % 23 === 5) trades = [];
  if (place % 23 === 11) trades = [{ price: whole(base), quantity: 1, at: now - 3 * DAY }];
  const around = trades.at(-1)?.price ?? base;

  // A few have long lists, so that the tables have pages.
  const busy = stacks || place % 5 === 0;
  const sellers = place % 9 === 4 ? 0 : upTo(busy ? 34 : 8);
  const buyers = place % 7 === 3 ? 0 : upTo(busy ? 16 : 6);
  const gear = item.slot !== null && item.tier !== null;
  const sell = Array.from({ length: sellers }, (_, step): Offer => {
    const rune = item.runic && roll() < 0.7 ? (data.runes[upTo(data.runes.length) - 1]?.key ?? null) : null;
    const broken = rune !== null && step % 9 === 2;
    return {
      price: whole(around * (1 + (step * 0.6) / Math.max(8, sellers) + roll() * 0.03)),
      quantity: pieces(),
      rarity: gear ? RARITIES[upTo(RARITIES.length) - 1]! : "normal",
      durability: broken ? 12 : gear ? 35 + upTo(65) : 100,
      rune,
      rune_broken: broken,
    };
  }).sort((a, b) => a.price - b.price);
  const buy = Array.from({ length: buyers }, (_, step) => ({
    price: whole(around * (0.97 - (step * 0.4) / Math.max(6, buyers) - roll() * 0.02)),
    quantity: pieces(),
  })).sort((a, b) => b.price - a.price);
  return { sell, buy, trades };
}

function invent(data: Wiki, now: number) {
  const sellable = data.items.filter((item) => item.tradable && !item.bound);
  return new Map(
    data.markets.map((market) => {
      // The main market has everything, the others a half.
      const here = sellable.flatMap((item, place) =>
        market.key === "market" || place % 2 === 0 ? [[item.key, listing(data, market.key, item, place, now)] as const] : [],
      );
      return [market.key, new Map(here)];
    }),
  );
}

const iso = (at: number) => `${new Date(at).toISOString().slice(0, 19)}Z`;
const round2 = (value: number) => Math.round(value * 100) / 100;

function sales(trades: Trade[]): Sales | null {
  if (trades.length === 0) return null;
  const quantity = trades.reduce((sum, one) => sum + one.quantity, 0);
  const turnover = trades.reduce((sum, one) => sum + one.price * one.quantity, 0);
  return {
    trades: trades.length,
    quantity,
    turnover,
    average: round2(turnover / quantity),
    low: Math.min(...trades.map((one) => one.price)),
    high: Math.max(...trades.map((one) => one.price)),
  };
}

/** The sales from `since` on, without walking the whole year. */
function after(trades: Trade[], since: number) {
  let start = trades.length;
  while (start > 0 && trades[start - 1]!.at > since) start--;
  return trades.slice(start);
}

function summary(item: string, { sell, buy, trades }: Listing, now: number): MarketSummary {
  const best = (orders: { price: number; quantity: number }[]) => {
    const price = orders[0]?.price;
    if (price === undefined) return null;
    const quantity = orders.filter((one) => one.price === price).reduce((sum, one) => sum + one.quantity, 0);
    return { price, quantity };
  };
  const total = (orders: { quantity: number }[]) => orders.reduce((sum, one) => sum + one.quantity, 0);
  const last = trades.at(-1);
  const day = after(trades, now - DAY);
  const week = after(trades, now - 7 * DAY);
  const before = trades.at(-1 - day.length);
  return {
    item,
    sell: best(sell),
    buy: best(buy),
    last: last ? { price: last.price, at: iso(last.at) } : null,
    on_sale: total(sell),
    wanted: total(buy),
    day: sales(day),
    week: sales(week),
    change: day.length && before && last ? Math.round((last.price / before.price - 1) * 1000) / 10 : null,
    spark: Array.from({ length: 7 }, (_, index) => {
      const from = now - (7 - index) * DAY;
      return sales(week.filter((one) => one.at > from && one.at <= from + DAY))?.average ?? null;
    }),
  };
}

/** One bucket for each span of `unit` milliseconds with a sale. */
function buckets(trades: Trade[], unit: number): Bucket[] {
  const spans = new Map<number, Trade[]>();
  for (const trade of trades) {
    const at = Math.floor(trade.at / unit) * unit;
    const span = spans.get(at);
    if (span) span.push(trade);
    else spans.set(at, [trade]);
  }
  return [...spans].map(([at, span]) => {
    const { average, low, high, quantity } = sales(span)!;
    return { at: iso(at), high, low, average, quantity, trades: span.length };
  });
}

let markets: ReturnType<typeof invent> | undefined;

/** Answers `market/{market}`, `…/{item}` and `…/{item}/history`. */
export function market(
  data: Wiki,
  key: string,
  item: string | undefined,
  history: boolean,
): MarketOverview | MarketDetail | MarketHistory {
  const now = Date.now();
  markets ??= invent(data, now);
  const listings = markets.get(key);
  const name = data.markets.find((one) => one.key === key)?.name;
  if (!listings || name === undefined) throw new ApiError("Questo mercato non esiste.", 404);
  if (item === undefined) {
    const items = [...listings].map(([itemKey, one]) => summary(itemKey, one, now));
    return { market: key, name, items: items.filter((one) => one.sell || one.buy || one.last) };
  }
  if (!data.items.some((one) => one.key === item)) throw new ApiError("Questo oggetto non esiste.", 404);
  const { sell, buy, trades } = listings.get(item) ?? { sell: [], buy: [], trades: [] };
  if (history) {
    return {
      market: key,
      item,
      hours: buckets(after(trades, now - 7 * DAY), HOUR),
      days: buckets(after(trades, now - 365 * DAY), DAY),
    };
  }
  const recent = trades.slice(-50).reverse();
  return { market: key, item, sell, buy, trades: recent.map((one) => ({ ...one, at: iso(one.at) })) };
}
