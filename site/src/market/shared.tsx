import { useSearchParams, Link } from "react-router";
import type { Resource } from "../data/resource";
import type { Market, Wiki } from "../data/types";
import { useWiki } from "../data/wiki";
import { Waiting } from "../ui/States";

export const REFRESH = 15_000;

/** The market of the address, or the first one. `undefined` if it names none. */
export function useMarket(wiki: Wiki | undefined): { asked: string; market: Market | undefined } {
  const [params] = useSearchParams();
  const asked = params.get("mercato") ?? wiki?.markets[0]?.key ?? "";
  return { asked, market: wiki?.markets.find((one) => one.key === asked) };
}

export function MarketChoice({ wiki, chosen, path }: { wiki: Wiki; chosen: string; path: string }) {
  return (
    <nav className="markets" aria-label="Scegli il mercato">
      {wiki.markets.map((market) => (
        <Link key={market.key} to={`${path}?mercato=${market.key}`} replace aria-current={market.key === chosen ? "true" : undefined}>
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
