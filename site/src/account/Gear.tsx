// What the character wears, laid out on the body as the equipment of the game.

import { Link } from "react-router";
import type { Wiki, Worn } from "../data/types";
import { entryPath } from "../logic/catalog";
import { percent } from "../logic/format";
import { nameOf } from "../logic/texts";
import { Icon } from "../ui/Icon";
import { Ref } from "../wiki/parts";

/** As the bar under the icons of the game: green, yellow, red where a rune breaks. */
const wearColor = (durability: number) => (durability < 15 ? "#d6303a" : durability < 25 ? "#febc48" : "#6daa5c");

export function Gear({ wiki, worn }: { wiki: Wiki; worn: Worn[] }) {
  return (
    <ul className="gear">
      {wiki.slots.map((slot) => {
        const piece = worn.find((one) => one.slot === slot.key);
        return (
          <li key={slot.key} data-slot={slot.key}>
            {piece ? (
              <Piece wiki={wiki} piece={piece} />
            ) : (
              <>
                <span className="slot empty" />
                <div>
                  <p>{slot.name}</p>
                  <p className="none">niente</p>
                </div>
              </>
            )}
          </li>
        );
      })}
    </ul>
  );
}

function Piece({ wiki, piece }: { wiki: Wiki; piece: Worn }) {
  const item = wiki.items.find((one) => one.key === piece.item);
  const name = item?.full_name ?? piece.item;
  const rune = wiki.runes.find((one) => one.key === piece.rune);
  // What is bound does not wear out, and only gear with a tier has a rarity.
  const isGear = item?.tier != null;
  const wears = isGear && !item.bound;
  return (
    <>
      <span className={`slot worn rarity-${piece.rarity}`}>
        <Icon kind="items" name={piece.item} />
        {rune && <span className="badge"><Icon kind="items" name={rune.item} scale={1} /></span>}
        {wears && <span className="wear"><span style={{ width: `${piece.durability}%`, background: wearColor(piece.durability) }} /></span>}
      </span>
      <div>
        <p><Link to={entryPath("oggetto", piece.item)}>{name}</Link></p>
        {isGear && <p className={`rarity-${piece.rarity}`}>{nameOf(wiki.rarities, piece.rarity)}</p>}
        {wears && <p>Durabilità {percent(piece.durability)}</p>}
        {wears && piece.durability <= 1 && <p className="spent">Inutilizzabile: va riparata</p>}
        {rune && <p><Ref wiki={wiki} kind="runa" id={rune.key} />{piece.rune_broken && ", rotta"}</p>}
        {piece.spells.length > 0 && (
          <ul className="chosen" aria-label={`Spell scelte: ${name}`}>
            {piece.spells.map((key) => <li key={key}><Ref wiki={wiki} kind="spell" id={key} /></li>)}
          </ul>
        )}
      </div>
    </>
  );
}
