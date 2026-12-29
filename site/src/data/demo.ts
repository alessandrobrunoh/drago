// What answers in place of the server in the demonstration, where there is none.
// The wiki is a copy of the real one; market and character are invented from it.
// Nothing is kept: a reload starts again.

import { ApiError } from "./api";
import type { Account, Item, MarketDetail, MarketOverview, Offer, Wiki, Worn } from "./types";

let wiki: Promise<Wiki> | undefined;
let loggedIn = false;
let markets: Map<string, Map<string, MarketDetail>> | undefined;

function loadWiki(): Promise<Wiki> {
  wiki ??= fetch(`${import.meta.env.BASE_URL}wiki.json`)
    .then((response) => {
      if (!response.ok) throw new Error();
      return response.json() as Promise<Wiki>;
    })
    .catch(() => {
      wiki = undefined;
      throw new ApiError("La wiki non si carica.", 0);
    });
  return wiki;
}

export async function answer(url: string): Promise<unknown> {
  const [first, second, third] = url.replace("/api/v1/", "").split("/").map(decodeURIComponent);
  const data = await loadWiki();
  if (first === "wiki") return data;
  if (first === "market" && second) return market(data, second, third);
  if (first === "account") {
    if (second === "logout" || second === "logout-all") {
      loggedIn = false;
      return undefined;
    }
    if (second === "login") loggedIn = true;
    if (!loggedIn) throw new ApiError("Non hai fatto l'accesso.", 401);
    return character(data);
  }
  throw new ApiError("Non c'è.", 404);
}

// The character ---------------------------------------------------------------

function character(data: Wiki): Account {
  const looks: [slot: string, rarity: string, durability: number][] = [
    ["weapon", "good", 82],
    ["helmet", "normal", 64],
    ["armor", "outstanding", 91],
    ["shoes", "good", 22],
    ["mount", "normal", 100],
  ];
  const worn = looks.flatMap(([slot, rarity, durability]): Worn[] => {
    const fitting = data.items.filter((item) => item.slot === slot);
    const item =
      fitting.find((one) => one.tier === 2 && (slot !== "weapon" || one.runic)) ?? fitting[0];
    if (!item) return [];
    const spells = item.spells.flatMap((group) => group.slice(0, 1));
    const rune = item.runic ? (data.runes[0]?.key ?? null) : null;
    return [{ slot, item: item.key, spells, rune, rune_broken: false, rarity, durability }];
  });
  return { name: "Prova", gold: 12500, fame: 340, health: null, worn };
}

// The market ------------------------------------------------------------------

/** Always the same numbers, from 0 to 1: the market must not change by itself. */
function dice(seed: number) {
  return () => {
    seed = (seed + 0x6d2b79f5) | 0;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** Some of each sort of thing that can be sold, spread along the catalog. */
function onSale(data: Wiki): Item[] {
  const sellable = data.items.filter((item) => item.tradable && !item.bound);
  const some = (count: number, fits: (item: Item) => boolean) => {
    const all = sellable.filter(fits);
    const step = Math.max(1, Math.floor(all.length / count));
    return all.filter((_, index) => index % step === 0).slice(0, count);
  };
  return [
    ...some(5, (item) => item.slot === "weapon" && item.runic),
    ...some(3, (item) => item.slot === "weapon" && !item.runic),
    ...some(7, (item) => item.slot === "helmet" || item.slot === "armor" || item.slot === "shoes"),
    ...some(2, (item) => item.slot === "mount"),
    ...some(2, (item) => item.slot === "tool"),
    ...some(6, (item) => item.slot === null && !item.rune),
    ...some(3, (item) => item.rune !== null),
  ];
}

function basePrice(item: Item) {
  const tier = item.tier ?? 1;
  if (item.rune) return 1500;
  if (item.slot === null) return 14 * tier * tier;
  if (item.slot === "mount") return 9000 * tier;
  return (item.slot === "tool" ? 250 : 600) * tier * tier;
}

const RARITIES = ["normal", "normal", "normal", "good", "good", "outstanding", "excellent"];

function listing(data: Wiki, key: string, item: Item, dearer: number, roll: () => number, index: number): MarketDetail {
  const upTo = (count: number) => 1 + Math.floor(roll() * count);
  const price = (factor: number) => {
    const exact = basePrice(item) * dearer * factor;
    return exact > 100 ? Math.round(exact / 5) * 5 : Math.max(1, Math.round(exact));
  };
  const stacks = item.slot === null;
  const pieces = () => (stacks ? upTo(120) : upTo(2));
  // Some things nobody sells, wants or has ever sold.
  const sellers = index % 9 === 4 ? 0 : upTo(4);
  const buyers = index % 7 === 3 ? 0 : upTo(3);
  const sales = index % 11 === 5 ? 0 : 3 + upTo(9);

  const sell = Array.from({ length: sellers }, (_, place): Offer => {
    const gear = item.slot !== null && item.tier !== null;
    const durability = gear ? 35 + upTo(65) : 100;
    const rune = item.runic && roll() < 0.7 ? (data.runes[upTo(data.runes.length) - 1]?.key ?? null) : null;
    const broken = rune !== null && place === 2;
    return {
      price: price(1 + place * 0.09 + roll() * 0.05),
      quantity: pieces(),
      rarity: gear ? RARITIES[upTo(RARITIES.length) - 1]! : "normal",
      durability: broken ? 12 : durability,
      rune,
      rune_broken: broken,
    };
  });
  const buy = Array.from({ length: buyers }, (_, place) => ({
    price: price(0.88 - place * 0.08 - roll() * 0.03),
    quantity: pieces(),
  }));
  let when = Date.now();
  const trades = Array.from({ length: sales }, () => {
    when -= upTo(400) * 60_000;
    return { price: price(0.9 + roll() * 0.2), quantity: pieces(), at: new Date(when).toISOString() };
  });
  return { market: key, item: item.key, sell, buy, trades };
}

function invent(data: Wiki) {
  const items = onSale(data);
  return new Map(
    data.markets.map((one, place) => {
      const roll = dice(7 + place);
      const main = one.key === "market";
      // The main market has most of the things, the others a part of them.
      const here = items.filter((_, index) => (main ? index % 4 !== 3 : index % 3 === 0));
      const listings = here.map((item, index): [string, MarketDetail] => [
        item.key,
        listing(data, one.key, item, main ? 1 : 1.15, roll, index),
      ]);
      return [one.key, new Map(listings)];
    }),
  );
}

function market(data: Wiki, key: string, item: string | undefined): MarketOverview | MarketDetail {
  markets ??= invent(data);
  const listings = markets.get(key);
  const name = data.markets.find((one) => one.key === key)?.name;
  if (!listings || name === undefined) throw new ApiError("Questo mercato non esiste.", 404);
  if (item !== undefined) {
    if (!data.items.some((one) => one.key === item)) throw new ApiError("Questo oggetto non esiste.", 404);
    return listings.get(item) ?? { market: key, item, sell: [], buy: [], trades: [] };
  }
  const items = [...listings.values()].map(({ item, sell, buy, trades }) => {
    const best = sell[0]?.price;
    const quantity = sell.filter((offer) => offer.price === best).reduce((sum, offer) => sum + offer.quantity, 0);
    const last = trades[0];
    return {
      item,
      sell: best === undefined ? null : { price: best, quantity },
      buy: buy[0] ?? null,
      last: last ? { price: last.price, at: last.at } : null,
    };
  });
  return { market: key, name, items: items.filter((one) => one.sell || one.buy || one.last) };
}
