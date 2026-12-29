// The rows of the list of a market, with what an economist wants to know.

import type { Item, Market, MarketOverview, MarketSummary, Wiki } from "../data/types";
import { craftGain, resaleGain, type Gain } from "./economy";
import { byName, choice, named, searchFilter, YES_NO, yesNo, type Filter, type Option } from "./filters";

export interface Row extends MarketSummary {
  name: string;
  info: Item;
  spread: number | null;
  /** Of the price of who sells. */
  spreadPercent: number | null;
  sold: number;
  value: number;
  craft: Gain | undefined;
  /** Bought here and sold to the other market. */
  resale: (Gain & { there: Market; sellAt: number }) | undefined;
}

export function buildRows(wiki: Wiki, market: Market, overviews: Record<string, MarketOverview>): Row[] {
  const here = overviews[market.key]!;
  const lowest = new Map(here.items.map((one) => [one.item, one.sell?.price]));
  const others = wiki.markets.filter((one) => one.key !== market.key);
  return here.items.flatMap((summary) => {
    // An item the wiki does not know has no name to show.
    const info = wiki.items.find((one) => one.key === summary.item);
    if (!info) return [];
    const { sell, buy } = summary;
    const spread = sell && buy ? sell.price - buy.price : null;
    let resale: Row["resale"];
    for (const there of others) {
      const sellAt = overviews[there.key]?.items.find((one) => one.item === summary.item)?.buy?.price;
      const gain = resaleGain(sell?.price, sellAt, there);
      if (gain && (!resale || gain.gain > resale.gain)) resale = { ...gain, there, sellAt: sellAt! };
    }
    return [{
      ...summary,
      name: info.full_name,
      info,
      spread,
      spreadPercent: spread === null ? null : (spread / sell!.price) * 100,
      sold: summary.day?.quantity ?? 0,
      value: summary.day?.turnover ?? 0,
      craft: craftGain(info.recipe, sell?.price, (item) => lowest.get(item), market),
      resale,
    }];
  });
}

/** The price a filter or a sort looks at: what it costs now, or what it last did. */
export const priceOf = (row: Row) => row.sell?.price ?? row.last?.price;

const trend = (row: Row) => (row.change === null ? [] : [row.change > 0 ? "su" : row.change < 0 ? "giu" : "stabile"]);

const kindOf = (item: Item) =>
  item.slot === "weapon" ? "armi" : item.slot ? "equipaggiamento" : item.rune ? "rune" : "materiali";

const KINDS: Option[] = [
  { value: "armi", label: "Armi" },
  { value: "equipaggiamento", label: "Equipaggiamento" },
  { value: "materiali", label: "Materiali e consumabili" },
  { value: "rune", label: "Rune" },
];

export function marketFilters(wiki: Wiki, rows: Row[]): Filter<Row>[] {
  const check = (key: string, label: string, test: (row: Row) => boolean): Filter<Row> => ({
    key, label, kind: "check", test,
  });
  const limit = (key: string, label: string, test: (row: Row, limit: number) => boolean, main?: boolean): Filter<Row> => ({
    key, label, kind: "number", main, test: (row, value) => test(row, Number(value)),
  });
  return [
    searchFilter<Row>("Cerca un oggetto", (row) => row.name),
    ...choice("tipo", "Tipo", rows, (row) => [kindOf(row.info)], KINDS, true),
    ...choice("slot", "Slot", rows, (row) => (row.info.slot ? [row.info.slot] : []), named(wiki.slots)),
    ...choice("tier", "Tier", rows, (row) => (row.info.tier ? [String(row.info.tier)] : []),
      ["1", "2", "3"].map((tier) => ({ value: tier, label: tier }))),
    ...choice("ramo", "Ramo", rows, (row) => (row.info.category ? [row.info.category] : []), byName(named(wiki.categories))),
    ...choice("runico", "Runico", rows, (row) => yesNo(row.info.runic), YES_NO),
    ...choice("fattura", "Materiale o prodotto", rows, (row) => [row.info.recipe.length || row.info.slot ? "prodotto" : "materiale"],
      [{ value: "materiale", label: "Materiali" }, { value: "prodotto", label: "Prodotti finiti" }]),
    ...choice("andamento", "Andamento nelle 24 ore", rows, trend,
      [{ value: "su", label: "In salita" }, { value: "giu", label: "In discesa" }, { value: "stabile", label: "Stabile" }], true),
    limit("da", "Prezzo da", (row, least) => (priceOf(row) ?? -1) >= least),
    limit("a", "Prezzo fino a", (row, most) => (priceOf(row) ?? Infinity) <= most),
    limit("spread", "Spread massimo %", (row, most) => row.spreadPercent !== null && row.spreadPercent <= most),
    check("invendita", "In vendita adesso", (row) => row.on_sale > 0),
    check("cercati", "Cercati adesso", (row) => row.wanted > 0),
    check("venduti", "Venduti nelle 24 ore", (row) => row.sold > 0),
  ];
}

export type ViewKey = "tutto" | "venduti" | "crescita" | "calo" | "crea" | "rivendi";

export const VIEWS: { key: ViewKey; name: string; keeps: (row: Row) => boolean; sort: SortKey; down: boolean }[] = [
  { key: "tutto", name: "Tutto", keeps: () => true, sort: "nome", down: false },
  { key: "venduti", name: "Più venduti", keeps: (row) => row.sold > 0, sort: "venduti", down: true },
  { key: "crescita", name: "In crescita", keeps: (row) => (row.change ?? 0) > 0, sort: "variazione", down: true },
  { key: "calo", name: "In calo", keeps: (row) => (row.change ?? 0) < 0, sort: "variazione", down: false },
  { key: "crea", name: "Conviene crearlo", keeps: (row) => (row.craft?.gain ?? 0) > 0, sort: "guadagno", down: true },
  { key: "rivendi", name: "Conviene rivenderlo", keeps: (row) => (row.resale?.gain ?? 0) > 0, sort: "rivendita", down: true },
];

export const SORTS = {
  nome: { name: "Oggetto", of: (row: Row) => row.name },
  vendita: { name: "Si vende a", of: (row: Row) => row.sell?.price },
  acquisto: { name: "Si compra a", of: (row: Row) => row.buy?.price },
  spread: { name: "Spread", of: (row: Row) => row.spreadPercent },
  ultimo: { name: "Ultimo", of: (row: Row) => row.last?.price },
  variazione: { name: "24 ore", of: (row: Row) => row.change },
  venduti: { name: "Venduti", of: (row: Row) => row.sold },
  valore: { name: "Valore", of: (row: Row) => row.value },
  costo: { name: "Materiali", of: (row: Row) => row.craft?.cost },
  guadagno: { name: "Guadagno", of: (row: Row) => row.craft?.percent },
  rivendita: { name: "Guadagno", of: (row: Row) => row.resale?.percent },
} satisfies Record<string, { name: string; of: (row: Row) => string | number | null | undefined }>;

export type SortKey = keyof typeof SORTS;

/** Rows without the value stay at the bottom, whichever the direction. */
export function sortRows(rows: Row[], key: SortKey, down: boolean): Row[] {
  const { of } = SORTS[key];
  return [...rows].sort((a, b) => {
    const x = of(a) ?? null;
    const y = of(b) ?? null;
    if (x === null || y === null) return Number(x === null) - Number(y === null);
    const order = typeof x === "string" ? x.localeCompare(y as string, "it", { numeric: true }) : x - (y as number);
    return (down ? -order : order) || a.name.localeCompare(b.name, "it");
  });
}

/** The few figures of the whole market. */
export function headline(rows: Row[]) {
  const moved = rows.filter((row) => row.change !== null);
  const by = (sign: number) => moved.filter((row) => row.change! * sign > 0).sort((a, b) => (b.change! - a.change!) * sign)[0];
  return {
    value: rows.reduce((sum, row) => sum + row.value, 0),
    sales: rows.reduce((sum, row) => sum + (row.day?.trades ?? 0), 0),
    onSale: rows.filter((row) => row.on_sale > 0).length,
    rise: by(1),
    fall: by(-1),
  };
}
