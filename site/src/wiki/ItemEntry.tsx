import { Link } from "react-router";
import type { Item, Wiki } from "../data/types";
import { between, gold, number, percent, seconds } from "../logic/format";
import { itemKind, nameOf, statText } from "../logic/texts";
import { Icon } from "../ui/Icon";
import { Card, Facts, Ref, Refs, Section, Table } from "./parts";

export function ItemEntry({ wiki, item }: { wiki: Wiki; item: Item }) {
  const usedIn = wiki.items.filter((other) => other.recipe.some((part) => part.item === item.key)).map((other) => other.key);
  return (
    <Card
      picture={<span className="slot"><Icon kind="items" name={item.key} scale={2} /></span>}
      title={item.full_name}
      kind={
        <>
          {item.tier !== null && <span className={`tier tier-${item.tier}`}>Tier {item.tier} </span>}
          {itemKind(wiki, item)}
        </>
      }
    >
      <Facts
        rows={[
          ["Categoria", item.category && nameOf(wiki.categories, item.category)],
          ["Si raccoglie", item.source && nameOf(wiki.sources, item.source)],
          ["Serve per raccoglierlo", item.needs_tool !== null && `un attrezzo di tier ${item.needs_tool} o superiore`],
          ["Raccoglie", item.gathers && nameOf(wiki.sources, item.gathers)],
          ["Dà l'effetto", item.gives && <Ref wiki={wiki} kind="effetto" id={item.gives} />],
          ["Runa", item.rune && <Ref wiki={wiki} kind="runa" id={item.rune} />],
          ["Rune", item.runic && "Ne monta una a scelta"],
          ["Scambio", item.bound ? "Resta con te finché non la sostituisci" : !item.tradable && "Non si può vendere"],
        ]}
      />

      {item.attack && <p>Attacco automatico: {item.attack.text}</p>}

      {item.stats.length > 0 && (
        <Section title="Valori">
          <Table label="Valori" head={["Valore", "Bonus"]} rows={item.stats.map((stat) => [stat.name, statText(stat.text)])} />
        </Section>
      )}

      {item.mount && (
        <Section title="Cavalcatura">
          <Facts
            rows={[
              ["Velocità in sella", `+${percent(Math.round(item.mount.speed * 100))}`],
              ["Vita", number(item.mount.health)],
              ["Arriva in", seconds(item.mount.call)],
            ]}
          />
        </Section>
      )}

      {item.spells.map((group, index) => (
        <Refs key={index} wiki={wiki} kind="spell" ids={group} title={group.length > 1 ? `Spell ${index + 1}, una a scelta` : `Spell ${index + 1}`} />
      ))}

      {item.recipe.length > 0 && (
        <Section title="Ricetta">
          <Table
            label="Materiali"
            head={["Materiale", "Quantità"]}
            rows={item.recipe.map((part) => [<Ref wiki={wiki} kind="oggetto" id={part.item} />, number(part.count)])}
          />
        </Section>
      )}
      <Refs wiki={wiki} kind="personaggio" ids={item.crafted_by} title="Chi lo crea" />

      {item.sold_by.length > 0 && (
        <Section title="Chi lo vende">
          <Table
            label="Chi lo vende"
            head={["Venditore", "Prezzo"]}
            rows={item.sold_by.map((sale) => [<Ref wiki={wiki} kind="personaggio" id={sale.npc} />, gold(sale.price)])}
          />
        </Section>
      )}

      {item.dropped_by.length > 0 && (
        <Section title="Chi lo lascia cadere">
          <Table
            label="Chi lo lascia cadere"
            head={["Nemico", "Probabilità", "Quantità"]}
            rows={item.dropped_by.map((drop) => [
              <Ref wiki={wiki} kind="nemico" id={drop.actor} />,
              percent(drop.chance),
              between(drop.least, drop.most),
            ])}
          />
        </Section>
      )}

      <Refs wiki={wiki} kind="oggetto" ids={usedIn} title="Serve per creare" />

      {item.tiers.length > 1 && <Refs wiki={wiki} kind="oggetto" ids={item.tiers} title="Tutti i tier" />}

      {item.tradable && <p><Link to={`/mercato/${item.key}`}>Guarda i prezzi al mercato</Link></p>}
    </Card>
  );
}
