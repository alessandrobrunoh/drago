import { Link, useParams } from "react-router";
import type { Wiki } from "../data/types";
import { useWiki } from "../data/wiki";
import { Page, Stale, Unknown, useTitle, Waiting } from "../ui/States";
import { ItemEntry } from "./ItemEntry";
import { ActorEntry, DungeonEntry, NpcEntry, RuneEntry, SpellEntry, StatusEntry } from "./OtherEntries";

/** The name and the page of an entry, if the address names one. */
function find(wiki: Wiki, kind: string, key: string): { name: string; page: React.ReactNode } | undefined {
  const one = <T extends { key: string; name: string }>(list: T[], page: (value: T) => React.ReactNode) => {
    const value = list.find((entry) => entry.key === key);
    return value && { name: value.name, page: page(value) };
  };
  switch (kind) {
    case "oggetto":
      return one(wiki.items, (item) => <ItemEntry wiki={wiki} item={item} />);
    case "spell":
      return one(wiki.spells, (spell) => <SpellEntry wiki={wiki} spell={spell} />);
    case "nemico":
      return one(wiki.actors, (actor) => <ActorEntry wiki={wiki} actor={actor} />);
    case "effetto":
      return one(wiki.statuses, (status) => <StatusEntry wiki={wiki} status={status} />);
    case "dungeon":
      return one(wiki.dungeons, (dungeon) => <DungeonEntry wiki={wiki} dungeon={dungeon} />);
    case "personaggio":
      return one(wiki.npcs, (npc) => <NpcEntry wiki={wiki} npc={npc} />);
    case "runa":
      return one(wiki.runes, (rune) => <RuneEntry wiki={wiki} rune={rune} />);
  }
}

export function WikiEntry() {
  const { tipo = "", chiave = "" } = useParams();
  const resource = useWiki();
  const found = resource.data && find(resource.data, tipo, chiave);
  return (
    <Page zone="forest">
      <p className="back"><Link to="/wiki">Tutta la wiki</Link></p>
      {!resource.data ? (
        <Waiting resource={resource} />
      ) : found ? (
        <>
          <Stale resource={resource} />
          <Title name={found.name} />
          {found.page}
        </>
      ) : (
        <Unknown what="Questa voce non c'è" back="/wiki" label="Cerca nella wiki" />
      )}
      {!found && !resource.data && <Title name="Wiki" />}
    </Page>
  );
}

function Title({ name }: { name: string }) {
  useTitle(name);
  return null;
}
