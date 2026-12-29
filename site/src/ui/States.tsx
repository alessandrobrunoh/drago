import { useEffect } from "react";
import { Link } from "react-router";
import type { Resource } from "../data/resource";
import { clock } from "../logic/format";

export function useTitle(title: string) {
  useEffect(() => {
    document.title = `${title}, Drago di Cenere`;
  }, [title]);
}

/** A page made of one window on the ground of a zone. */
export function Page({ zone, children }: { zone: string; children: React.ReactNode }) {
  return (
    <main className={`page ${zone}`} id="contenuto">
      <div className="page-wrap">{children}</div>
    </main>
  );
}

/** What to show until there is data. */
export function Waiting({ resource }: { resource: Resource<unknown> }) {
  if (!resource.error) return <p className="window state" role="status">Caricamento…</p>;
  return (
    <div className="window state" role="alert">
      <p>{resource.error.message}</p>
      <button className="button" type="button" onClick={resource.retry}>Riprova</button>
    </div>
  );
}

/** Said when a refresh failed and the old data is still on screen. */
export function Stale({ resource }: { resource: Resource<unknown> }) {
  return (
    <p className="stale" role="status">
      {resource.error && resource.at &&
        `Aggiornamento non riuscito: questi sono i dati delle ${clock(resource.at)}.`}
    </p>
  );
}

export function Unknown({ what, back, label }: { what: string; back: string; label: string }) {
  useTitle("Non trovato");
  return (
    <div className="window state">
      <h1>{what}</h1>
      <p><Link to={back}>{label}</Link></p>
    </div>
  );
}
