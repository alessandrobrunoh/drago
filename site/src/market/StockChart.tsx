import { blockSize, columns, type Column } from "../logic/depth";
import type { MarketDetail } from "../data/types";
import { number } from "../logic/format";
import { DataTable } from "../ui/DataTable";
import { PixelCanvas } from "./PixelCanvas";
import { block, PRICE, QUANTITY, rect } from "./pixels";
import { Tip, tipLeft, usePointer } from "./pointer";

/** Blocks in the tallest column, at most. */
const TALL = 8;
const BASE = 66;
const HEIGHT = 68;
/** Between those who buy and those who sell. */
const BETWEEN = 8;

const prices = (one: Column) =>
  one.least === one.most ? `A ${number(one.least)} Gold` : `Da ${number(one.least)} a ${number(one.most)} Gold`;
const pieces = (one: Column) => `${number(one.quantity)} ${one.side === "sell" ? "in vendita" : "richiesti"}`;

/** How many pieces there are at each price, as piles of blocks. */
export function StockChart({ sell, buy }: Pick<MarketDetail, "sell" | "buy">) {
  const piles = columns(sell, buy);
  const { index, handlers } = usePointer(piles.length);
  if (piles.length === 0) return <p>Adesso nessuno lo vende e nessuno lo cerca.</p>;

  const size = blockSize(Math.max(...piles.map((one) => one.quantity)), TALL);
  const gap = piles.some((one) => one.side === "buy") && piles.some((one) => one.side === "sell") ? BETWEEN : 0;
  const buys = piles.filter((one) => one.side === "buy").length;
  // Where each column starts and how wide it is, in pixels of the art.
  const layout = (width: number) => {
    const wide = Math.min(20, Math.floor((width - gap) / piles.length));
    const start = Math.floor((width - gap - wide * piles.length) / 2);
    return { wide, left: (place: number) => start + place * wide + (place >= buys ? gap : 0) };
  };

  const draw = (ctx: CanvasRenderingContext2D, width: number) => {
    const { wide, left } = layout(width);
    const side = Math.min(8, wide - 1);
    rect(ctx, "#6e5442", 0, BASE, width, 2);
    piles.forEach((pile, place) => {
      const x = left(place) + Math.floor((wide - side) / 2);
      if (place === index) rect(ctx, "#4a4070", left(place), 0, wide, BASE);
      const count = Math.ceil(pile.quantity / size);
      for (let one = 0; one < count; one++) {
        block(ctx, pile.side === "sell" ? PRICE : QUANTITY, x, BASE - (one + 1) * 8, side, 8);
      }
    });
  };

  const cheapest = sell.length ? Math.min(...sell.map((one) => one.price)) : undefined;
  const dearest = buy.length ? Math.max(...buy.map((one) => one.price)) : undefined;
  return (
    <>
      <h3>Quanti ce ne sono a ogni prezzo</h3>
      <p>
        {cheapest !== undefined ? `Il più economico costa ${number(cheapest)}` : "Adesso nessuno lo vende"};{" "}
        {dearest !== undefined ? `chi compra offre al massimo ${number(dearest)}.` : "nessuno lo cerca."}
      </p>
      <ul className="legend">
        {buys > 0 && <li><i className="key quantity" />Chi compra</li>}
        {buys < piles.length && <li><i className="key price" />Chi vende</li>}
        <li>Ogni blocco = {size === 1 ? "1 pezzo" : `fino a ${number(size)} pezzi`}</li>
      </ul>
      <div
        className="chart"
        role="group"
        aria-label="Grafico dei pezzi a ogni prezzo: con le frecce si scorrono i prezzi"
        {...handlers((x, width) => {
          const { wide, left } = layout(width);
          return piles.findIndex((_, place) => x < left(place) + wide + (place === buys - 1 ? gap / 2 : 0));
        })}
      >
        <PixelCanvas height={HEIGHT} draw={draw}>
          {(width, px) => {
            const { wide, left } = layout(width);
            const centre = (place: number) => (left(place) + wide / 2) * px;
            // Without room for every price, the ends of each side.
            const named = (place: number) => wide * px >= 40 || [0, buys - 1, buys, piles.length - 1].includes(place);
            const pile = index === null ? undefined : piles[index]!;
            return (
              <>
                <div className="price-row">
                  {piles.map((one, place) =>
                    named(place) ? <span key={`${one.side}${one.least}`} style={{ left: centre(place) }}>{number(one.least)}</span> : null,
                  )}
                </div>
                <div role="status">
                  {pile && <Tip title={prices(pile)} lines={[pieces(pile)]} left={tipLeft(centre(index!), width * px)} />}
                </div>
              </>
            );
          }}
        </PixelCanvas>
      </div>
      <details className="more">
        <summary>Mostra i numeri</summary>
        <DataTable
          label="Pezzi a ogni prezzo"
          prefix="q"
          rows={piles}
          rowKey={(one) => `${one.side}${one.least}`}
          sort={{ key: "prezzo", down: false }}
          columns={[
            { key: "prezzo", name: "Prezzo", value: (one) => one.least, cell: prices },
            { key: "pezzi", name: "Pezzi", value: (one) => one.quantity, cell: pieces },
          ]}
        />
      </details>
    </>
  );
}
