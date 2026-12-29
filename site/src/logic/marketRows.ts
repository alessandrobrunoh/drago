// The rows of the list of a market.

import type { Item, Market, MarketOverview, MarketSummary, Wiki } from "../data/types";
import { craftGain, resaleGain, type Gain } from "./economy";
import { byName, choice, named, searchFilter, type Filter, type Option } from "./filters";

export interface Row extends MarketSummary {
  name: string;
  info: Item;
  sold: number;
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
    let resale: Row["resale"];
    for (const there of others) {
      const sellAt = overviews[there.key]?.items.find((one) => one.item === summary.item)?.buy?.price;
      const gain = resaleGain(summary.sell?.price, sellAt, there);
      if (gain && (!resale || gain.gain > resale.gain)) resale = { ...gain, there, sellAt: sellAt! };
    }
    return [{
      ...summary,
      name: info.full_name,
      info,
      sold: summary.day?.quantity ?? 0,
      craft: craftGain(info.recipe, summary.sell?.price, (item) => lowest.get(item), market),
      resale,
    }];
  });
}

/** How much the price moved over the seven days, to order by the small columns. */
export function weekTrend(spark: (number | null)[]): number | null {
  const sold = spark.filter((value) => value !== null);
  return sold.length > 1 ? sold.at(-1)! / sold[0]! - 1 : null;
}

/** The price a filter looks at: what it costs now, or what it last did. */
const priceOf = (row: Row) => row.sell?.price ?? row.last?.price;

const kindOf = (item: Item) =>
  item.slot === "weapon" ? "armi" : item.slot ? "equipaggiamento" : item.rune ? "rune" : "materiali";

const KINDS: Option[] = [
  { value: "armi", label: "Armi" },
  { value: "equipaggiamento", label: "Equipaggiamento" },
  { value: "materiali", label: "Materiali" },
  { value: "rune", label: "Rune" },
];

export function marketFilters(wiki: Wiki, rows: Row[]): Filter<Row>[] {
  const check = (key: string, label: string, test: (row: Row) => boolean): Filter<Row> => ({
    key, label, kind: "check", test,
  });
  const limit = (key: string, label: string, test: (row: Row, limit: number) => boolean): Filter<Row> => ({
    key, label, kind: "number", test: (row, value) => test(row, Number(value)),
  });
  return [
    searchFilter<Row>("Cerca", (row) => row.name),
    ...choice("tipo", "Tipo", rows, (row) => [kindOf(row.info)], KINDS, true),
    ...choice("tier", "Tier", rows, (row) => (row.info.tier ? [String(row.info.tier)] : []),
      ["1", "2", "3"].map((tier) => ({ value: tier, label: tier })), true),
    ...choice("slot", "Slot", rows, (row) => (row.info.slot ? [row.info.slot] : []), named(wiki.slots)),
    ...choice("ramo", "Ramo", rows, (row) => (row.info.category ? [row.info.category] : []), byName(named(wiki.categories))),
    limit("da", "Prezzo da", (row, least) => (priceOf(row) ?? -1) >= least),
    limit("a", "Prezzo fino a", (row, most) => (priceOf(row) ?? Infinity) <= most),
    check("invendita", "Si può comprare adesso", (row) => row.on_sale > 0),
    check("cercati", "Qualcuno lo cerca", (row) => row.wanted > 0),
    check("venduti", "Venduto oggi", (row) => row.sold > 0),
  ];
}

export type ViewKey = "tutto" | "venduti" | "crescita" | "calo" | "crea" | "rivendi";

export const VIEWS: { key: ViewKey; name: string; keeps: (row: Row) => boolean; sort: string; down: boolean }[] = [
  { key: "tutto", name: "Tutto", keeps: () => true, sort: "venduti", down: true },
  { key: "venduti", name: "I più venduti", keeps: (row) => row.sold > 0, sort: "venduti", down: true },
  { key: "crescita", name: "Sale", keeps: (row) => (row.change ?? 0) > 0, sort: "daieri", down: true },
  { key: "calo", name: "Scende", keeps: (row) => (row.change ?? 0) < 0, sort: "daieri", down: false },
  { key: "crea", name: "Crea e guadagna", keeps: (row) => (row.craft?.gain ?? 0) > 0, sort: "guadagno", down: true },
  { key: "rivendi", name: "Compra e rivendi", keeps: (row) => (row.resale?.gain ?? 0) > 0, sort: "guadagno", down: true },
];

/** The few figures of the whole market. */
export function headline(rows: Row[]) {
  const moved = rows.filter((row) => row.change !== null);
  const by = (sign: number) => moved.filter((row) => row.change! * sign > 0).sort((a, b) => (b.change! - a.change!) * sign)[0];
  return { sold: rows.reduce((sum, row) => sum + row.sold, 0), rise: by(1), fall: by(-1) };
}
