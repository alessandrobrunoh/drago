import { useDeferredValue } from "react";
import { Link, useSearchParams } from "react-router";
import { getJson } from "../data/api";
import { useResource } from "../data/resource";
import type { Market, MarketOverview, Price, Wiki } from "../data/types";
import { fold, matches } from "../logic/catalog";
import { gold, moment, number, percent } from "../logic/format";
import { Icon } from "../ui/Icon";
import { Page, Stale, Unknown, useTitle, Waiting } from "../ui/States";
import { MarketChoice, REFRESH, useMarket, WithWiki } from "./shared";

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
  if (wiki.markets.length === 0) return <p className="window state">Non ci sono mercati.</p>;
  if (!market) return <Unknown what="Questo mercato non esiste" back="/mercato" label="Vai al mercato" />;
  return (
    <div className="window">
      <h1>Mercato</h1>
      <p>Qui si guarda soltanto: si compra e si vende nel gioco.</p>
      <MarketChoice wiki={wiki} chosen={asked} path="/mercato" />
      <p className="fees">
        Commissione sulla vendita {percent(market.fee)}, per mettere un ordine {percent(market.order_fee)}.
      </p>
      <Offers wiki={wiki} market={market} />
    </div>
  );
}

function PriceCell({ price }: { price: Price | null }) {
  if (!price) return <span className="none">nessuna</span>;
  return (
    <>
      {gold(price.price)} <span className="quantity">× {number(price.quantity)}</span>
    </>
  );
}

function Offers({ wiki, market }: { wiki: Wiki; market: Market }) {
  const resource = useResource(
    `market/${market.key}`,
    (signal) => getJson<MarketOverview>(`/api/v1/market/${encodeURIComponent(market.key)}`, signal),
    REFRESH,
  );
  const [params, setParams] = useSearchParams();
  const q = params.get("q") ?? "";
  const query = useDeferredValue(q);

  if (resource.error?.status === 404) {
    return <Unknown what="Questo mercato non esiste" back="/mercato" label="Vai al mercato" />;
  }
  if (!resource.data) return <Waiting resource={resource} />;

  // An item the wiki does not know has no name to show.
  const rows = resource.data.items.flatMap((summary) => {
    const item = wiki.items.find((one) => one.key === summary.item);
    return item ? [{ ...summary, name: item.full_name }] : [];
  });
  const found = rows.filter((row) => matches(fold(row.name), query));

  const search = (value: string) => {
    setParams(
      (old) => {
        const next = new URLSearchParams(old);
        if (value) next.set("q", value);
        else next.delete("q");
        return next;
      },
      { replace: true },
    );
  };

  return (
    <>
      <Stale resource={resource} />
      {rows.length === 0 ? (
        <p>In questo mercato non c'è ancora niente.</p>
      ) : (
        <>
          <form className="filters" role="search" onSubmit={(event) => event.preventDefault()}>
            <label className="wide">
              Cerca un oggetto
              <input type="search" value={q} onChange={(event) => search(event.target.value)} />
            </label>
          </form>
          {found.length === 0 ? (
            <p>Nessun oggetto con questo nome.</p>
          ) : (
            <table className="data stack">
              <caption className="hidden">Prezzi: {market.name}</caption>
              <thead>
                <tr>
                  <th scope="col">Oggetto</th>
                  <th scope="col">Si vende a</th>
                  <th scope="col">Si compra a</th>
                  <th scope="col">Ultimo prezzo</th>
                </tr>
              </thead>
              <tbody>
                {found.map((row) => (
                  <tr key={row.item}>
                    <th scope="row">
                      <Link className="ref" to={`/mercato/${row.item}?mercato=${market.key}`}>
                        <Icon kind="items" name={row.item} scale={2} />
                        <span>{row.name}</span>
                      </Link>
                    </th>
                    <td data-label="Si vende a"><PriceCell price={row.sell} /></td>
                    <td data-label="Si compra a"><PriceCell price={row.buy} /></td>
                    <td data-label="Ultimo prezzo">
                      {row.last ? (
                        <span title={moment(row.last.at)}>{gold(row.last.price)}</span>
                      ) : (
                        <span className="none">nessuno</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </>
      )}
    </>
  );
}
