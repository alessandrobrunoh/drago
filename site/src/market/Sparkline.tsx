import { line, runs, scale } from "../logic/chart";
import { rounded } from "../logic/format";

/** The average of each of the last seven days; a day without sales is a gap. */
export function Sparkline({ values }: { values: (number | null)[] }) {
  const sold = values.filter((value) => value !== null);
  if (sold.length === 0) return <span className="none">—</span>;
  const x = scale(0, values.length - 1, 3, 81);
  const y = scale(Math.min(...sold), Math.max(...sold), 21, 3);
  const points = values.map((value, index): [number, number] | null => (value === null ? null : [x(index), y(value)]));
  return (
    <svg className="spark" width="84" height="24" role="img" aria-label={`Ultimi 7 giorni: da ${rounded(sold[0]!)} a ${rounded(sold.at(-1)!)} Gold`}>
      <path className="gap" d={line(points.filter((point) => point !== null))} />
      {runs(points).map((run) =>
        run.length === 1 ? (
          <circle key={run[0]![0]} cx={run[0]![0]} cy={run[0]![1]} r="2" />
        ) : (
          <path key={run[0]![0]} d={line(run)} />
        ),
      )}
    </svg>
  );
}
