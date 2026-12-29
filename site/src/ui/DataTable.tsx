import { useRef } from "react";
import { useNavigate } from "react-router";
import { compare, paging, SIZES } from "../logic/paging";
import { Dropdown } from "./Dropdown";
import { Pager } from "./Pager";
import { useQuery } from "./useQuery";

export interface Column<T> {
  key: string;
  name: string;
  /** What the column orders by. */
  value: (row: T) => string | number | null | undefined;
  cell: (row: T) => React.ReactNode;
  /** The first column names the row and stands on the left. */
  className?: string;
}

interface Props<T> {
  label: string;
  rows: T[];
  columns: Column<T>[];
  rowKey: (row: T, index: number) => React.Key;
  /** Where a row leads. The link inside it stays the target for the keyboard. */
  to?: (row: T) => string;
  /** Starts the names of page, size and order in the address. */
  prefix?: string;
  sort?: { key: string; down: boolean };
  size?: (typeof SIZES)[number];
  /** Below which width each row becomes a card. */
  cards?: "wide" | "narrow";
}

/** Every long table of the site: ordered by any column, a page at a time. */
export function DataTable<T>(props: Props<T>) {
  const { label, rows, columns, rowKey, to, prefix = "", size = 10, cards = "narrow" } = props;
  const [params, set] = useQuery();
  const navigate = useNavigate();
  const top = useRef<HTMLDivElement>(null);
  const name = { page: `${prefix}pagina`, size: `${prefix}righe`, sort: `${prefix}ordina`, way: `${prefix}verso` };

  const first = props.sort ?? { key: columns[0]!.key, down: false };
  const column = columns.find((one) => one.key === params.get(name.sort));
  const sorted = column ?? columns.find((one) => one.key === first.key) ?? columns[0]!;
  const way = params.get(name.way);
  const down = way === "giu" ? true : way === "su" ? false : column ? false : first.down;
  const ordered = [...rows].sort(
    (a, b) => compare(sorted.value(a), sorted.value(b), down) || compare(columns[0]!.value(a), columns[0]!.value(b), false),
  );

  const chosen = SIZES.find((one) => String(one) === params.get(name.size)) ?? size;
  const { page, pages, from, to: until } = paging(rows.length, params.get(name.page), chosen);

  const order = (key: string, nextDown: boolean) =>
    set({ [name.sort]: key, [name.way]: nextDown ? "giu" : "su", [name.page]: "" });
  // Names start from the first letter, numbers from the highest.
  const press = (key: string) => order(key, key === sorted.key ? !down : key !== columns[0]!.key);
  const move = (changes: Record<string, string>) => {
    set(changes);
    top.current!.focus({ preventScroll: true });
    top.current!.scrollIntoView({ block: "start" });
  };
  const open = (row: T) => (event: React.MouseEvent) => {
    const onControl = (event.target as Element).closest("a, button, input, select");
    if (!onControl && !window.getSelection()?.toString()) void navigate(to!(row));
  };

  return (
    <div ref={top} className="datatable" tabIndex={-1} role="group" aria-label={label}>
      {rows.length > 1 && (
        // On a phone there are no heads to press.
        <div className={`sort-select ${cards}`}>
          <Dropdown
            className="inline"
            label="Ordina per"
            value={sorted.key}
            options={columns.map((one) => ({ value: one.key, label: one.name }))}
            onChange={(key) => order(key, key !== columns[0]!.key)}
          />
          <button type="button" className="way" onClick={() => order(sorted.key, !down)}>
            {down ? "▼ dal più alto" : "▲ dal più basso"}
          </button>
        </div>
      )}
      <table className={`data cards-${cards}`}>
        <caption className="hidden">{label}</caption>
        <thead>
          <tr>
            {columns.map((one) => (
              <th key={one.key} scope="col" className={one.className} aria-sort={one === sorted ? (down ? "descending" : "ascending") : undefined}>
                <button type="button" className="sort" onClick={() => press(one.key)}>
                  {one.name}
                  <span className="arrow" aria-hidden="true">{one === sorted ? (down ? "▼" : "▲") : ""}</span>
                </button>
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {ordered.slice(from, until).map((row, index) => (
            <tr key={rowKey(row, from + index)} className={to ? "opens" : undefined} onClick={to ? open(row) : undefined}>
              {columns.map((one, place) =>
                place === 0 && to ? (
                  <th key={one.key} scope="row" className={one.className}>{one.cell(row)}</th>
                ) : (
                  <td key={one.key} className={one.className} data-label={one.name}>{one.cell(row)}</td>
                ),
              )}
            </tr>
          ))}
        </tbody>
      </table>
      <Pager
        total={rows.length}
        page={page}
        pages={pages}
        from={from}
        to={until}
        size={chosen}
        onPage={(next) => move({ [name.page]: next === 1 ? "" : String(next) })}
        onSize={(next) => move({ [name.size]: next === size ? "" : String(next), [name.page]: "" })}
      />
    </div>
  );
}
