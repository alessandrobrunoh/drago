import { useSearchParams } from "react-router";

/**
 * The search of the address, and how to change some of it. A typed letter
 * replaces the address; a choice adds one, so that Back undoes it.
 */
export function useQuery() {
  const [params, setParams] = useSearchParams();
  function set(changes: Record<string, string>, replace = false) {
    setParams(
      (old) => {
        const next = new URLSearchParams(old);
        for (const [name, value] of Object.entries(changes)) {
          if (value) next.set(name, value);
          else next.delete(name);
        }
        return next;
      },
      { replace, preventScrollReset: true },
    );
  }
  return [params, set] as const;
}
