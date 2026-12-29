import type { Item, Market, MarketOverview, Wiki } from "../data/types";
import { craftGain, orderFee, saleFee } from "../logic/economy";
import { gold, number, signed } from "../logic/format";
import { Facts, Ref, Table } from "../wiki/parts";

/** What making it costs today, buying everything here, and what it gives back. */
export function Crafting(props: { wiki: Wiki; item: Item; market: Market; overview: MarketOverview }) {
  const { wiki, item, market, overview } = props;
  const priceOf = (key: string) => overview.items.find((one) => one.item === key)?.sell?.price;
  const price = priceOf(item.key);
  const result = craftGain(item.recipe, price, priceOf, market);
  const complete = item.recipe.every((part) => priceOf(part.item) !== undefined);
  const cost = item.recipe.reduce((sum, part) => sum + (priceOf(part.item) ?? 0) * part.count, 0);
  return (
    <>
      <Table
        label="Materiali"
        stack
        head={["Materiale", "Quanti", "Prezzo", "Totale"]}
        rows={item.recipe.map((part) => {
          const each = priceOf(part.item);
          return [
            <Ref wiki={wiki} kind="oggetto" id={part.item} />,
            number(part.count),
            each === undefined ? "non in vendita" : number(each),
            each === undefined ? "—" : number(each * part.count),
          ];
        })}
      />
      <Facts
        rows={[
          ["Materiali", complete ? gold(cost) : "manca il prezzo di un materiale"],
          ["Si vende a", price === undefined ? "nessuno lo vende adesso" : gold(price)],
          ["Commissione di vendita", price !== undefined && gold(saleFee(price, market))],
          ["Commissione dell'ordine", price !== undefined && gold(orderFee(price, market))],
          ["Guadagno", result && (
            <span className={result.gain > 0 ? "up" : result.gain < 0 ? "down" : undefined}>
              {signed(result.gain)} Gold ({signed(Math.round(result.percent))}%)
            </span>
          )],
        ]}
      />
      <p className="fees">Se lo metti in vendita al prezzo più basso di adesso. Non conta la rarità che ti esce, né quanti pezzi ci sono in vendita.</p>
    </>
  );
}
