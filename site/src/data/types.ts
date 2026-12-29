// The answers of the API, as the contract with apps/web writes them.

export interface Named {
  key: string;
  name: string;
}

export interface Stat {
  key: string;
  name: string;
  value: number;
  text: string;
}

export interface Attack {
  school: Named;
  damage: number;
  every: number;
  range: number;
  text: string;
}

export interface Item {
  key: string;
  name: string;
  full_name: string;
  category: string | null;
  slot: string | null;
  tier: number | null;
  tiers: string[];
  stats: Stat[];
  attack: Attack | null;
  mount: { speed: number; health: number; call: number } | null;
  spells: string[][];
  source: string | null;
  gathers: string | null;
  needs_tool: number | null;
  gives: string | null;
  recipe: { item: string; count: number }[];
  crafted_by: string[];
  sold_by: { npc: string; price: number }[];
  dropped_by: { actor: string; chance: number; least: number; most: number }[];
  tradable: boolean;
  bound: boolean;
  runic: boolean;
  rune: string | null;
}

export interface Spell {
  key: string;
  name: string;
  mana: number;
  cooldown: number;
  cast_time: number;
  range: number;
  channel: number;
  text: string;
  school: Named | null;
  runic: boolean;
  runes: { rune: string; text: string }[];
  statuses: string[];
  items: string[];
  actors: string[];
}

export interface Actor {
  key: string;
  name: string;
  enemy: boolean;
  boss: boolean;
  stats: Stat[];
  attack: Attack | null;
  immune_to: string[];
  gold: { least: number; most: number } | null;
  fame: number;
  spells: string[];
  loot: { items: string[]; chance: number; least: number; most: number }[];
  dungeons: string[];
}

export interface Rune {
  key: string;
  name: string;
  item: string;
  spells: string[];
}

export interface Status {
  key: string;
  name: string;
  debuff: boolean;
  duration: number;
  text: string;
  spells: string[];
  items: string[];
}

export interface Dungeon {
  key: string;
  name: string;
  hint: string;
  floors: number;
  boss: string;
  actors: string[];
}

export interface Npc {
  key: string;
  name: string;
  trade: string;
  market: string | null;
  sells: { item: string; price: number }[];
  crafts: boolean;
  service: string | null;
}

export interface Market {
  key: string;
  name: string;
  fee: number;
  order_fee: number;
}

export interface Wiki {
  version: string;
  slots: Named[];
  sources: Named[];
  rarities: Named[];
  categories: Named[];
  items: Item[];
  spells: Spell[];
  actors: Actor[];
  runes: Rune[];
  statuses: Status[];
  dungeons: Dungeon[];
  npcs: Npc[];
  markets: Market[];
}

export interface Worn {
  slot: string;
  item: string;
  spells: string[];
  rune: string | null;
  rune_broken: boolean;
  rarity: string;
  durability: number;
}

export interface Account {
  name: string;
  gold: number;
  fame: number;
  /** `null` is full: the game stores it so. */
  health: number | null;
  worn: Worn[];
}

export interface Price {
  price: number;
  quantity: number;
}

export interface MarketSummary {
  item: string;
  sell: Price | null;
  buy: Price | null;
  last: { price: number; at: string } | null;
}

export interface MarketOverview {
  market: string;
  name: string;
  items: MarketSummary[];
}

export interface Offer extends Price {
  rarity: string;
  durability: number;
  rune: string | null;
  rune_broken: boolean;
}

export interface MarketDetail {
  market: string;
  item: string;
  sell: Offer[];
  buy: Price[];
  trades: (Price & { at: string })[];
}
