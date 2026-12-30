// The pieces the documentation of the API is made of.

import { useEffect, useState } from "react";
import { pretty } from "../logic/json";
import { BASE } from "./examples";
import type { Fields } from "./fields";

/** Words between backquotes become code. */
export function Rich({ text }: { text: string }) {
  return text.split("`").map((part, index) => (index % 2 === 1 ? <code key={index}>{part}</code> : part));
}

/** Something to copy. It scrolls by itself, also with the keyboard. */
export function Code({ label, text }: { label: string; text: string }) {
  const [told, tell] = useState("");
  useEffect(() => {
    if (!told) return;
    const timer = setTimeout(() => tell(""), 2000);
    return () => clearTimeout(timer);
  }, [told]);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      tell("Copiato");
    } catch {
      tell("Non riesco a copiare");
    }
  };

  return (
    <figure className="code">
      <figcaption>
        {label}
        <button className="link" type="button" onClick={copy} aria-label={`Copia: ${label}`}>Copia</button>
        <span className="told-copy" role="status">{told}</span>
      </figcaption>
      <pre tabIndex={0} role="region" aria-label={label}><code>{text}</code></pre>
    </figure>
  );
}

export const Answer = ({ label, value }: { label: string; value: unknown }) => <Code label={label} text={pretty(value)} />;

/** The fields of an answer: name, kind of value, meaning. */
export function FieldTable<T>({ label, fields }: { label: string; fields: Fields<T> }) {
  const rows = Object.entries(fields) as [string, [string, string]][];
  return (
    <table className="fields">
      <caption className="hidden">{label}</caption>
      <thead>
        <tr><th scope="col">Campo</th><th scope="col">Tipo</th><th scope="col">Che cos'è</th></tr>
      </thead>
      <tbody>
        {rows.map(([name, [kind, text]]) => (
          <tr key={name}>
            <th scope="row"><code>{name}</code></th>
            <td className="kind"><Rich text={kind} /></td>
            <td><Rich text={text} /></td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** The fields of one thing, closed until somebody wants them. */
export function More({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <details className="more">
      <summary>{title}</summary>
      {children}
    </details>
  );
}

/** An address of the API. With `open` it can be tried at once. */
export function Address({ path, open }: { path: string; open?: string }) {
  return (
    <p className="address">
      <code><span className="verb">GET</span> /api/v1{path}</code>
      {open && <a href={BASE + open}>Aprilo</a>}
    </p>
  );
}
