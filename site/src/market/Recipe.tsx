import { Link } from "react-router";
import type { Item, Market, MarketOverview, Wiki } from "../data/types";
import { entryPath } from "../logic/catalog";
import { craftGain, orderFee, saleFee } from "../logic/economy";
import { number } from "../logic/format";
import { nameOf } from "../logic/texts";
import { Icon } from "../ui/Icon";

/** The recipe as the game draws it, and whether making it pays. */
export function Recipe(props: { wiki: Wiki; item: Item; market: Market; overview: MarketOverview }) {
  const { wiki, item, market, overview } = props;
  const priceOf = (key: string) => overview.items.find((one) => one.item === key)?.sell?.price;
  const price = priceOf(item.key);
  const result = craftGain(item.recipe, price, priceOf, market);
  const complete = item.recipe.every((part) => priceOf(part.item) !== undefined);
  const cost = item.recipe.reduce((sum, part) => sum + (priceOf(part.item) ?? 0) * part.count, 0);
  const name = (key: string) => nameOf(wiki.items.map((one) => ({ key: one.key, name: one.full_name })), key);

  return (
    <>
      <ul className="recipe">
        {item.recipe.map((part) => (
          <li key={part.item}>
            <Link to={entryPath("oggetto", part.item)}>
              <span className="slot"><Icon kind="items" name={part.item} scale={2} /><b>{part.count}</b></span>
              <span>{name(part.item)}</span>
            </Link>
          </li>
        ))}
        <li className="equals" aria-label="dà">=</li>
        <li>
          <span className="slot"><Icon kind="items" name={item.key} scale={2} /></span>
          <span>{item.full_name}</span>
        </li>
      </ul>
      {complete ? <p>I materiali costano {number(cost)}.</p> : <p>Un materiale adesso non è in vendita: non si può fare il conto.</p>}
      {price === undefined ? (
        <p>Adesso nessuno lo vende: non si sa a quanto metterlo.</p>
      ) : (
        <>
          <p>Lo vendi a {number(price)}.</p>
          <p>Commissioni {number(saleFee(price, market) + orderFee(price, market))}.</p>
        </>
      )}
      {result && (
        <p className={`result ${result.gain < 0 ? "down" : "up"}`}>
          {result.gain < 0 ? `Ci perdi ${number(-result.gain)} Gold` : `Guadagni ${number(result.gain)} Gold`}
        </p>
      )}
    </>
  );
}
