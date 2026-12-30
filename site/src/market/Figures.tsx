import { Link } from "react-router";
import type { Market } from "../data/types";
import { number } from "../logic/format";
import { headline, type Row } from "../logic/marketRows";
import { Tile } from "../ui/Tile";
import { Change } from "./Change";

/** The whole market at a glance. */
export function Figures({ market, rows }: { market: Market; rows: Row[] }) {
  const { sold, rise, fall } = headline(rows);
  const mover = (label: string, row: Row | undefined) => (
    <Tile
      label={label}
      value={row ? <Change value={row.change} /> : "—"}
      note={row ? <Link to={`/mercato/${row.item}?mercato=${market.key}`}>{row.name}</Link> : "nessuno"}
    />
  );
  return (
    <dl className="tiles big" aria-label={`${market.name} oggi`}>
      <Tile label="Venduti oggi" value={number(sold)} note="pezzi" />
      {mover("Sale di più", rise)}
      {mover("Scende di più", fall)}
    </dl>
  );
}
