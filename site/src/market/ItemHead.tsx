import { Link } from "react-router";
import type { Item, Market, MarketOverview, Wiki } from "../data/types";
import { entryPath } from "../logic/catalog";
import { number, pieces } from "../logic/format";
import { verdict } from "../logic/verdict";
import { Tile } from "../ui/Tile";
import { Change } from "./Change";

interface Props {
  wiki: Wiki;
  item: Item;
  market: Market;
  overviews: Record<string, MarketOverview>;
}

const rowOf = (overview: MarketOverview | undefined, item: Item) => overview?.items.find((one) => one.item === item.key);

/** What somebody who wants the item asks first: how much, and is it a good price. */
export function ItemHead({ wiki, item, market, overviews }: Props) {
  const summary = rowOf(overviews[market.key], item);
  const { sell, buy, week, day, change = null } = summary ?? {};
  const said = verdict(sell?.price, week);
  const cheaper = wiki.markets.flatMap((one) => {
    const price = one.key === market.key ? undefined : rowOf(overviews[one.key], item)?.sell?.price;
    return price !== undefined && (!sell || price < sell.price) ? [{ market: one, price }] : [];
  });

  return (
    <>
      <p><Link to={entryPath("oggetto", item.key)}>La scheda nella wiki</Link></p>
      <dl className="tiles big">
        <Tile label="Costa" value={sell ? `${number(sell.price)} Gold` : "—"} note={sell ? `${pieces(sell.quantity)} a questo prezzo` : "adesso nessuno lo vende"} />
        <Tile label="Te lo comprano a" value={buy ? `${number(buy.price)} Gold` : "—"} note={buy ? `ne cercano ${pieces(buy.quantity)}` : "adesso nessuno lo cerca"} />
        <Tile label="Da ieri" value={<Change value={change} />} note={day ? "il prezzo pagato" : "nessuna vendita oggi"} />
      </dl>
      {said && (
        <p className={`verdict ${said.kind}`}>
          {said.kind === "good" && `Buon prezzo: di solito costa ${number(said.usual)}.`}
          {said.kind === "normal" && "Prezzo normale."}
          {said.kind === "dear" && `Caro: di solito costa ${number(said.usual)}.`}
        </p>
      )}
      {said && said.kind !== "normal" && item.slot !== null && <p className="note">«Di solito» mette insieme pezzi di rarità e rune diverse.</p>}
      {cheaper.map((one) => (
        <p key={one.market.key}>
          <Link to={`/mercato/${item.key}?mercato=${one.market.key}`}>Al {one.market.name}</Link> costa {number(one.price)}.
        </p>
      ))}
    </>
  );
}
