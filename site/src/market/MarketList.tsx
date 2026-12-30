import { useDeferredValue, useMemo } from "react";
import { useOverviews } from "../data/markets";
import type { Market, MarketOverview, Wiki } from "../data/types";
import { applyFilters, readChosen } from "../logic/filters";
import { buildRows, marketFilters, VIEWS } from "../logic/marketRows";
import { DataTable } from "../ui/DataTable";
import { FilterBar } from "../ui/FilterBar";
import { Page, Stale, Unknown, useTitle, Waiting } from "../ui/States";
import { useQuery } from "../ui/useQuery";
import { Figures } from "./Figures";
import { columnsFor } from "./listColumns";
import { MarketChoice, useMarket, WithWiki } from "./shared";

export function MarketList() {
  useTitle("Mercato");
  return (
    <Page zone="city">
      <WithWiki>{(wiki) => <Chosen wiki={wiki} />}</WithWiki>
    </Page>
  );
}

function Chosen({ wiki }: { wiki: Wiki }) {
  const { asked, market } = useMarket(wiki);
  const overviews = useOverviews(wiki);
  if (wiki.markets.length === 0) return <p className="window state">Non ci sono mercati.</p>;
  if (!market) return <Unknown what="Questo mercato non esiste" back="/mercato" label="Vai al mercato" />;
  return (
    <div className="window">
      <h1>Mercato</h1>
      <p>Qui si guarda soltanto: si compra e si vende nel gioco.</p>
      <MarketChoice wiki={wiki} chosen={asked} path="/mercato" />
      {overviews.data ? (
        <>
          <Stale resource={overviews} />
          <Offers wiki={wiki} market={market} overviews={overviews.data} />
        </>
      ) : (
        <Waiting resource={overviews} />
      )}
    </div>
  );
}

function Offers({ wiki, market, overviews }: { wiki: Wiki; market: Market; overviews: Record<string, MarketOverview> }) {
  const [params, set] = useQuery();
  const rows = useMemo(() => buildRows(wiki, market, overviews), [wiki, market, overviews]);
  const filters = useMemo(() => marketFilters(wiki, rows), [wiki, rows]);
  const chosen = readChosen(params, filters);
  const q = useDeferredValue(chosen.q ?? "");
  const view = VIEWS.find((one) => one.key === params.get("vista")) ?? VIEWS[0]!;
  const viewed = rows.filter(view.keeps);
  const found = applyFilters(viewed, filters, { ...chosen, q });

  if (rows.length === 0) return <p>In questo mercato non c'è ancora niente.</p>;
  return (
    <>
      <Figures market={market} rows={rows} />
      <div className="views quick" role="group" aria-label="Viste rapide">
        {VIEWS.map((one) => (
          <button
            key={one.key}
            type="button"
            aria-pressed={one.key === view.key}
            onClick={() => set({ vista: one.key === "tutto" ? "" : one.key, ordina: "", verso: "", pagina: "" })}
          >
            {one.name}
          </button>
        ))}
      </div>
      {view.key === "crea" && <p className="note">Compri i materiali, crei l'oggetto e lo vendi. Commissioni già tolte.</p>}
      {view.key === "rivendi" && <p className="note">Compri qui e rivendi subito nell'altro mercato. Commissioni già tolte.</p>}
      <FilterBar
        filters={filters}
        chosen={chosen}
        rows={viewed}
        count={found.length}
        noun={["oggetto", "oggetti"]}
        onChange={(changes, replace) => set({ ...changes, pagina: "" }, replace)}
      />
      {viewed.length === 0 && <p>Adesso nessun oggetto rientra in «{view.name}».</p>}
      {found.length > 0 && (
        <DataTable
          key={view.key}
          label={`Oggetti: ${market.name}`}
          rows={found}
          columns={columnsFor(view.key, market)}
          rowKey={(row) => row.item}
          to={(row) => `/mercato/${row.item}?mercato=${market.key}`}
          sort={{ key: view.sort, down: view.down }}
          size={20}
          cards="wide"
        />
      )}
    </>
  );
}
