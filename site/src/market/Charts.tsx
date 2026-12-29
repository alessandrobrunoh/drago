import { useState } from "react";
import type { Bucket } from "../data/types";
import { number, rounded } from "../logic/format";
import { DAY, slots, spanName, spanSize, type Range, type Slot } from "../logic/series";
import { LEFT, RIGHT } from "./Axes";
import { PricePlot } from "./PricePlot";
import { useWidth } from "./useWidth";
import { VolumePlot } from "./VolumePlot";

const long = new Intl.DateTimeFormat("it-IT", { weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
const day = new Intl.DateTimeFormat("it-IT", { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
export const when = (at: number, range: Range, size: number) =>
  range.source === "hours" ? long.format(at) : size === 1 ? day.format(at) : `dal ${day.format(at)} al ${day.format(at + (size - 1) * DAY)}`;

interface Props {
  buckets: Bucket[];
  range: Range;
  candles: boolean;
  average: boolean;
  now: number;
}

/**
 * The price and, below, the quantity: two plots on one time axis, one crosshair
 * and one box of figures for both.
 */
export function Charts({ candles, average, range, ...live }: Props) {
  const [ref, width] = useWidth();
  // The time of the span pointed at, not its place: it stays when data arrive.
  const [pointed, setPointed] = useState<number | null>(null);
  // While someone is reading the chart, new data wait.
  const [held, setHeld] = useState(live);
  if (pointed === null && (held.buckets !== live.buckets || held.now !== live.now)) setHeld(live);

  const size = spanSize(range, width - LEFT - RIGHT, candles ? 7 : 4);
  const all = slots(held.buckets, range, size, held.now);
  const step = (width - LEFT - RIGHT) / all.length;
  const x = (index: number) => LEFT + (index + 0.5) * step;
  const index = all.findIndex((slot) => slot.at === pointed);
  const hover = index < 0 ? null : index;

  const point = (next: number) => setPointed(all[Math.max(0, Math.min(all.length - 1, next))]!.at);
  const move = (event: React.PointerEvent<HTMLDivElement>) =>
    point(Math.floor((event.clientX - event.currentTarget.getBoundingClientRect().left - LEFT) / step));
  const keys = (event: React.KeyboardEvent) => {
    const from = hover ?? all.length;
    const to = { ArrowLeft: from - 1, ArrowRight: from + 1, Home: 0, End: all.length - 1 }[event.key];
    if (to !== undefined) point(to);
    else if (event.key !== "Escape") return;
    else setPointed(null);
    event.preventDefault();
  };

  return (
    <div ref={ref} className="charts">
      {width > 0 && (
        <>
          <p className="fees">Ogni punto: {spanName(range, size)}. Frecce, mouse o dito per leggere i valori.</p>
          <div
            className="hover-area"
            tabIndex={0}
            role="group"
            aria-label="Grafico di prezzo e quantità: con le frecce si scorrono i valori"
            onPointerDown={move}
            onPointerMove={move}
            // A finger leaves the screen: what it pointed at stays to be read.
            onPointerLeave={(event) => event.pointerType === "mouse" && setPointed(null)}
            onBlur={() => setPointed(null)}
            onKeyDown={keys}
          >
            <p className="plot-name">Prezzo, Gold</p>
            <PricePlot slots={all} width={width} height={width < 500 ? 200 : 260} candles={candles} average={average} x={x} hover={hover} />
            <p className="plot-name">Quantità venduta</p>
            <VolumePlot slots={all} range={range} width={width} x={x} hover={hover} />
            <div role="status">
              {hover !== null && (
                <Box slot={all[hover]!} range={range} size={size} average={average} left={x(hover) > width / 2 ? Math.max(0, x(hover) - 252) : Math.min(x(hover) + 12, width - 240)} />
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}

function Box({ slot, range, size, average, left }: { slot: Slot; range: Range; size: number; average: boolean; left: number }) {
  const { bucket } = slot;
  const rows: [string, string][] = bucket
    ? [
        ["media", `${rounded(bucket.average)} Gold`],
        ...(average ? [["media mobile", `${rounded(slot.trend!)} Gold`] as [string, string]] : []),
        ["apertura e chiusura", `${number(bucket.open)} e ${number(bucket.close)}`],
        ["minimo e massimo", `${number(bucket.low)} e ${number(bucket.high)}`],
        ["venduti", `${number(bucket.quantity)} in ${bucket.trades === 1 ? "1 vendita" : `${bucket.trades} vendite`}`],
      ]
    : [];
  return (
    <div className="tooltip" style={{ left }}>
      <p>{when(slot.at, range, size)}</p>
      {!bucket && <p>Nessuna vendita.</p>}
      <dl>
        {rows.map(([name, value]) => (
          <div key={name}>
            <dd>{value}</dd>
            <dt>{name}</dt>
          </div>
        ))}
      </dl>
    </div>
  );
}
