import { compact } from "../logic/format";

/** Room for the numbers on the left and, below, for the times. */
export const LEFT = 52;
export const RIGHT = 8;

/** Lines across a plot with their values on the left. */
export function Grid({ values, y, width }: { values: number[]; y: (value: number) => number; width: number }) {
  return (
    <g className="grid">
      {values.map((value) => (
        <g key={value}>
          <line x1={LEFT} x2={width - RIGHT} y1={y(value)} y2={y(value)} />
          <text x={LEFT - 6} y={y(value) + 5} textAnchor="end">{compact(value)}</text>
        </g>
      ))}
    </g>
  );
}
