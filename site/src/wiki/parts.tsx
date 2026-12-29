// The pieces the pages of the entries are made of.

import { Link } from "react-router";
import type { Wiki } from "../data/types";
import { entryPath, type IconKind, type Kind } from "../logic/catalog";
import { Icon } from "../ui/Icon";

interface Target {
  name: string;
  icon?: { kind: IconKind; key: string };
}

const byKey = <T extends { key: string }>(list: T[], key: string) => list.find((one) => one.key === key);

function target(wiki: Wiki, kind: Kind, key: string): Target {
  const own = (icons: IconKind, one?: { name: string }): Target => ({
    name: one?.name ?? key,
    icon: { kind: icons, key },
  });
  switch (kind) {
    case "oggetto": {
      const item = byKey(wiki.items, key);
      return { name: item?.full_name ?? key, icon: { kind: "items", key } };
    }
    case "spell":
      return own("spells", byKey(wiki.spells, key));
    case "nemico":
      return own("actors", byKey(wiki.actors, key));
    case "effetto":
      return own("statuses", byKey(wiki.statuses, key));
    case "personaggio":
      return own("npcs", byKey(wiki.npcs, key));
    case "runa": {
      const rune = byKey(wiki.runes, key);
      return { name: rune?.name ?? key, icon: rune && { kind: "items", key: rune.item } };
    }
    case "dungeon":
      return { name: byKey(wiki.dungeons, key)?.name ?? key };
  }
}

/** A link to another entry, with its picture. */
export function Ref({ wiki, kind, id }: { wiki: Wiki; kind: Kind; id: string }) {
  const { name, icon } = target(wiki, kind, id);
  // Figures are too big for a line of text.
  const small = icon && icon.kind !== "actors" && icon.kind !== "npcs";
  return (
    <Link className="ref" to={entryPath(kind, id)}>
      {small && <Icon kind={icon.kind} name={icon.key} scale={1} />}
      <span>{name}</span>
    </Link>
  );
}

export function Refs({ wiki, kind, ids, title }: { wiki: Wiki; kind: Kind; ids: string[]; title: string }) {
  if (ids.length === 0) return null;
  return (
    <Section title={title}>
      <ul className="refs">
        {ids.map((id) => <li key={id}><Ref wiki={wiki} kind={kind} id={id} /></li>)}
      </ul>
    </Section>
  );
}

export function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section>
      <h2>{title}</h2>
      {children}
    </section>
  );
}

/** Built like the item card of the game: a ribbon with the name, then the rest. */
export function Card(props: {
  picture?: React.ReactNode;
  title: string;
  kind: React.ReactNode;
  wide?: boolean;
  children: React.ReactNode;
}) {
  return (
    <article className={props.wide ? "window card wide" : "window card"}>
      <header className="ribbon">
        {props.picture}
        <div>
          <h1>{props.title}</h1>
          <p>{props.kind}</p>
        </div>
      </header>
      {props.children}
    </article>
  );
}

/** Names and values, one per line. Empty values are left out. */
export function Facts({ rows }: { rows: [string, React.ReactNode][] }) {
  const shown = rows.filter(([, value]) => value !== null && value !== undefined && value !== false && value !== "");
  if (shown.length === 0) return null;
  return (
    <dl className="facts">
      {shown.map(([name, value]) => (
        <div key={name}>
          <dt>{name}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  );
}

/**
 * A table whose columns after the first are numbers, unless told otherwise. With
 * `stack`, a phone shows each row as a block, a value and its name on each line.
 */
export function Table(props: { label: string; head: string[]; rows: React.ReactNode[][]; stack?: boolean }) {
  const { label, head, rows, stack } = props;
  if (rows.length === 0) return null;
  return (
    <table className={stack ? "data stack" : "data"}>
      <caption className="hidden">{label}</caption>
      <thead>
        <tr>{head.map((name) => <th key={name} scope="col">{name}</th>)}</tr>
      </thead>
      <tbody>
        {rows.map((cells, row) => (
          <tr key={row}>{cells.map((cell, column) => <td key={column} data-label={head[column]}>{cell}</td>)}</tr>
        ))}
      </tbody>
    </table>
  );
}
