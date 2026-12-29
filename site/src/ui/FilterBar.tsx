import { useState } from "react";
import { allOf, applyFilters, type Chosen, type Filter } from "../logic/filters";
import { number } from "../logic/format";
import { Dropdown } from "./Dropdown";

interface Props<T> {
  filters: Filter<T>[];
  chosen: Chosen;
  /** All the rows, before the filters. */
  rows: T[];
  /** How many are shown. */
  count: number;
  /** One and many of what is counted. */
  noun: [string, string];
  onChange: (changes: Record<string, string>, replace?: boolean) => void;
  /** A filter whose change drops the others, but for the search. */
  resets?: string;
}

export function FilterBar<T>({ filters, chosen, rows, count, noun, onChange, resets }: Props<T>) {
  // On a phone the filters wait behind a button.
  const [open, setOpen] = useState(false);
  const active = filters.filter((filter) => chosen[filter.key]);
  const more = filters.filter((filter) => !filter.main);
  const hidden = active.filter((filter) => !filter.main).length;
  const clear = () => onChange(Object.fromEntries(filters.map((filter) => [filter.key, ""])));
  const said = (filter: Filter<T>) => {
    if (filter.kind === "check") return filter.label;
    const value = chosen[filter.key]!;
    return `${filter.label}: ${filter.options?.find((option) => option.value === value)?.label ?? value}`;
  };
  // Which filter, taken away alone, would give something back.
  const guilty =
    count === 0
      ? active.filter((filter) => applyFilters(rows, filters, { ...chosen, [filter.key]: "" }).length > 0)
      : [];

  // What each option of a filter would give, with the others as they are.
  const counter = (filter: Filter<T>) => {
    let base: T[] | undefined;
    return (value: string) => {
      const others = filter.key === resets ? { q: chosen.q ?? "" } : { ...chosen, [filter.key]: "" };
      base ??= applyFilters(rows, filters, others);
      return value ? base.filter((row) => filter.test(row, value)).length : base.length;
    };
  };

  const field = (filter: Filter<T>) =>
    filter.kind === "select" ? (
      <Dropdown
        key={filter.key}
        label={filter.label}
        value={chosen[filter.key] ?? ""}
        options={[{ value: "", label: allOf(filter.label) }, ...filter.options!]}
        onChange={(value) => onChange({ [filter.key]: value })}
        count={counter(filter)}
      />
    ) : (
      <Field key={filter.key} filter={filter} value={chosen[filter.key] ?? ""} onChange={onChange} />
    );

  return (
    <div className="filtering">
      <button type="button" className="filters-toggle" aria-expanded={open} onClick={() => setOpen(!open)}>
        Filtri{active.length > 0 && ` (${active.length})`} <span aria-hidden="true">{open ? "▲" : "▼"}</span>
      </button>
      <div className={open ? "filter-panel open" : "filter-panel"}>
      <form className="filters" role="search" onSubmit={(event) => event.preventDefault()}>
        {filters.filter((filter) => filter.main).map(field)}
      </form>
      {more.length > 0 && (
        <details className="more">
          <summary>Altri filtri{hidden > 0 && ` (${hidden} ${hidden === 1 ? "attivo" : "attivi"})`}</summary>
          <form className="filters" onSubmit={(event) => event.preventDefault()}>{more.map(field)}</form>
        </details>
      )}
      </div>
      {active.length > 0 && (
        <ul className="chips" aria-label="Filtri attivi">
          {active.map((filter) => (
            <li key={filter.key}>
              <button type="button" className="chip" onClick={() => onChange({ [filter.key]: "" })}>
                {said(filter)} <span aria-hidden="true">×</span>
                <span className="hidden">, togli</span>
              </button>
            </li>
          ))}
          <li><button type="button" className="link" onClick={clear}>Azzera filtri</button></li>
        </ul>
      )}
      <p className="count" role="status">{count === 1 ? `1 ${noun[0]}` : `${number(count)} ${noun[1]}`}</p>
      {count === 0 && active.length > 0 && (
        <p>
          {guilty.length > 0
            ? `Niente con questi filtri insieme. Prova a togliere ${guilty.map((filter) => `«${said(filter)}»`).join(" oppure ")}.`
            : "Niente con questi filtri. Azzerali e riparti."}
        </p>
      )}
    </div>
  );
}

function Field<T>({ filter, value, onChange }: { filter: Filter<T>; value: string; onChange: Props<T>["onChange"] }) {
  const put = (next: string, replace?: boolean) => onChange({ [filter.key]: next }, replace);
  if (filter.kind === "check") {
    return (
      <label className="check">
        <input type="checkbox" checked={value === "si"} onChange={(event) => put(event.target.checked ? "si" : "")} />
        {filter.label}
      </label>
    );
  }
  return (
    <label className={filter.kind === "search" ? "wide" : undefined}>
      {filter.label}
      <input
        type={filter.kind}
        min={filter.kind === "number" ? 0 : undefined}
        value={value}
        onChange={(event) => put(event.target.value, true)}
      />
    </label>
  );
}
