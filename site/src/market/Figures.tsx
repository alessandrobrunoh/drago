import { Link } from "react-router";
import type { Market } from "../data/types";
import { number } from "../logic/format";
import { headline, type Row } from "../logic/marketRows";
import { Tile } from "../ui/Tile";
import { Change } from "./Change";

/** The whole market at a glance. */
export function Figures({ market, rows }: { market: Market; rows: Row[] }) {
  const { value, sales, onSale, rise, fall } = headline(rows);
  const mover = (label: string, row: Row | undefined) => (
    <Tile
      label={label}
      value={row ? <Change value={row.change} /> : "—"}
      note={row ? <Link to={`/mercato/${row.item}?mercato=${market.key}`}>{row.name}</Link> : "nessuna"}
    />
  );
  return (
    <dl className="tiles" aria-label={`${market.name} nelle ultime 24 ore`}>
      <Tile label="Scambiato in 24 ore" value={number(value)} note="Gold" />
      <Tile label="Vendite in 24 ore" value={number(sales)} />
      <Tile label="Oggetti in vendita" value={number(onSale)} note="adesso" />
      {mover("Più in salita, 24 ore", rise)}
      {mover("Più in discesa, 24 ore", fall)}
    </dl>
  );
}
