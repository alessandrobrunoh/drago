import { useSearchParams, Link } from "react-router";
import type { Resource } from "../data/resource";
import type { Market, Wiki } from "../data/types";
export { REFRESH } from "../data/markets";
import { useWiki } from "../data/wiki";
import { Waiting } from "../ui/States";

/** The main market first, whatever the order of the catalog. */
const inOrder = (markets: Market[]) => [...markets].sort((a, b) => Number(b.key === "market") - Number(a.key === "market"));

/** The market of the address, or the main one. `undefined` if it names none. */
export function useMarket(wiki: Wiki | undefined): { asked: string; market: Market | undefined } {
  const [params] = useSearchParams();
  const asked = params.get("mercato") ?? inOrder(wiki?.markets ?? [])[0]?.key ?? "";
  return { asked, market: wiki?.markets.find((one) => one.key === asked) };
}

export function MarketChoice({ wiki, chosen, path }: { wiki: Wiki; chosen: string; path: string }) {
  // The filters and the range of the chart stay when the market changes.
  const [params] = useSearchParams();
  const search = (market: string) => {
    const next = new URLSearchParams(params);
    next.set("mercato", market);
    next.delete("pagina");
    return `${path}?${next}`;
  };
  return (
    <nav className="markets" aria-label="Scegli il mercato">
      {inOrder(wiki.markets).map((market) => (
        <Link key={market.key} to={search(market.key)} replace aria-current={market.key === chosen ? "true" : undefined}>
          {market.name}
        </Link>
      ))}
    </nav>
  );
}

/** Both pages need the wiki first, for names and pictures. */
export function WithWiki({ children }: { children: (wiki: Wiki, resource: Resource<Wiki>) => React.ReactNode }) {
  const resource = useWiki();
  return resource.data ? children(resource.data, resource) : <Waiting resource={resource} />;
}
