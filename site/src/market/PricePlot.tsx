import { line, runs, scale, ticks } from "../logic/chart";
import type { Slot } from "../logic/series";
import { Grid, LEFT, RIGHT } from "./Axes";

interface Props {
  slots: Slot[];
  width: number;
  height: number;
  candles: boolean;
  average: boolean;
  /** The centre of a slot. */
  x: (index: number) => number;
  hover: number | null;
}

/** The price: a line with its band of lowest and highest, or candles. */
export function PricePlot({ slots, width, height, candles, average, x, hover }: Props) {
  const all = slots.flatMap((slot) =>
    slot.bucket ? [slot.bucket.low, slot.bucket.high, ...(average ? [slot.trend!] : [])] : [],
  );
  const marks = ticks(Math.min(...all), Math.max(...all), 4);
  const y = scale(marks[0]!, marks.at(-1)!, height - 8, 10);
  const points = (read: (slot: Slot) => number) =>
    slots.map((slot, index): [number, number] | null => (slot.bucket ? [x(index), y(read(slot))] : null));
  const prices = runs(points((slot) => slot.bucket!.average));
  const lows = runs(points((slot) => slot.bucket!.low));
  const highs = runs(points((slot) => slot.bucket!.high));
  const step = (width - LEFT - RIGHT) / slots.length;
  const body = Math.max(3, Math.min(12, step - 2));

  return (
    <svg className="plot" width={width} height={height} aria-hidden="true">
      <Grid values={marks} y={y} width={width} />
      {candles ? (
        slots.map(({ at, bucket }, index) => {
          if (!bucket) return null;
          const { open, close, high, low } = bucket;
          const up = close >= open;
          const top = y(Math.max(open, close));
          const tall = Math.max(1.5, y(Math.min(open, close)) - top);
          return (
            // A rise is hollow and a fall is full, whatever the colours seem.
            <g key={at} className={up ? "candle rise" : "candle fall"}>
              <path d={`M${x(index)} ${y(high)}V${top}M${x(index)} ${top + tall}V${y(low)}`} />
              <rect x={x(index) - body / 2} y={top} width={body} height={tall} />
            </g>
          );
        })
      ) : (
        <g className="price">
          {prices.map((run, index) => {
            const start = run[0]![0];
            const previous = prices[index - 1]?.at(-1);
            return (
              <g key={start}>
                {/* Nothing sold in between: joined, but not as if it were known. */}
                {previous && <path className="gap" d={line([previous, run[0]!])} />}
                {run.length === 1 ? (
                  <>
                    <path className="whisker" d={line([lows[index]![0]!, highs[index]![0]!])} />
                    <circle cx={start} cy={run[0]![1]} r="4" />
                  </>
                ) : (
                  <>
                    <path className="band" d={`${line([...highs[index]!, ...[...lows[index]!].reverse()])}Z`} />
                    <path className="line" d={line(run)} />
                  </>
                )}
              </g>
            );
          })}
        </g>
      )}
      {average && runs(points((slot) => slot.trend!)).map((run) => <path key={run[0]![0]} className="trend" d={line(run)} />)}
      {hover !== null && (
        <>
          <line className="cross" x1={x(hover)} x2={x(hover)} y1="0" y2={height} />
          {!candles && slots[hover]?.bucket && <circle className="dot" cx={x(hover)} cy={y(slots[hover].bucket.average)} r="4.5" />}
        </>
      )}
    </svg>
  );
}
