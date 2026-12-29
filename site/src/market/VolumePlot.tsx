import { scale, ticks } from "../logic/chart";
import type { Range, Slot } from "../logic/series";
import { Grid, LEFT, RIGHT } from "./Axes";

interface Props {
  slots: Slot[];
  range: Range;
  width: number;
  x: (index: number) => number;
  hover: number | null;
}

const FORMATS: Record<Range["key"], Intl.DateTimeFormatOptions> = {
  "24h": { hour: "2-digit", minute: "2-digit" },
  "7g": { weekday: "short", day: "numeric" },
  "30g": { day: "numeric", month: "short" },
  "1a": { month: "short", year: "2-digit" },
};

const HEIGHT = 120;
const BASE = 96;

/** The pieces sold in each span, on the same times as the price. */
export function VolumePlot({ slots, range, width, x, hover }: Props) {
  const marks = ticks(0, Math.max(1, ...slots.map((slot) => slot.bucket?.quantity ?? 0)), 2);
  const y = scale(0, marks.at(-1)!, BASE, 10);
  const step = (width - LEFT - RIGHT) / slots.length;
  const bar = Math.max(1, Math.min(24, step - 2));
  // The days of hourly spans are UTC days; the labels say the time of who reads.
  const format = new Intl.DateTimeFormat("it-IT", FORMATS[range.key]);
  // A label where its words change, if there is room after the one before.
  const labels: { at: number; text: string; left: number }[] = [];
  slots.forEach(({ at }, index) => {
    const text = format.format(at);
    const left = x(index);
    const room = left >= LEFT + 20 && left <= width - 30 && left - (labels.at(-1)?.left ?? -Infinity) >= 80;
    if (room && (index === 0 || format.format(slots[index - 1]!.at) !== text)) labels.push({ at, text, left });
  });

  return (
    <svg className="plot" width={width} height={HEIGHT} aria-hidden="true">
      <Grid values={marks} y={y} width={width} />
      {slots.map(({ at, bucket }, index) => {
        if (!bucket) return null;
        const top = Math.min(y(bucket.quantity), BASE - 1);
        const round = Math.min(4, bar / 2, BASE - top);
        const left = x(index) - bar / 2;
        return (
          <path
            key={at}
            className={index === hover ? "bar on" : "bar"}
            d={`M${left} ${BASE}V${top + round}Q${left} ${top} ${left + round} ${top}H${left + bar - round}Q${left + bar} ${top} ${left + bar} ${top + round}V${BASE}Z`}
          />
        );
      })}
      {labels.map(({ at, text, left }) => (
        <text key={at} className="time" x={left} y={HEIGHT - 6} textAnchor="middle">{text}</text>
      ))}
      {hover !== null && <line className="cross" x1={x(hover)} x2={x(hover)} y1="0" y2={BASE} />}
    </svg>
  );
}
