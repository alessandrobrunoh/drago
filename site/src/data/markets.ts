import { getJson } from "./api";
import { useResource } from "./resource";
import type { MarketOverview, Wiki } from "./types";

export const REFRESH = 15_000;

/** The lists of all the markets, by market: resales and comparisons need them together. */
export function useOverviews(wiki: Wiki) {
  return useResource(
    "markets",
    async (signal) => {
      const lists = await Promise.all(
        wiki.markets.map((one) => getJson<MarketOverview>(`/api/v1/market/${encodeURIComponent(one.key)}`, signal)),
      );
      return Object.fromEntries(wiki.markets.map((one, index) => [one.key, lists[index]!]));
    },
    REFRESH,
  );
}
