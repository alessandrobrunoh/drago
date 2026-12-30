// Who is logged in. The session is a cookie that scripts cannot read: the only
// way to know is to ask, and nothing of it is kept in the browser by the site.

import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import { asApiError, getJson, type ApiError } from "../data/api";
import type { Account } from "../data/types";

interface State {
  /** `undefined` until the server has said, `null` for nobody. */
  account: Account | null | undefined;
  /** Why the last question got no answer. */
  error: ApiError | undefined;
  /** Somebody was logged in, and the server stopped knowing them. */
  ended: boolean;
}

export interface Session extends State {
  refresh: () => Promise<void>;
  /** After a login, a registration or a logout. */
  set: (account: Account | null) => void;
  clearError: () => void;
}

const Context = createContext<Session | null>(null);

export function SessionProvider({ children }: { children: React.ReactNode }) {
  const [state, setState] = useState<State>({ account: undefined, error: undefined, ended: false });
  // Grows with every login and logout: an answer asked before one is old news.
  const turn = useRef(0);

  const refresh = useCallback(async () => {
    const asked = turn.current;
    try {
      const account = await getJson<Account>("/api/v1/account");
      if (asked === turn.current) setState({ account, error: undefined, ended: false });
    } catch (problem) {
      if (asked !== turn.current) return;
      const error = asApiError(problem);
      setState((old) =>
        error.status === 401
          ? { account: null, error: undefined, ended: old.ended || Boolean(old.account) }
          : { ...old, error },
      );
    }
  }, []);

  const set = useCallback((account: Account | null) => {
    turn.current += 1;
    setState({ account, error: undefined, ended: false });
  }, []);

  const clearError = useCallback(() => setState((old) => ({ ...old, error: undefined })), []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const session = useMemo(() => ({ ...state, refresh, set, clearError }), [state, refresh, set, clearError]);
  return <Context.Provider value={session}>{children}</Context.Provider>;
}

export function useSession(): Session {
  return useContext(Context)!;
}
