import { getJson } from "./api";
import { useResource, type Resource } from "./resource";
import type { Wiki } from "./types";

// The wiki cannot change while the server runs: one request for the whole visit.
let cached: Wiki | undefined;
let pending: Promise<Wiki> | undefined;

function loadWiki(): Promise<Wiki> {
  // Not tied to the page that asked first: leaving it must not waste the answer.
  pending ??= getJson<Wiki>("/api/v1/wiki").then(
    (wiki) => (cached = wiki),
    (error: unknown) => {
      pending = undefined;
      throw error;
    },
  );
  return pending;
}

export function useWiki(): Resource<Wiki> {
  return useResource("wiki", loadWiki, undefined, cached);
}
