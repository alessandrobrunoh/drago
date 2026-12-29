import { useDeferredValue, useMemo } from "react";
import { Link } from "react-router";
import type { Wiki } from "../data/types";
import { useWiki } from "../data/wiki";
import { buildEntries, entryPath, GROUPS } from "../logic/catalog";
import { applyFilters, readChosen } from "../logic/filters";
import { orderRows, ordersFor, wikiFilters, wikiRows } from "../logic/wikiFilters";
import { FilterBar } from "../ui/FilterBar";
import { Icon } from "../ui/Icon";
import { Page, Stale, useTitle, Waiting } from "../ui/States";
import { useQuery } from "../ui/useQuery";

export function WikiList() {
  useTitle("Wiki");
  const resource = useWiki();
  return (
    <Page zone="forest">
      {resource.data ? (
        <>
          <Stale resource={resource} />
          <Entries wiki={resource.data} />
        </>
      ) : (
        <Waiting resource={resource} />
      )}
    </Page>
  );
}

function Entries({ wiki }: { wiki: Wiki }) {
  const [params, set] = useQuery();
  const rows = useMemo(() => wikiRows(wiki, buildEntries(wiki)), [wiki]);
  // The type decides which other filters exist, so it is read first.
  const group = GROUPS.find((one) => one.key === params.get("tipo"))?.key ?? "";
  const filters = useMemo(() => wikiFilters(wiki, rows, group, GROUPS), [wiki, rows, group]);
  const chosen = readChosen(params, filters);
  const own = rows.filter((row) => !group || row.group === group);
  const orders = ordersFor(own);
  const asked = params.get("ordina") ?? "";
  const order = asked === "nome" || orders.some((one) => one.key === asked) ? asked : "";
  const q = useDeferredValue(chosen.q ?? "");
  const found = applyFilters(rows, filters, { ...chosen, q });

  // Another type has other filters: the old ones must not stay in the address.
  const change = (changes: Record<string, string>, replace?: boolean) => {
    const gone = "tipo" in changes ? filters.filter((one) => !["q", "tipo"].includes(one.key)).map((one) => [one.key, ""]) : [];
    set({ ...Object.fromEntries(gone), ...changes }, replace);
  };

  return (
    <div className="window">
      <h1>Wiki</h1>
      <FilterBar filters={filters} chosen={chosen} rows={rows} count={found.length} noun={["voce", "voci"]} onChange={change} />
      <label className="order">
        Ordina per
        <select value={order} onChange={(event) => set({ ordina: event.target.value })}>
          <option value="">Come nel catalogo</option>
          <option value="nome">Nome</option>
          {orders.map((one) => <option key={one.key} value={one.key}>{one.label}</option>)}
        </select>
      </label>

      {GROUPS.map((one) => {
        const listed = orderRows(found.filter((row) => row.group === one.key), order);
        if (listed.length === 0) return null;
        return (
          <section key={one.key}>
            <h2>{one.name}</h2>
            <ul className="entries">
              {listed.map(({ row, note }) => (
                <li key={`${row.kind}/${row.key}`}>
                  <Link to={entryPath(row.kind, row.key)}>
                    <span className="thumb"><Icon kind={row.icon.kind} name={row.icon.key} scale={row.icon.kind === "actors" || row.icon.kind === "npcs" ? 1 : 2} /></span>
                    <span className="name">{row.name}</span>
                    <span className="note">{note}</span>
                    {row.tier !== null && <span className={`tier tier-${row.tier}`}>Tier {row.tier}</span>}
                  </Link>
                </li>
              ))}
            </ul>
          </section>
        );
      })}
    </div>
  );
}
