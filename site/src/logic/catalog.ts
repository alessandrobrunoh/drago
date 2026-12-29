// The whole wiki as one list, to search and filter.

import type { Item, Wiki } from "../data/types";
import { itemKind, schoolName } from "./texts";

/** The kind of page an entry has: the `:tipo` of its address. */
export type Kind = "oggetto" | "spell" | "nemico" | "effetto" | "dungeon" | "personaggio" | "runa";

export const GROUPS = [
  { key: "armi", name: "Armi" },
  { key: "equipaggiamento", name: "Equipaggiamento" },
  { key: "materiali", name: "Materiali e consumabili" },
  { key: "rune", name: "Rune" },
  { key: "spell", name: "Spell" },
  { key: "nemici", name: "Nemici" },
  { key: "effetti", name: "Effetti" },
  { key: "dungeon", name: "Dungeon" },
  { key: "personaggi", name: "Personaggi della città" },
] as const;

export type Group = (typeof GROUPS)[number]["key"];

export type IconKind = "items" | "spells" | "statuses" | "actors" | "npcs";

export interface Entry {
  kind: Kind;
  key: string;
  name: string;
  group: Group;
  slot: string | null;
  tier: number | null;
  /** A few words next to the name. */
  note: string;
  icon: { kind: IconKind; key: string };
  /** What the search looks into. */
  search: string;
}

export interface Filters {
  q: string;
  group: string;
  slot: string;
  tier: string;
}

/** Without accents and capitals, so that "citta" finds "Città". */
export const fold = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

export const entryPath = (kind: Kind, key: string) => `/wiki/${kind}/${encodeURIComponent(key)}`;

function itemGroup(item: Item): Group {
  if (item.slot === "weapon") return "armi";
  return item.slot ? "equipaggiamento" : "materiali";
}

type Draft = Omit<Entry, "search" | "slot" | "tier"> & { slot?: string | null; tier?: number | null };

const entry = ({ slot = null, tier = null, ...draft }: Draft): Entry => ({
  ...draft,
  slot,
  tier,
  search: fold(`${draft.name} ${draft.note} ${draft.key.replaceAll("_", " ")}`),
});

export function buildEntries(wiki: Wiki): Entry[] {
  const figure = (key: string) => ({ kind: "actors" as const, key });
  return [
    // A loose rune is listed once, as a rune.
    ...wiki.items
      .filter((item) => !item.rune)
      .map((item) =>
        entry({
          kind: "oggetto", key: item.key, name: item.full_name, group: itemGroup(item),
          slot: item.slot, tier: item.tier, note: itemKind(wiki, item), icon: { kind: "items", key: item.key },
        }),
      ),
    ...wiki.runes.map((rune) =>
      entry({ kind: "runa", key: rune.key, name: rune.name, group: "rune", note: "Runa", icon: { kind: "items", key: rune.item } }),
    ),
    ...wiki.spells.map((spell) =>
      entry({ kind: "spell", key: spell.key, name: spell.name, group: "spell", note: schoolName(spell), icon: { kind: "spells", key: spell.key } }),
    ),
    ...wiki.actors
      .filter((actor) => actor.enemy)
      .map((actor) =>
        entry({ kind: "nemico", key: actor.key, name: actor.name, group: "nemici", note: actor.boss ? "Boss" : "Nemico", icon: figure(actor.key) }),
      ),
    ...wiki.statuses.map((status) =>
      entry({
        kind: "effetto", key: status.key, name: status.name, group: "effetti",
        note: status.debuff ? "Negativo" : "Positivo", icon: { kind: "statuses", key: status.key },
      }),
    ),
    ...wiki.dungeons.map((dungeon) =>
      entry({ kind: "dungeon", key: dungeon.key, name: dungeon.name, group: "dungeon", note: `${dungeon.floors} piani`, icon: figure(dungeon.boss) }),
    ),
    ...wiki.npcs.map((npc) =>
      entry({ kind: "personaggio", key: npc.key, name: npc.name, group: "personaggi", note: npc.trade, icon: { kind: "npcs", key: npc.key } }),
    ),
  ];
}

/** Whether every word of the query is in the folded text. */
export function matches(search: string, query: string): boolean {
  return fold(query).split(/\s+/).every((word) => search.includes(word));
}

export function filterEntries(entries: Entry[], { q, group, slot, tier }: Filters): Entry[] {
  return entries.filter(
    (one) =>
      (!group || one.group === group) &&
      (!slot || one.slot === slot) &&
      (!tier || String(one.tier) === tier) &&
      matches(one.search, q),
  );
}
