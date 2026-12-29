// The geometry the charts share.

/** A linear scale from the values to the pixels. */
export const scale = (from: number, to: number, start: number, end: number) => (value: number) =>
  to === from ? (start + end) / 2 : start + ((value - from) / (to - from)) * (end - start);

/** Round numbers from below `least` to above `most`, about `count` of them. */
export function ticks(least: number, most: number, count: number): number[] {
  const span = most - least || Math.max(1, Math.abs(most) * 0.1);
  const raw = span / count;
  const power = 10 ** Math.floor(Math.log10(raw));
  const step = Math.max(1, power * ([1, 2, 5, 10].find((one) => one * power >= raw) ?? 10));
  const first = Math.floor(least / step) * step;
  const list = [first];
  while (list.at(-1)! < most || list.length < 2) list.push(list.at(-1)! + step);
  return list;
}

/** Runs of neighbouring points; `null` breaks them. */
export function runs<T>(points: (T | null)[]): T[][] {
  const all: T[][] = [];
  let run: T[] = [];
  for (const point of points) {
    if (point !== null) run.push(point);
    else if (run.length) {
      all.push(run);
      run = [];
    }
  }
  if (run.length) all.push(run);
  return all;
}

export const line = (points: [number, number][]) =>
  points.map(([x, y], index) => `${index ? "L" : "M"}${x.toFixed(1)} ${y.toFixed(1)}`).join("");
