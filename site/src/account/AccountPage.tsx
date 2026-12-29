import { useEffect, useState } from "react";
import { Navigate } from "react-router";
import { postJson } from "../data/api";
import { pageVisibility, poll } from "../data/poll";
import type { Account } from "../data/types";
import { useWiki } from "../data/wiki";
import { gold, number } from "../logic/format";
import { Icon } from "../ui/Icon";
import { Page, Stale, useTitle, Waiting } from "../ui/States";
import { Field, FormError, PASSWORD_RULE, refusedPassword, Submit, useSending } from "./form";
import { Gear } from "./Gear";
import { useSession } from "./session";

/** As old as the server lets Fame and health be. */
const REFRESH = 30_000;

export function AccountPage() {
  useTitle("Il tuo personaggio");
  const session = useSession();
  const [at, setAt] = useState<Date>();
  const { account, refresh } = session;

  // Also how the page learns that the session ended elsewhere.
  useEffect(() => poll(refresh, REFRESH, pageVisibility), [refresh]);
  useEffect(() => {
    if (account) setAt(new Date());
  }, [account]);

  if (account === null) return <Navigate to="/accedi" replace />;

  const resource = {
    data: account,
    at,
    error: session.error,
    retry: () => {
      session.clearError();
      void refresh();
    },
  };
  return (
    <Page zone="meadow">
      {account ? (
        <>
          <Stale resource={resource} />
          <Character account={account} />
        </>
      ) : (
        <Waiting resource={resource} />
      )}
    </Page>
  );
}

function Character({ account }: { account: Account }) {
  const wiki = useWiki();
  return (
    <>
      <article className="window card character">
        <header className="ribbon">
          <span className="portrait"><Icon kind="actors" name="player" scale={2} /></span>
          <div>
            <h1>{account.name}</h1>
            <dl className="vitals">
              <div><dt className="hidden">Borsa</dt><dd className="coins">{gold(account.gold)}</dd></div>
              <div><dt>Fama</dt><dd className="fame">{number(account.fame)}</dd></div>
              <div><dt>Vita</dt><dd>{account.health === null ? "piena" : number(account.health)}</dd></div>
            </dl>
          </div>
        </header>
        <p className="none">Fama e vita possono essere indietro di 30 secondi.</p>
        <h2>Equipaggiamento</h2>
        {account.worn.length === 0 && <p>Non indossi niente.</p>}
        {wiki.data ? <Gear wiki={wiki.data} worn={account.worn} /> : <Waiting resource={wiki} />}
      </article>
      <Security />
    </>
  );
}

function PasswordForm() {
  const session = useSession();
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [changed, setChanged] = useState(false);
  const password = useSending();

  const change = (event: React.FormEvent) => {
    event.preventDefault();
    setChanged(false);
    void password.send(
      async () => {
        await postJson("/api/v1/account/password", { current, new: next });
        setCurrent("");
        setNext("");
        setChanged(true);
      },
      (failure) => {
        if (refusedPassword(failure)) {
          setCurrent("");
          setNext("");
        }
        // The session ended: asking again leads to the login.
        if (failure.status === 401) void session.refresh();
      },
    );
  };

  return (
    <>
      <h2>Cambia la password</h2>
      <p>Dopo il cambio gli altri dispositivi vengono disconnessi.</p>
      <form className="account-form" method="post" onSubmit={change}>
        <Field label="Password attuale" type="password" name="current" autoComplete="current-password" value={current} onChange={setCurrent} />
        <Field label="Password nuova" type="password" name="new" autoComplete="new-password" rule={PASSWORD_RULE} minLength={8} value={next} onChange={setNext} />
        <FormError text={password.error} />
        <p role="status">{changed && "Password cambiata."}</p>
        <Submit sending={password.sending}>Cambia password</Submit>
      </form>
    </>
  );
}

function Security() {
  const session = useSession();
  const [confirming, setConfirming] = useState(false);
  const leaving = useSending();

  const leave = (path: "logout" | "logout-all") => {
    void leaving.send(
      async () => {
        await postJson(`/api/v1/account/${path}`);
        // With nobody logged in, the page goes to the login by itself.
        session.set(null);
      },
      (failure) => {
        if (failure.status === 401) void session.refresh();
      },
    );
  };

  return (
    <div className="window card">
      {import.meta.env.MODE === "demo" ? (
        <p>Nella versione dimostrativa non c'è una password da cambiare.</p>
      ) : (
        <PasswordForm />
      )}

      <h2>Esci</h2>
      <FormError text={leaving.error} />
      <div className="choices">
        <button className="button" type="button" aria-disabled={leaving.sending} onClick={() => leave("logout")}>Esci</button>
        {!confirming && (
          <button className="link" type="button" onClick={() => setConfirming(true)}>Esci da tutti i dispositivi</button>
        )}
      </div>
      {confirming && (
        <div className="confirm" role="group" aria-labelledby="confirm-all">
          <p id="confirm-all">Vuoi uscire da tutti i dispositivi, anche da questo?</p>
          <div className="choices">
            <button className="button" type="button" aria-disabled={leaving.sending} onClick={() => leave("logout-all")}>Sì, esci ovunque</button>
            <button className="link" type="button" autoFocus onClick={() => setConfirming(false)}>Annulla</button>
          </div>
        </div>
      )}
    </div>
  );
}
