// Which words to show for what the data says.

import type { Item, Spell, Wiki } from "../data/types";
import { number, seconds } from "./format";

/** The server writes a value as the game does; a bare number gets its thousands. */
export const statText = (text: string) => (/^\d+$/.test(text) ? number(Number(text)) : text);

export const nameOf = (list: { key: string; name: string }[], key: string) =>
  list.find((one) => one.key === key)?.name ?? key;

/** What an item is, as its card in the game says. */
export function itemKind(wiki: Wiki, item: Item): string {
  if (item.slot) return nameOf(wiki.slots, item.slot);
  if (item.rune) return "Runa";
  return "Materiale o consumabile";
}

export const castTime = (value: number) => (value > 0 ? seconds(value) : "Immediato");

export function schoolName(spell: Spell): string {
  if (spell.runic) return "Runica";
  if (!spell.school) return "Abilità";
  // The server names a school as in "danni fisici".
  return `Danni ${spell.school.name}`;
}
