// The answers shown as examples. They have the types of the real ones, so that
// they cannot fall behind. The prices are invented.

import type { Item, MarketDetail, MarketHistory, MarketOverview, Named, Wiki } from "../data/types";

/** The site is reachable by more names: this is the one to give to others. */
export const BASE = "https://drago.alessandrobrunoh.it/api/v1";

export const CURL = `curl --compressed ${BASE}/wiki`;

export const SCRIPT = `const base = "${BASE}";

async function ask(path) {
  const response = await fetch(base + path);
  const body = await response.json();
  if (!response.ok) throw new Error(body.error);
  return body;
}

// 1. La wiki dice come si chiama l'oggetto per l'API.
const wiki = await ask("/wiki");
const item = wiki.items.find((one) => one.full_name === "Sciabola 1");

// 2. Il mercato dice a quanto si vende.
const { sell } = await ask(\`/market/market/\${item.key}\`);
console.log(sell.length > 0 ? \`Costa \${sell[0].price} Gold\` : "Adesso nessuno la vende");`;

export const SAVED = `curl -i --compressed -H 'If-None-Match: "876ffddabbc7e578-79a024f32b87055d"' \\
  ${BASE}/wiki`;

const slot: Named = { key: "weapon", name: "Arma" };

/** The lists are cut to what fits: the page says so. */
export const wiki: Partial<Wiki> = {
  version: "876ffddabbc7e578",
  slots: [slot],
  sources: [{ key: "wood", name: "Legno" }],
  rarities: [{ key: "normal", name: "Normal" }],
  categories: [{ key: "runic_sabres", name: "Spade runiche" }],
  markets: [{ key: "market", name: "Mercato", fee: 3, order_fee: 1 }],
};

export const item: Item = {
  key: "runic_sabre",
  name: "Sciabola",
  full_name: "Sciabola 1",
  category: "runic_sabres",
  slot: "weapon",
  tier: 1,
  tiers: ["runic_sabre", "runic_sabre_2", "runic_sabre_3"],
  stats: [{ key: "penetration", name: "Penetrazione", value: 0.1, text: "+10%" }],
  attack: {
    school: { key: "physical", name: "fisici" },
    damage: 39,
    every: 1,
    range: 3,
    text: "39 danni fisici ogni 1 s, a 3 caselle",
  },
  mount: null,
  spells: [
    ["runic_slice", "runic_thrust"],
    ["runic_flank", "runic_fury", "runic_wave", "runic_overhead"],
    ["runic_dance"],
  ],
  source: null,
  gathers: null,
  needs_tool: null,
  gives: null,
  recipe: [{ item: "copper", count: 8 }, { item: "light_wood", count: 2 }],
  crafted_by: ["crafter"],
  sold_by: [],
  dropped_by: [],
  tradable: true,
  bound: false,
  runic: true,
  rune: null,
};

export const overview: MarketOverview = {
  market: "market",
  name: "Mercato",
  items: [
    {
      item: "runic_sabre",
      sell: { price: 400, quantity: 2 },
      buy: null,
      last: { price: 390, at: "2026-12-28T18:04:11Z" },
      on_sale: 7,
      wanted: 0,
      day: { trades: 4, quantity: 5, turnover: 1950, average: 390, low: 380, high: 400 },
      week: { trades: 20, quantity: 31, turnover: 12000, average: 387.1, low: 350, high: 420 },
      change: 2.6,
      spark: [380, 382, null, 385, 390, 388, 390],
    },
  ],
};

export const detail: MarketDetail = {
  market: "market",
  item: "runic_sabre",
  sell: [
    { price: 400, quantity: 2, rarity: "normal", durability: 100, rune: null, rune_broken: false },
    { price: 650, quantity: 1, rarity: "good", durability: 87, rune: "fire", rune_broken: false },
  ],
  buy: [{ price: 350, quantity: 3 }],
  trades: [{ price: 390, quantity: 1, at: "2026-12-28T18:04:11Z" }],
};

export const history: MarketHistory = {
  market: "market",
  item: "runic_sabre",
  hours: [{ at: "2026-12-28T18:00:00Z", high: 400, low: 380, average: 390, quantity: 5, trades: 4 }],
  days: [{ at: "2026-12-28T00:00:00Z", high: 400, low: 380, average: 390, quantity: 5, trades: 4 }],
};
