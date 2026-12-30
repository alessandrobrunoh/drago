import { useDeferredValue, useMemo } from "react";
import { Link } from "react-router";
import type { Wiki } from "../data/types";
import { useWiki } from "../data/wiki";
import { buildEntries, entryPath, GROUPS, type Group } from "../logic/catalog";
import { applyFilters, readChosen } from "../logic/filters";
import { numbersFor } from "../logic/wikiColumns";
import { wikiFilters, wikiRows, type WikiRow } from "../logic/wikiFilters";
import { number } from "../logic/format";
import { DataTable, type Column } from "../ui/DataTable";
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
  const q = useDeferredValue(chosen.q ?? "");
  const found = applyFilters(rows, filters, { ...chosen, q });

  // Another type has other filters: the old ones must not stay in the address.
  const change = (changes: Record<string, string>, replace?: boolean) => {
    const gone = "tipo" in changes ? filters.filter((one) => !["q", "tipo"].includes(one.key)).map((one) => [one.key, ""]) : [];
    const order = "tipo" in changes ? { ordina: "", verso: "" } : {};
    set({ ...Object.fromEntries(gone), ...order, pagina: "", ...changes }, replace);
  };

  return (
    <div className="window">
      <h1>Wiki</h1>
      <FilterBar
        filters={filters}
        chosen={chosen}
        rows={rows}
        count={found.length}
        noun={["voce", "voci"]}
        onChange={change}
        resets="tipo"
      />
      {group ? (
        found.length > 0 && <Typed rows={found} all={rows.filter((row) => row.group === group)} name={GROUPS.find((one) => one.key === group)!.name} />
      ) : (
        GROUPS.map((one) => {
          const listed = found.filter((row) => row.group === one.key);
          if (listed.length === 0) return null;
          return (
            <section key={one.key}>
              <h2>{one.name}</h2>
              <ul className="entries">
                {listed.slice(0, FIRST).map((row) => (
                  <li key={`${row.kind}/${row.key}`}>
                    <Link to={entryPath(row.kind, row.key)}>
                      <span className="thumb"><Picture row={row} /></span>
                      <span className="name">{row.name}</span>
                      <span className="note">{row.note}</span>
                      {row.tier !== null && <span className={`tier tier-${row.tier}`}>Tier {row.tier}</span>}
                    </Link>
                  </li>
                ))}
              </ul>
              {listed.length > FIRST && (
                <button type="button" className="link" onClick={() => change({ tipo: one.key })}>
                  Mostra {all(one.key, listed.length)}
                </button>
              )}
            </section>
          );
        })
      )}
    </div>
  );
}

/** Shown of each sort of entry until one is chosen. */
const FIRST = 9;

const ALL: Record<Group, [article: "le" | "i", noun: string]> = {
  armi: ["le", "armi"], equipaggiamento: ["i", "pezzi di equipaggiamento"], materiali: ["i", "materiali e consumabili"],
  rune: ["le", "rune"], spell: ["le", "spell"], nemici: ["i", "nemici"], effetti: ["i", "effetti"],
  dungeon: ["i", "dungeon"], personaggi: ["i", "personaggi"],
};

function all(group: Group, count: number) {
  const [article, noun] = ALL[group];
  if (article === "le") return `tutte le ${count} ${noun}`;
  // "gli otto", "gli undici".
  return `tutti ${count === 11 || String(count).startsWith("8") ? "gli" : "i"} ${count} ${noun}`;
}

function Picture({ row }: { row: WikiRow }) {
  const figure = row.icon.kind === "actors" || row.icon.kind === "npcs";
  return <Icon kind={row.icon.kind} name={row.icon.key} scale={figure ? 1 : 2} />;
}

/** The entries of one sort, to be ordered by their numbers. */
function Typed({ rows, all, name }: { rows: WikiRow[]; all: WikiRow[]; name: string }) {
  const columns: Column<WikiRow>[] = [
    {
      key: "nome",
      name: "Nome",
      value: (row) => row.name,
      cell: (row) => (
        <Link className="ref entry" to={entryPath(row.kind, row.key)}>
          <span className="thumb"><Picture row={row} /></span>
          <span>{row.name}<span className="note">{row.note}</span></span>
        </Link>
      ),
    },
    ...numbersFor(all).map((stat): Column<WikiRow> => ({
      key: stat.key,
      name: stat.name,
      value: stat.of,
      cell: (row) => {
        const value = stat.of(row);
        const missing = value === null || value === undefined || (stat.noZero && value === 0);
        return missing ? <span className="none">—</span> : `${number(value!)}${stat.unit ?? ""}`;
      },
    })),
  ];
  return (
    <section>
      <h2>{name}</h2>
      <DataTable
        label={name}
        rows={rows}
        columns={columns}
        rowKey={(row) => `${row.kind}/${row.key}`}
        to={(row) => entryPath(row.kind, row.key)}
        size={20}
      />
    </section>
  );
}
