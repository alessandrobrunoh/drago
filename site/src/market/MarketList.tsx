import { useDeferredValue, useMemo } from "react";
import { useOverviews } from "../data/markets";
import type { Market, MarketOverview, Wiki } from "../data/types";
import { applyFilters, readChosen } from "../logic/filters";
import { percent } from "../logic/format";
import { buildRows, marketFilters, SORTS, VIEWS, type SortKey } from "../logic/marketRows";
import { FilterBar } from "../ui/FilterBar";
import { Page, Stale, Unknown, useTitle, Waiting } from "../ui/States";
import { useQuery } from "../ui/useQuery";
import { Figures } from "./Figures";
import { Glossary } from "./Glossary";
import { MarketTable } from "./MarketTable";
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
      <p>Qui si guarda soltanto: si compra e si vende nel gioco. Prezzi in Gold, per un pezzo.</p>
      <MarketChoice wiki={wiki} chosen={asked} path="/mercato" />
      <p className="fees">
        Commissione sulla vendita {percent(market.fee)}, per mettere un ordine {percent(market.order_fee)}.
      </p>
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
  const asked = params.get("ordina") ?? "";
  const sort = Object.hasOwn(SORTS, asked) ? (asked as SortKey) : view.sort;
  const direction = params.get("verso");
  const down = direction === "giu" ? true : direction === "su" ? false : view.down;

  if (rows.length === 0) return <p>In questo mercato non c'è ancora niente.</p>;
  return (
    <>
      <Figures market={market} rows={rows} />
      <div className="views" role="group" aria-label="Viste rapide">
        {VIEWS.map((one) => (
          <button
            key={one.key}
            type="button"
            aria-pressed={one.key === view.key}
            onClick={() => set({ vista: one.key === "tutto" ? "" : one.key, ordina: "", verso: "" })}
          >
            {one.name}
          </button>
        ))}
      </div>
      {view.key === "crea" && (
        <p className="fees">
          Guadagno: metti in vendita al prezzo più basso di adesso, paghi le due commissioni e compri subito i materiali
          in questo mercato. Non conta la rarità che ti esce, né quanti pezzi ci sono in vendita.
        </p>
      )}
      {view.key === "rivendi" && (
        <p className="fees">
          Guadagno: compri qui un pezzo al prezzo più basso e lo dai subito alla richiesta più alta dell'altro mercato,
          pagata la commissione di vendita. Non conta lo stato del pezzo: le richieste prendono solo oggetti nuovi.
        </p>
      )}
      <FilterBar filters={filters} chosen={chosen} rows={viewed} count={found.length} noun={["oggetto", "oggetti"]} onChange={set} />
      {viewed.length === 0 && <p>Adesso nessun oggetto rientra in «{view.name}».</p>}
      {found.length > 0 && (
        <MarketTable
          market={market}
          rows={found}
          view={view.key}
          sort={sort}
          down={down}
          onSort={(next, nextDown) => set({ ordina: next, verso: nextDown ? "giu" : "su" })}
        />
      )}
      <Glossary />
    </>
  );
}
