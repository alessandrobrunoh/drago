import { useDeferredValue, useMemo } from "react";
import { Link, useSearchParams } from "react-router";
import type { Wiki } from "../data/types";
import { useWiki } from "../data/wiki";
import { buildEntries, entryPath, filterEntries, GROUPS } from "../logic/catalog";
import { Icon } from "../ui/Icon";
import { Page, Stale, useTitle, Waiting } from "../ui/States";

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
  const [params, setParams] = useSearchParams();
  const filters = {
    q: params.get("q") ?? "",
    group: params.get("tipo") ?? "",
    slot: params.get("slot") ?? "",
    tier: params.get("tier") ?? "",
  };
  const q = useDeferredValue(filters.q);
  const entries = useMemo(() => buildEntries(wiki), [wiki]);
  const found = useMemo(
    () => filterEntries(entries, { q, group: filters.group, slot: filters.slot, tier: filters.tier }),
    [entries, q, filters.group, filters.slot, filters.tier],
  );

  const set = (name: string, value: string) => {
    setParams(
      (old) => {
        const next = new URLSearchParams(old);
        if (value) next.set(name, value);
        else next.delete(name);
        return next;
      },
      { replace: true },
    );
  };

  return (
    <div className="window">
      <h1>Wiki</h1>
      <form className="filters" role="search" onSubmit={(event) => event.preventDefault()}>
        <label className="wide">
          Cerca
          <input type="search" value={filters.q} onChange={(event) => set("q", event.target.value)} />
        </label>
        <label>
          Tipo
          <select value={filters.group} onChange={(event) => set("tipo", event.target.value)}>
            <option value="">Tutto</option>
            {GROUPS.map((group) => <option key={group.key} value={group.key}>{group.name}</option>)}
          </select>
        </label>
        <label>
          Slot
          <select value={filters.slot} onChange={(event) => set("slot", event.target.value)}>
            <option value="">Tutti</option>
            {wiki.slots.map((slot) => <option key={slot.key} value={slot.key}>{slot.name}</option>)}
          </select>
        </label>
        <label>
          Tier
          <select value={filters.tier} onChange={(event) => set("tier", event.target.value)}>
            <option value="">Tutti</option>
            {["1", "2", "3"].map((tier) => <option key={tier} value={tier}>{tier}</option>)}
          </select>
        </label>
      </form>

      <p className="count" role="status">{found.length === 1 ? "1 voce" : `${found.length} voci`}</p>

      {found.length === 0 && (
        <p>
          Nessuna voce con questi filtri.{" "}
          <button className="link" type="button" onClick={() => setParams({}, { replace: true })}>Azzera i filtri</button>
        </p>
      )}

      {GROUPS.map((group) => {
        const rows = found.filter((entry) => entry.group === group.key);
        if (rows.length === 0) return null;
        return (
          <section key={group.key}>
            <h2>{group.name}</h2>
            <ul className="entries">
              {rows.map((entry) => (
                <li key={`${entry.kind}/${entry.key}`}>
                  <Link to={entryPath(entry.kind, entry.key)}>
                    <span className="thumb"><Icon kind={entry.icon.kind} name={entry.icon.key} scale={entry.icon.kind === "actors" || entry.icon.kind === "npcs" ? 1 : 2} /></span>
                    <span className="name">{entry.name}</span>
                    <span className="note">{entry.note}</span>
                    {entry.tier !== null && <span className={`tier tier-${entry.tier}`}>Tier {entry.tier}</span>}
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
