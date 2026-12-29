// The filters and the orders of the wiki. What each offers is read from the
// wiki itself; a filter shows only for the kinds of entry where it means something.

import type { Actor, Item, Spell, Status, Wiki } from "../data/types";
import type { Entry, Group } from "./catalog";
import { byName, choice, named, searchFilter, YES_NO, yesNo, type Filter, type Option } from "./filters";

/** An entry with what it stands for, if the filters look into it. */
export interface WikiRow extends Entry {
  item?: Item;
  spell?: Spell;
  actor?: Actor;
  status?: Status;
}

export function wikiRows(wiki: Wiki, entries: Entry[]): WikiRow[] {
  const index = <T extends { key: string }>(list: T[]) => new Map(list.map((one) => [one.key, one]));
  const items = index(wiki.items);
  const spells = index(wiki.spells);
  const actors = index(wiki.actors);
  const statuses = index(wiki.statuses);
  return entries.map((entry) => ({
    ...entry,
    item: entry.kind === "oggetto" ? items.get(entry.key) : undefined,
    spell: entry.kind === "spell" ? spells.get(entry.key) : undefined,
    actor: entry.kind === "nemico" ? actors.get(entry.key) : undefined,
    status: entry.kind === "effetto" ? statuses.get(entry.key) : undefined,
  }));
}

const ITEMS: Group[] = ["armi", "equipaggiamento", "materiali"];
const option = (value: string, label: string): Option => ({ value, label });
const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

function itemFilters(wiki: Wiki, rows: WikiRow[]): Filter<WikiRow>[] {
  const of = (read: (item: Item) => string[]) => (row: WikiRow) => (row.item ? read(row.item) : []);
  const names = byName(wiki.items.map((item) => option(item.key, item.full_name)));
  const stats = [...new Map(wiki.items.flatMap((item) => item.stats.map((stat) => [stat.key, option(stat.key, stat.name)]))).values()];
  return [
    ...choice("ramo", "Ramo", rows, of((item) => (item.category ? [item.category] : [])), named(wiki.categories)),
    ...choice("dona", "Valore dato", rows, of((item) => item.stats.map((stat) => stat.key)), byName(stats)),
    ...choice("runica", "Runica", rows, of((item) => yesNo(item.runic)), YES_NO),
    ...choice("come", "Come si ottiene", rows, of((item) => [
      ...(item.recipe.length ? ["crea"] : []),
      ...(item.sold_by.length ? ["compra"] : []),
      ...(item.dropped_by.length ? ["nemici"] : []),
      ...(item.source ? ["raccoglie"] : []),
    ]), [option("crea", "Si crea"), option("compra", "Si compra"), option("nemici", "Lo lasciano i nemici"), option("raccoglie", "Si raccoglie")]),
    ...choice("materiale", "Materiale usato", rows, of((item) => item.recipe.map((part) => part.item)), names),
    ...choice("lasciato", "Lo lascia", rows, of((item) => item.dropped_by.map((drop) => drop.actor)), byName(named(wiki.actors))),
    ...choice("scambio", "Si può vendere", rows, of((item) => yesNo(item.tradable && !item.bound)), YES_NO),
  ];
}

function spellFilters(wiki: Wiki, rows: WikiRow[]): Filter<WikiRow>[] {
  const of = (read: (spell: Spell) => string[]) => (row: WikiRow) => (row.spell ? read(row.spell) : []);
  const slots = new Map(wiki.items.map((item) => [item.key, item.slot]));
  const schools = [...new Map(wiki.spells.flatMap((spell) => (spell.school ? [[spell.school.key, option(spell.school.key, `Danni ${spell.school.name}`)] as const] : []))).values()];
  const limit = (key: string, label: string, test: (spell: Spell, value: number) => boolean): Filter<WikiRow> => ({
    key, label, kind: "number", test: (row, value) => !!row.spell && test(row.spell, Number(value)),
  });
  return [
    ...choice("scuola", "Scuola", rows, of((spell) => (spell.school ? [spell.school.key] : [])), schools),
    ...choice("runica", "Runica", rows, of((spell) => yesNo(spell.runic)), YES_NO),
    ...choice("usata", "Usata da", rows, of((spell) => [
      ...(spell.items.some((key) => slots.get(key) === "weapon") ? ["arma"] : []),
      ...(spell.items.some((key) => slots.get(key) !== "weapon") ? ["equip"] : []),
      ...(spell.actors.length ? ["nemico"] : []),
    ]), [option("arma", "Un'arma"), option("equip", "L'equipaggiamento"), option("nemico", "Un nemico")]),
    ...choice("effetto", "Effetto dato", rows, of((spell) => spell.statuses), byName(named(wiki.statuses))),
    limit("mana", "Mana fino a", (spell, most) => spell.mana <= most),
    limit("ricarica", "Ricarica fino a (s)", (spell, most) => spell.cooldown <= most),
    limit("distanza", "Distanza da (caselle)", (spell, least) => spell.range >= least),
  ];
}

function enemyFilters(wiki: Wiki, rows: WikiRow[]): Filter<WikiRow>[] {
  const of = (read: (actor: Actor) => string[]) => (row: WikiRow) => (row.actor ? read(row.actor) : []);
  const immunities = [...new Set(wiki.actors.flatMap((actor) => actor.immune_to))].map((one) => option(one, capital(one)));
  return [
    ...choice("boss", "Boss", rows, of((actor) => yesNo(actor.boss)), YES_NO),
    ...choice("dungeon", "Dungeon", rows, of((actor) => actor.dungeons), named(wiki.dungeons)),
    ...choice("immune", "Immune a", rows, of((actor) => actor.immune_to), byName(immunities)),
    ...choice("usa", "Usa la spell", rows, of((actor) => actor.spells), byName(named(wiki.spells))),
  ];
}

function statusFilters(rows: WikiRow[]): Filter<WikiRow>[] {
  const of = (read: (status: Status) => string[]) => (row: WikiRow) => (row.status ? read(row.status) : []);
  return [
    ...choice("segno", "Segno", rows, of((status) => [status.debuff ? "negativo" : "positivo"]),
      [option("positivo", "Positivo"), option("negativo", "Negativo")]),
    ...choice("dato", "Lo dà", rows, of((status) => [...(status.spells.length ? ["spell"] : []), ...(status.items.length ? ["oggetto"] : [])]),
      [option("spell", "Una spell"), option("oggetto", "Un oggetto")]),
  ];
}

/** The filters for a kind of entry, or for all of them. */
export function wikiFilters(wiki: Wiki, rows: WikiRow[], group: string, groups: readonly { key: string; name: string }[]): Filter<WikiRow>[] {
  const own = rows.filter((row) => !group || row.group === group);
  return [
    searchFilter<WikiRow>("Cerca", (row) => row.search),
    ...choice("tipo", "Tipo", rows, (row) => [row.group], groups.map((one) => option(one.key, one.name)), true),
    ...choice("slot", "Slot", own, (row) => (row.slot ? [row.slot] : []), named(wiki.slots), true),
    ...choice("tier", "Tier", own, (row) => (row.tier ? [String(row.tier)] : []), ["1", "2", "3"].map((tier) => option(tier, tier)), true),
    ...(ITEMS.includes(group as Group) ? itemFilters(wiki, own) : []),
    ...(group === "spell" ? spellFilters(wiki, own) : []),
    ...(group === "nemici" ? enemyFilters(wiki, own) : []),
    ...(group === "effetti" ? statusFilters(own) : []),
  ];
}

interface Order {
  key: string;
  label: string;
  value: (row: WikiRow) => number | undefined;
  down?: boolean;
  /** Said next to the name while the list is in this order. */
  note?: (value: number) => string;
}

const ORDERS: Order[] = [
  { key: "tier", label: "Tier", value: (row) => row.tier ?? undefined },
  { key: "danni", label: "Danni, dal più alto", value: (row) => row.item?.attack?.damage ?? row.actor?.attack?.damage, down: true, note: (value) => `${value} danni` },
  { key: "mana", label: "Mana, dal più basso", value: (row) => row.spell?.mana, note: (value) => `${value} mana` },
  { key: "ricarica", label: "Ricarica, dalla più breve", value: (row) => row.spell?.cooldown, note: (value) => `${value} s` },
  { key: "vita", label: "Vita, dalla più alta", value: (row) => row.actor?.stats.find((stat) => stat.key === "health")?.value, down: true, note: (value) => `${value} vita` },
  { key: "fama", label: "Fama, dalla più alta", value: (row) => row.actor?.fame, down: true, note: (value) => `${value} fama` },
];

/** The orders that some entry of these can be put in. */
export const ordersFor = (rows: WikiRow[]) => ORDERS.filter((order) => rows.some((row) => order.value(row) !== undefined));

/** `key` is "nome", one of the orders, or nothing: the order of the catalog. */
export function orderRows(rows: WikiRow[], key: string): { row: WikiRow; note: string }[] {
  const order = ORDERS.find((one) => one.key === key);
  const sorted = [...rows];
  if (key === "nome") sorted.sort((a, b) => a.name.localeCompare(b.name, "it", { numeric: true }));
  if (order) {
    const at = (row: WikiRow) => order.value(row) ?? (order.down ? -Infinity : Infinity);
    sorted.sort((a, b) => (order.down ? at(b) - at(a) : at(a) - at(b)) || a.name.localeCompare(b.name, "it"));
  }
  return sorted.map((row) => {
    const value = order?.value(row);
    return { row, note: value !== undefined && order?.note ? `${row.note} · ${order.note(value)}` : row.note };
  });
}
