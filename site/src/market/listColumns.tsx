// The columns of the list: only what the chosen view needs.

import { Link } from "react-router";
import type { Market } from "../data/types";
import { number, signed } from "../logic/format";
import { weekTrend, type Row, type ViewKey } from "../logic/marketRows";
import type { Column } from "../ui/DataTable";
import { Icon } from "../ui/Icon";
import { Change } from "./Change";
import { Spark } from "./Spark";

const price = (value: number | undefined) => (value === undefined ? <span className="none">—</span> : number(value));
const gain = (value: number | undefined) =>
  value === undefined ? <span className="none">—</span> : <span className={value < 0 ? "down" : "up"}>{signed(value)}</span>;

export function columnsFor(view: ViewKey, market: Market): Column<Row>[] {
  const name: Column<Row> = {
    key: "oggetto",
    name: "Oggetto",
    value: (row) => row.name,
    cell: (row) => (
      <Link className="ref" to={`/mercato/${row.item}?mercato=${market.key}`}>
        <Icon kind="items" name={row.item} scale={2} />
        <span>{row.name}</span>
      </Link>
    ),
  };
  if (view === "crea") {
    return [
      name,
      { key: "materiali", name: "Materiali", value: (row) => row.craft?.cost, cell: (row) => price(row.craft?.cost) },
      { key: "costa", name: "Lo vendi a", value: (row) => row.sell?.price, cell: (row) => price(row.sell?.price) },
      { key: "guadagno", name: "Guadagni", value: (row) => row.craft?.gain, cell: (row) => gain(row.craft?.gain) },
    ];
  }
  if (view === "rivendi") {
    return [
      name,
      { key: "costa", name: "Compri a", value: (row) => row.sell?.price, cell: (row) => price(row.sell?.price) },
      {
        key: "altrove",
        name: "Vendi a",
        value: (row) => row.resale?.sellAt,
        cell: (row) => (row.resale ? <>{number(row.resale.sellAt)} <span className="quantity">{row.resale.there.name}</span></> : price(undefined)),
      },
      { key: "guadagno", name: "Guadagni", value: (row) => row.resale?.gain, cell: (row) => gain(row.resale?.gain) },
    ];
  }
  return [
    name,
    { key: "costa", name: "Costa", value: (row) => row.sell?.price, cell: (row) => price(row.sell?.price) },
    { key: "comprano", name: "Te lo comprano a", value: (row) => row.buy?.price, cell: (row) => price(row.buy?.price) },
    { key: "daieri", name: "Da ieri", value: (row) => row.change, cell: (row) => <Change value={row.change} /> },
    { key: "venduti", name: "Venduti oggi", value: (row) => row.sold, cell: (row) => number(row.sold) },
    { key: "settimana", name: "7 giorni", value: (row) => weekTrend(row.spark), cell: (row) => <Spark values={row.spark} /> },
  ];
}
