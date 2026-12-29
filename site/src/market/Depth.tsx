import { useState } from "react";
import type { MarketDetail } from "../data/types";
import { line, scale, ticks } from "../logic/chart";
import { compact, number } from "../logic/format";
import { depth } from "../logic/series";
import { Table } from "../wiki/parts";
import { Grid, LEFT, RIGHT } from "./Axes";
import { useWidth } from "./useWidth";

const HEIGHT = 200;
const BASE = 172;

/** How many pieces are asked or offered up to each price. */
export function Depth({ sell, buy }: Pick<MarketDetail, "sell" | "buy">) {
  const [ref, width] = useWidth();
  const [pointed, setPointed] = useState<number | null>(null);
  const sells = depth(sell, "sell");
  const buys = depth(buy, "buy");
  if (sells.length === 0 && buys.length === 0) return <p>Nessuno lo vende e nessuno lo cerca adesso.</p>;

  const prices = [...buys].reverse().concat(sells).map((step) => step.price);
  const least = Math.min(...prices);
  const most = Math.max(...prices);
  const margin = Math.max(1, (most - least) * 0.08);
  const x = scale(least - margin, most + margin, LEFT, width - RIGHT);
  const marks = ticks(0, Math.max(sells.at(-1)?.total ?? 0, buys.at(-1)?.total ?? 0, 1), 3);
  const y = scale(0, marks.at(-1)!, BASE, 18);
  // Stairs going away from the spread.
  const stairs = (steps: { price: number; total: number }[], end: number) => {
    const points: [number, number][] = [[x(steps[0]!.price), BASE]];
    steps.forEach((step, index) => {
      points.push([x(step.price), y(step.total)], [index + 1 < steps.length ? x(steps[index + 1]!.price) : end, y(step.total)]);
    });
    return { line: line(points), area: `${line([...points, [end, BASE]])}Z` };
  };
  const best = { sell: sells[0]?.price, buy: buys[0]?.price };
  const at = pointed === null ? undefined : prices[Math.max(0, Math.min(prices.length - 1, pointed))]!;
  const said = (price: number) =>
    best.sell !== undefined && price >= best.sell
      ? `Fino a ${number(price)} Gold ne compri ${number(sells.filter((step) => step.price <= price).at(-1)!.total)}`
      : `Da ${number(price)} Gold in su ne cercano ${number(buys.filter((step) => step.price >= price).at(-1)!.total)}`;
  const nearest = (event: React.PointerEvent<HTMLDivElement>) => {
    const left = event.clientX - event.currentTarget.getBoundingClientRect().left;
    const gaps = prices.map((price) => Math.abs(x(price) - left));
    setPointed(gaps.indexOf(Math.min(...gaps)));
  };
  const keys = (event: React.KeyboardEvent) => {
    const move = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (move === undefined) return;
    event.preventDefault();
    setPointed((old) => Math.max(0, Math.min(prices.length - 1, (old ?? buys.length - (move > 0 ? 1 : 0)) + move)));
  };

  return (
    <>
      <ul className="legend">
        <li><i className="key buy" />Richieste di acquisto</li>
        <li><i className="key sell" />Offerte di vendita</li>
      </ul>
      <p className="fees">
        {best.sell !== undefined && best.buy !== undefined
          ? `Spread: ${number(best.sell - best.buy)} Gold tra chi vende (${number(best.sell)}) e chi compra (${number(best.buy)}).`
          : best.sell === undefined ? "Nessuno lo vende adesso." : "Nessuno lo cerca adesso."}
      </p>
      <div
        ref={ref}
        className="charts hover-area"
        tabIndex={0}
        role="group"
        aria-label="Profondità del mercato: con le frecce si scorrono i prezzi"
        onPointerDown={nearest}
        onPointerMove={nearest}
        onPointerLeave={(event) => event.pointerType === "mouse" && setPointed(null)}
        onBlur={() => setPointed(null)}
        onKeyDown={keys}
      >
        <p className="plot-name">Pezzi, per prezzo in Gold</p>
        {width > 0 && (
          <svg className="plot" width={width} height={HEIGHT} aria-hidden="true">
            <Grid values={marks} y={y} width={width} />
            {best.sell !== undefined && best.buy !== undefined && (
              <rect className="spread" x={x(best.buy)} width={Math.max(0, x(best.sell) - x(best.buy))} y="18" height={BASE - 18} />
            )}
            {buys.length > 0 && (
              <g className="depth buy">
                <path className="area" d={stairs(buys, LEFT).area} />
                <path className="line" d={stairs(buys, LEFT).line} />
              </g>
            )}
            {sells.length > 0 && (
              <g className="depth sell">
                <path className="area" d={stairs(sells, width - RIGHT).area} />
                <path className="line" d={stairs(sells, width - RIGHT).line} />
              </g>
            )}
            {ticks(least, most, width < 500 ? 3 : 6)
              .filter((value) => x(value) > LEFT + 14 && x(value) < width - 24)
              .map((value) => <text key={value} className="time" x={x(value)} y={HEIGHT - 8} textAnchor="middle">{compact(value)}</text>)}
            {at !== undefined && <line className="cross" x1={x(at)} x2={x(at)} y1="10" y2={BASE} />}
          </svg>
        )}
        <p className="readout" role="status">{at !== undefined && said(at)}</p>
      </div>
      <details className="more">
        <summary>Mostra i dati</summary>
        <Table
          label="Profondità del mercato"
          head={["Lato", "Prezzo", "Pezzi fin qui"]}
          rows={[
            ...sells.map((step) => ["Vendita", number(step.price), number(step.total)]),
            ...buys.map((step) => ["Acquisto", number(step.price), number(step.total)]),
          ]}
        />
      </details>
    </>
  );
}
