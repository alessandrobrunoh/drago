// The numbers worth ordering each kind of entry by.

import type { WikiRow } from "./wikiFilters";

export interface Stat {
  key: string;
  name: string;
  of: (row: WikiRow) => number | null | undefined;
  /** How the number is written, if not as it is. */
  unit?: string;
  /** Zero means that there is none. */
  noZero?: boolean;
}

const stat = (row: WikiRow, key: string) => row.actor?.stats.find((one) => one.key === key)?.value;

const NUMBERS: Stat[] = [
  { key: "tier", name: "Tier", of: (row) => row.tier },
  { key: "danni", name: "Danni", of: (row) => row.item?.attack?.damage ?? row.actor?.attack?.damage },
  { key: "mana", name: "Mana", of: (row) => row.spell?.mana, noZero: true },
  { key: "ricarica", name: "Ricarica", of: (row) => row.spell?.cooldown, unit: " s" },
  { key: "distanza", name: "Distanza", of: (row) => row.spell?.range, noZero: true },
  { key: "vita", name: "Vita", of: (row) => stat(row, "health") },
  { key: "fama", name: "Fama", of: (row) => row.actor?.fame },
  { key: "durata", name: "Dura", of: (row) => row.status?.duration || undefined, unit: " s" },
];

/** The numbers that some entry of these has. */
export const numbersFor = (rows: WikiRow[]) => NUMBERS.filter((one) => rows.some((row) => (one.of(row) ?? null) !== null));
