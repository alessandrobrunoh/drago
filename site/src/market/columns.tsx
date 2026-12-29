// The columns of the list, which depend on the view chosen.

import { gold, moment, number, rounded, signed } from "../logic/format";
import type { Row, SortKey, ViewKey } from "../logic/marketRows";
import { SORTS } from "../logic/marketRows";
import { Change } from "./Change";
import { Sparkline } from "./Sparkline";

export interface Column {
  name: string;
  /** Without one the column does not order the table. */
  sort?: SortKey;
  cell: (row: Row) => React.ReactNode;
}

const none = <span className="none">—</span>;
const column = (sort: SortKey, cell: Column["cell"], name: string = SORTS[sort].name): Column => ({ name, sort, cell });

const price = (value: number | undefined | null, quantity?: number) =>
  value === undefined || value === null ? none : (
    <>
      {number(value)}
      {quantity !== undefined && <span className="quantity"> × {number(quantity)}</span>}
    </>
  );

function gain(value: { gain: number; percent: number } | undefined) {
  if (!value) return none;
  return (
    <span className={value.gain > 0 ? "up" : value.gain < 0 ? "down" : undefined}>
      {signed(value.gain)} <span className="quantity">({signed(Math.round(value.percent))}%)</span>
    </span>
  );
}

const sell = column("vendita", (row) => price(row.sell?.price, row.sell?.quantity));
const sold = column("venduti", (row) => number(row.sold));

export function columnsFor(view: ViewKey): Column[] {
  if (view === "crea") {
    return [
      sell,
      column("costo", (row) => price(row.craft?.cost)),
      column("guadagno", (row) => gain(row.craft)),
      sold,
    ];
  }
  if (view === "rivendi") {
    return [
      column("vendita", (row) => price(row.sell?.price), "Compri qui a"),
      { name: "Vendi a", cell: (row) => (row.resale ? <>{number(row.resale.sellAt)} <span className="quantity">{row.resale.there.name}</span></> : none) },
      column("rivendita", (row) => gain(row.resale)),
      sold,
    ];
  }
  return [
    sell,
    column("acquisto", (row) => price(row.buy?.price, row.buy?.quantity)),
    column("spread", (row) =>
      row.spread === null ? none : <>{number(row.spread)} <span className="quantity">({rounded(row.spreadPercent!)}%)</span></>,
    ),
    column("ultimo", (row) =>
      row.last ? <span title={`${gold(row.last.price)}, ${moment(row.last.at)}`}>{number(row.last.price)}</span> : none,
    ),
    column("variazione", (row) => <Change value={row.change} />),
    sold,
    column("valore", (row) => number(row.value)),
    { name: "7 giorni", cell: (row) => <Sparkline values={row.spark} /> },
  ];
}
