// A filter of a list: what it asks, and which rows pass it. The chosen values
// live in the address of the page, so that a filtered list can be shared.

import { fold, matches, type IconKind } from "./catalog";

export interface Option {
  value: string;
  label: string;
  icon?: { kind: IconKind; name: string };
}

/** The word for every option, agreeing with the name of the filter. */
export const allOf = (label: string) => (["Rarità", "Runa", "Scuola", "Runica", "Usa la spell"].includes(label) ? "Tutte" : "Tutti");

export interface Filter<T> {
  key: string;
  label: string;
  kind: "search" | "select" | "number" | "check";
  /** Always in sight; the others are under "Altri filtri". */
  main?: boolean;
  options?: Option[];
  test: (row: T, value: string) => boolean;
}

/** The chosen values. */
export type Chosen = Record<string, string>;

/** What the address asks, without what no filter knows. */
export function readChosen<T>(params: URLSearchParams, filters: Filter<T>[]): Chosen {
  const chosen: Chosen = {};
  for (const filter of filters) {
    const value = params.get(filter.key) ?? "";
    const known =
      value !== "" &&
      (filter.kind === "search" ||
        (filter.kind === "number" && Number.isFinite(Number(value)) && Number(value) >= 0) ||
        (filter.kind === "check" && value === "si") ||
        (filter.kind === "select" && filter.options!.some((option) => option.value === value)));
    if (known) chosen[filter.key] = value;
  }
  return chosen;
}

export function applyFilters<T>(rows: T[], filters: Filter<T>[], chosen: Chosen): T[] {
  const active = filters.filter((filter) => chosen[filter.key]);
  return rows.filter((row) => active.every((filter) => filter.test(row, chosen[filter.key]!)));
}

export function searchFilter<T>(label: string, text: (row: T) => string): Filter<T> {
  return { key: "q", label, kind: "search", main: true, test: (row, value) => matches(fold(text(row)), value) };
}

/**
 * A choice whose options are what the rows have: none is offered that no row
 * has. `names` gives the order and the words of the options.
 */
export function choice<T>(
  key: string,
  label: string,
  rows: T[],
  values: (row: T) => string[],
  names: Option[],
  main?: boolean,
): Filter<T>[] {
  const present = new Set(rows.flatMap(values));
  const options = names.filter((name) => present.has(name.value));
  if (options.length === 0) return [];
  return [{ key, label, kind: "select", main, options, test: (row, value) => values(row).includes(value) }];
}

export const YES_NO: Option[] = [
  { value: "si", label: "Sì" },
  { value: "no", label: "No" },
];
export const yesNo = (value: boolean) => [value ? "si" : "no"];

export const named = (list: { key: string; name: string }[]): Option[] =>
  list.map((one) => ({ value: one.key, label: one.name }));

export const byName = (options: Option[]) => [...options].sort((a, b) => a.label.localeCompare(b.label, "it"));
