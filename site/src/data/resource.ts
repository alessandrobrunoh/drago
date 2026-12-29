import { useEffect, useRef, useState } from "react";
import { ApiError } from "./api";
import { pageVisibility, poll } from "./poll";

export interface Resource<T> {
  /** Kept when a later request fails. */
  data: T | undefined;
  /** When `data` arrived. */
  at: Date | undefined;
  error: ApiError | undefined;
  retry: () => void;
}

interface State<T> {
  key: string;
  data?: T;
  at?: Date;
  error?: ApiError;
}

/**
 * Loads what `key` names, again every `interval` milliseconds if given. `load`
 * must depend only on `key`.
 */
export function useResource<T>(
  key: string,
  load: (signal: AbortSignal) => Promise<T>,
  interval?: number,
  initial?: T,
): Resource<T> {
  const [state, setState] = useState<State<T>>({ key, data: initial });
  const [attempt, setAttempt] = useState(0);
  const loader = useRef(load);
  loader.current = load;

  useEffect(() => {
    const controller = new AbortController();
    const run = async () => {
      try {
        const data = await loader.current(controller.signal);
        if (!controller.signal.aborted) setState({ key, data, at: new Date() });
      } catch (problem) {
        if (controller.signal.aborted) return;
        const error = problem instanceof ApiError ? problem : new ApiError("Qualcosa è andato storto.", 0);
        setState((old) => (old.key === key ? { ...old, error } : { key, error }));
      }
    };
    const stop = interval ? poll(run, interval, pageVisibility) : (void run(), undefined);
    return () => {
      controller.abort();
      stop?.();
    };
  }, [key, interval, attempt]);

  // What belongs to another key is never shown.
  const current: State<T> = state.key === key ? state : { key };
  return {
    data: current.data,
    at: current.at,
    error: current.error,
    retry: () => {
      setState((old) => ({ ...old, error: undefined }));
      setAttempt((count) => count + 1);
    },
  };
}
