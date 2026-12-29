import { Link } from "react-router";
import type { Item, Market, MarketOverview, Wiki } from "../data/types";
import { number, rounded } from "../logic/format";
import { Table } from "../wiki/parts";

/** The same item in each market, side by side. */
export function Compare(props: { wiki: Wiki; item: Item; market: Market; overviews: Record<string, MarketOverview> }) {
  const { wiki, item, market, overviews } = props;
  const rows = wiki.markets.map((one) => ({
    market: one,
    summary: overviews[one.key]?.items.find((row) => row.item === item.key),
  }));
  const offered = rows.flatMap((row) => (row.summary?.sell ? [{ market: row.market, price: row.summary.sell.price }] : []));
  const lowest = Math.min(...offered.map((one) => one.price));
  const cheapest = offered.filter((one) => one.price === lowest);
  const value = (price: number | null | undefined) => (price === null || price === undefined ? "—" : number(price));
  return (
    <>
      <p>
        {offered.length === 0
          ? "Adesso non è in vendita in nessun mercato."
          : cheapest.length > 1
            ? `Il prezzo più basso, ${number(lowest)} Gold, è lo stesso nei mercati che lo vendono.`
            : `Adesso costa meno al ${cheapest[0]!.market.name}: ${number(lowest)} Gold.`}
      </p>
      <Table
        label="Confronto tra i mercati"
        stack
        head={["Mercato", "Si vende a", "Si compra a", "Ultimo", "Media 7 giorni"]}
        rows={rows.map(({ market: one, summary }) => [
          one.key === market.key ? <strong>{one.name}</strong> : <Link to={`/mercato/${item.key}?mercato=${one.key}`}>{one.name}</Link>,
          value(summary?.sell?.price),
          value(summary?.buy?.price),
          value(summary?.last?.price),
          summary?.week ? rounded(summary.week.average) : "—",
        ])}
      />
    </>
  );
}
