import { Link } from "react-router";
import type { Market } from "../data/types";
import { sortRows, SORTS, type Row, type SortKey, type ViewKey } from "../logic/marketRows";
import { Icon } from "../ui/Icon";
import { SortHeader } from "../ui/SortHeader";
import { columnsFor } from "./columns";

interface Props {
  market: Market;
  rows: Row[];
  view: ViewKey;
  sort: SortKey;
  down: boolean;
  onSort: (sort: SortKey, down: boolean) => void;
}

export function MarketTable({ market, rows, view, sort, down, onSort }: Props) {
  const columns = columnsFor(view);
  const sortable = [{ name: "Oggetto", sort: "nome" as SortKey }, ...columns.filter((one) => one.sort)];
  return (
    <>
      {/* On a phone there are no heads to press. */}
      <div className="sort-select">
        <label>
          Ordina per
          <select value={sort} onChange={(event) => onSort(event.target.value as SortKey, event.target.value !== "nome")}>
            {sortable.map((one) => <option key={one.sort} value={one.sort}>{one.sort === "nome" ? "Nome" : one.name}</option>)}
          </select>
        </label>
        <button type="button" className="link" onClick={() => onSort(sort, !down)}>
          {down ? "▼ dal più alto" : "▲ dal più basso"}
        </button>
      </div>
      <table className="data market">
        <caption className="hidden">Prezzi in Gold: {market.name}, in ordine di {SORTS[sort].name}</caption>
        <thead>
          <tr>
            <SortHeader name="Oggetto" active={sort === "nome"} down={down} onSort={(next) => onSort("nome", next)} />
            {columns.map((column) =>
              column.sort ? (
                // Numbers are looked at from the highest first.
                <SortHeader key={column.name} name={column.name} active={sort === column.sort} down={down} onSort={(next) => onSort(column.sort!, sort === column.sort ? next : true)} />
              ) : (
                <th key={column.name} scope="col">{column.name}</th>
              ),
            )}
          </tr>
        </thead>
        <tbody>
          {sortRows(rows, sort, down).map((row) => (
            <tr key={row.item}>
              <th scope="row">
                <Link className="ref" to={`/mercato/${row.item}?mercato=${market.key}`}>
                  <Icon kind="items" name={row.item} scale={2} />
                  <span>{row.name}</span>
                </Link>
              </th>
              {columns.map((column) => <td key={column.name} data-label={column.name}>{column.cell(row)}</td>)}
            </tr>
          ))}
        </tbody>
      </table>
    </>
  );
}
