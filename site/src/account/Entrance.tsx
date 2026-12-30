// The two ways in: `/accedi` and `/registrati`.

import { useState } from "react";
import { Link, Navigate } from "react-router";
import { postJson } from "../data/api";
import type { Account } from "../data/types";
import { Page, useTitle } from "../ui/States";
import { Field, FormError, NAME_RULE, PASSWORD_RULE, refusedPassword, Submit, useSending } from "./form";
import { useSession } from "./session";

export function LoginPage() {
  useTitle("Accedi");
  return import.meta.env.MODE === "demo" ? <DemoEntrance title="Accedi" /> : <Entrance register={false} />;
}

export function RegisterPage() {
  useTitle("Registrati");
  return import.meta.env.MODE === "demo" ? <DemoEntrance title="Registrati" /> : <Entrance register />;
}

/** The demonstration is public and has no server: it asks for no name and no password. */
function DemoEntrance({ title }: { title: string }) {
  const session = useSession();
  const { sending, error, send } = useSending();

  if (session.account) return <Navigate to="/account" replace />;

  const enter = () => {
    void send(async () => session.set(await postJson<Account>("/api/v1/account/login")));
  };

  return (
    <Page zone="rocks">
      <div className="window entrance">
        <h1>{title}</h1>
        <p>Gli account apriranno insieme al gioco.</p>
        <FormError text={error} />
        <button className="button" type="button" aria-disabled={sending} onClick={enter}>
          Entra con il personaggio di prova
        </button>
      </div>
    </Page>
  );
}

function Entrance({ register }: { register: boolean }) {
  const session = useSession();
  const [name, setName] = useState("");
  const [password, setPassword] = useState("");
  const { sending, error, send } = useSending();

  // Also right after a login that worked.
  if (session.account) return <Navigate to="/account" replace />;

  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    void send(
      async () => {
        const path = register ? "/api/v1/account/register" : "/api/v1/account/login";
        session.set(await postJson<Account>(path, { name, password }));
      },
      (failure) => {
        if (refusedPassword(failure)) setPassword("");
      },
    );
  };

  return (
    <Page zone="rocks">
      <div className="window entrance">
        <h1>{register ? "Registrati" : "Accedi"}</h1>
        {!register && session.ended && <p role="status">La sessione è finita: accedi di nuovo.</p>}
        <form className="account-form" method="post" onSubmit={submit}>
          <Field
            label="Nome"
            name="username"
            autoComplete="username"
            rule={register ? NAME_RULE : undefined}
            {...(register && { minLength: 3, maxLength: 16, pattern: "[A-Za-z0-9_]+" })}
            value={name}
            onChange={setName}
          />
          <Field
            label="Password"
            type="password"
            name="password"
            autoComplete={register ? "new-password" : "current-password"}
            rule={register ? PASSWORD_RULE : undefined}
            {...(register && { minLength: 8 })}
            value={password}
            onChange={setPassword}
          />
          {register && (
            <p>Con lo stesso nome e la stessa password entri anche nel gioco. Una password persa non si può recuperare.</p>
          )}
          <FormError text={error} />
          <Submit sending={sending}>{register ? "Crea il personaggio" : "Accedi"}</Submit>
        </form>
        <p>
          {register ? "Hai già un personaggio?" : "Non hai un personaggio?"}{" "}
          <Link to={register ? "/accedi" : "/registrati"}>{register ? "Accedi" : "Registrati"}</Link>
        </p>
      </div>
    </Page>
  );
}
