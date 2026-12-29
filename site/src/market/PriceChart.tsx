import { thin, ticks } from "../logic/chart";
import { compact, number } from "../logic/format";
import { DAY, type Point, type Range } from "../logic/history";
import { PixelCanvas } from "./PixelCanvas";
import { block, dots, NIGHT, PRICE, QUANTITY, rect } from "./pixels";
import { Tip, tipLeft, usePointer } from "./pointer";

const day = new Intl.DateTimeFormat("it-IT", { day: "numeric", month: "short", timeZone: "UTC" });
const month = new Intl.DateTimeFormat("it-IT", { month: "short", year: "2-digit", timeZone: "UTC" });
export const when = (at: number, range: Range) =>
  range.span === 1 ? day.format(at) : `${day.format(at)} – ${day.format(at + (range.span - 1) * DAY)}`;

// Heights in pixels of the art: the price above, the quantities below.
const HEIGHT = 108;
const PRICE_TOP = 6;
const PRICE_BOTTOM = 60;
const BASE = 104;
const TALLEST = 30;
/** Room for the prices on the left. */
const GUTTER = 24;

/** The price as steps and, under it, the pieces sold, on the same days. */
export function PriceChart({ points, range }: { points: Point[]; range: Range }) {
  const { index, handlers } = usePointer(points.length);
  const levels = points.flatMap((one) => (one.level === null ? [] : [one.level]));
  // Three or four prices are enough to read the line.
  const marks = thin(ticks(Math.min(...levels), Math.max(...levels), 3), 4);
  const y = (price: number) =>
    Math.round(PRICE_BOTTOM - ((price - marks[0]!) / (marks.at(-1)! - marks[0]!)) * (PRICE_BOTTOM - PRICE_TOP));
  const most = Math.max(1, ...points.map((one) => one.quantity));
  const best = points.findIndex((one) => one.quantity === most);
  const tall = (quantity: number) => Math.max(3, Math.round((quantity / most) * TALLEST));
  const edge = (width: number, place: number) => GUTTER + Math.floor((place * (width - GUTTER)) / points.length);

  const draw = (ctx: CanvasRenderingContext2D, width: number) => {
    marks.forEach((mark) => dots(ctx, GUTTER, y(mark), width - GUTTER));
    rect(ctx, "#6e5442", GUTTER, BASE, width - GUTTER, 1);
    if (index !== null) rect(ctx, "#4a4070", edge(width, index), 0, edge(width, index + 1) - edge(width, index), BASE);
    points.forEach((point, place) => {
      if (point.quantity === 0) return;
      const left = edge(width, place);
      const room = edge(width, place + 1) - left;
      const gap = room > 6 ? 2 : room > 3 ? 1 : 0;
      block(ctx, QUANTITY, left + gap, BASE - tall(point.quantity), room - gap, tall(point.quantity));
    });
    // The outline first, all of it, so that it never cuts the line.
    for (const outline of [true, false]) {
      points.forEach((point, place) => {
        if (point.level === null) return;
        const left = edge(width, place);
        const top = y(point.level) - 1;
        const before = points[place - 1]?.level ?? null;
        const colour = outline ? NIGHT : point.price === null ? PRICE.dark : PRICE.fill;
        const grow = outline ? 1 : 0;
        const bar = (x: number, from: number, w: number, h: number) =>
          rect(ctx, colour, x - grow, from - grow, w + grow * 2, h + grow * 2);
        if (before !== null) {
          const old = y(before) - 1;
          bar(left, Math.min(old, top), 2, Math.abs(old - top) + 2);
        }
        const wide = edge(width, place + 1) - left;
        bar(left, top, wide, 2);
        if (!outline && point.price !== null) rect(ctx, PRICE.light, left, top, wide, 1);
      });
    }
    // A square marks what is pointed at, or the price of today.
    const mark = index ?? points.length - 1;
    const level = points[mark]!.level;
    if (level !== null) {
      const x = Math.min(width - 6, Math.round((edge(width, mark) + edge(width, mark + 1)) / 2) - 3);
      rect(ctx, NIGHT, x, y(level) - 3, 6, 6);
      rect(ctx, "#fff7ce", x + 1, y(level) - 2, 4, 4);
    }
  };

  return (
    <div
      className="chart"
      role="group"
      aria-label="Grafico di prezzo e vendite: con le frecce si scorrono i giorni"
      {...handlers((x, width) => Math.floor(((x - GUTTER) * points.length) / (width - GUTTER)))}
    >
      <PixelCanvas height={HEIGHT} draw={draw}>
        {(width, px) => {
          const centre = (place: number) => ((edge(width, place) + edge(width, place + 1)) / 2) * px;
          const dates = width < 200 ? 4 : 5;
          const shown = Array.from({ length: dates }, (_, one) => Math.round((one * (points.length - 1)) / (dates - 1)));
          const point = index === null ? undefined : points[index]!;
          return (
            <>
              {marks.map((mark) => (
                <span key={mark} className="price-label" style={{ top: y(mark) * px, width: (GUTTER - 2) * px }}>{compact(mark)}</span>
              ))}
              {points[best]!.quantity > 0 && (
                <span
                  className="best-label"
                  style={{ left: Math.min(width * px - 24, centre(best)), top: (BASE - tall(most)) * px }}
                >
                  {number(most)}
                </span>
              )}
              {shown.map((place, one) => (
                <span
                  key={place}
                  className="date-label"
                  style={
                    one === 0 ? { left: GUTTER * px } : one === dates - 1 ? { right: 0 } : { left: centre(place), transform: "translateX(-50%)" }
                  }
                >
                  {range.span === 1 ? day.format(points[place]!.at) : month.format(points[place]!.at)}
                </span>
              ))}
              <div role="status">
                {point && (
                  <Tip
                    title={when(point.at, range)}
                    lines={
                      point.price === null
                        ? ["Nessuna vendita"]
                        : [`Prezzo: ${number(Math.round(point.price))} Gold`, `Venduti: ${number(point.quantity)}`]
                    }
                    left={tipLeft(centre(index!), width * px)}
                  />
                )}
              </div>
            </>
          );
        }}
      </PixelCanvas>
    </div>
  );
}
