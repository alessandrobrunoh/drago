import { Link } from "react-router";
import type { Actor, Dungeon, Npc, Rune, Spell, Status, Wiki } from "../data/types";
import { between, gold, number, percent, seconds } from "../logic/format";
import { castTime, nameOf, schoolName, statText } from "../logic/texts";
import { Icon } from "../ui/Icon";
import { Card, Facts, Ref, Refs, Section, Table } from "./parts";

const slot = (icon: React.ReactNode) => <span className="slot">{icon}</span>;

export function SpellEntry({ wiki, spell }: { wiki: Wiki; spell: Spell }) {
  return (
    <Card picture={slot(<Icon kind="spells" name={spell.key} />)} title={spell.name} kind={schoolName(spell)}>
      <Facts
        rows={[
          ["Mana", number(spell.mana)],
          ["Ricarica", seconds(spell.cooldown)],
          ["Lancio", castTime(spell.cast_time)],
          ["Canalizzata", spell.channel > 0 && seconds(spell.channel)],
          ["Distanza", spell.range > 0 && `${number(spell.range)} caselle`],
        ]}
      />
      <p className="lines">{spell.text}</p>
      {spell.runes.length > 0 && (
        <Section title="Con una runa">
          {spell.runes.map((version) => (
            <section key={version.rune} className="version">
              <h3><Ref wiki={wiki} kind="runa" id={version.rune} /></h3>
              <p className="lines">{version.text}</p>
            </section>
          ))}
        </Section>
      )}
      <Refs wiki={wiki} kind="effetto" ids={spell.statuses} title="Effetti" />
      <Refs wiki={wiki} kind="oggetto" ids={spell.items} title="Chi la dà" />
      <Refs wiki={wiki} kind="nemico" ids={spell.actors} title="Chi la usa" />
    </Card>
  );
}

export function ActorEntry({ wiki, actor }: { wiki: Wiki; actor: Actor }) {
  return (
    <Card title={actor.name} kind={actor.boss ? "Boss" : actor.enemy ? "Nemico" : "Il tuo personaggio"}>
      <div className="figure"><Icon kind="actors" name={actor.key} fit={200} /></div>
      <Facts
        rows={[
          ["Gold", actor.gold && between(actor.gold.least, actor.gold.most)],
          ["Fama", actor.fame > 0 && number(actor.fame)],
          ["Immune a", actor.immune_to.join(", ")],
        ]}
      />
      {actor.attack && <p>Attacco automatico: {actor.attack.text}</p>}
      {actor.stats.length > 0 && (
        <Section title="Valori">
          <Table label="Valori" head={["Valore", "Quanto"]} rows={actor.stats.map((stat) => [stat.name, statText(stat.text)])} />
        </Section>
      )}
      <Refs wiki={wiki} kind="spell" ids={actor.spells} title="Spell" />
      {actor.loot.length > 0 && (
        <Section title="Cosa lascia cadere">
          <Table
            label="Cosa lascia cadere"
            head={["Oggetto", "Probabilità", "Quantità"]}
            rows={actor.loot.map((group) => [
              <>
                {group.items.length > 1 && <p>Uno tra questi</p>}
                <ul>{group.items.map((id) => <li key={id}><Ref wiki={wiki} kind="oggetto" id={id} /></li>)}</ul>
              </>,
              percent(group.chance),
              between(group.least, group.most),
            ])}
          />
        </Section>
      )}
      <Refs wiki={wiki} kind="dungeon" ids={actor.dungeons} title="Dove si trova" />
    </Card>
  );
}

export function StatusEntry({ wiki, status }: { wiki: Wiki; status: Status }) {
  return (
    <Card
      picture={slot(<Icon kind="statuses" name={status.key} />)}
      title={status.name}
      kind={<span className={status.debuff ? "debuff" : "buff"}>{status.debuff ? "Effetto negativo" : "Effetto positivo"}</span>}
    >
      <Facts rows={[["Dura", status.duration > 0 && seconds(status.duration)]]} />
      <p className="lines">{status.text}</p>
      <Refs wiki={wiki} kind="spell" ids={status.spells} title="Spell che lo danno" />
      <Refs wiki={wiki} kind="oggetto" ids={status.items} title="Oggetti che lo danno" />
    </Card>
  );
}

export function DungeonEntry({ wiki, dungeon }: { wiki: Wiki; dungeon: Dungeon }) {
  return (
    <Card title={dungeon.name} kind="Dungeon">
      <p className="lines">{dungeon.hint}</p>
      <Facts
        rows={[
          ["Piani", number(dungeon.floors)],
          ["Boss", <Ref wiki={wiki} kind="nemico" id={dungeon.boss} />],
        ]}
      />
      <Refs wiki={wiki} kind="nemico" ids={dungeon.actors} title="Chi ci abita" />
    </Card>
  );
}

export function RuneEntry({ wiki, rune }: { wiki: Wiki; rune: Rune }) {
  return (
    <Card picture={slot(<Icon kind="items" name={rune.item} />)} title={rune.name} kind="Runa">
      <Facts rows={[["Oggetto", <Ref wiki={wiki} kind="oggetto" id={rune.item} />]]} />
      <Section title="Cosa fa a ogni spell">
        {rune.spells.map((key) => (
          <section key={key} className="version">
            <h3><Ref wiki={wiki} kind="spell" id={key} /></h3>
            <p className="lines">
              {wiki.spells.find((spell) => spell.key === key)?.runes.find((version) => version.rune === rune.key)?.text}
            </p>
          </section>
        ))}
      </Section>
    </Card>
  );
}

export function NpcEntry({ wiki, npc }: { wiki: Wiki; npc: Npc }) {
  const made = wiki.items.filter((item) => item.crafted_by.includes(npc.key)).map((item) => item.key);
  return (
    <Card title={npc.name} kind={npc.trade}>
      <div className="figure"><Icon kind="npcs" name={npc.key} scale={3} /></div>
      {npc.service && <p>{npc.service}</p>}
      {npc.market && (
        <p><Link to={`/mercato?mercato=${npc.market}`}>{nameOf(wiki.markets, npc.market)}: guarda i prezzi</Link></p>
      )}
      {npc.sells.length > 0 && (
        <Section title="Cosa vende">
          <Table
            label="Cosa vende"
            head={["Oggetto", "Prezzo"]}
            rows={npc.sells.map((sale) => [<Ref wiki={wiki} kind="oggetto" id={sale.item} />, gold(sale.price)])}
          />
        </Section>
      )}
      <Refs wiki={wiki} kind="oggetto" ids={made} title="Cosa crea" />
    </Card>
  );
}
