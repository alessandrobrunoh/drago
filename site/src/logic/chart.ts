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

/** Every other one of too many marks, still reaching the last. */
export function thin(marks: number[], most: number): number[] {
  if (marks.length <= most) return marks;
  const step = (marks[1]! - marks[0]!) * 2;
  return thin(Array.from({ length: Math.ceil((marks.at(-1)! - marks[0]!) / step) + 1 }, (_, one) => marks[0]! + one * step), most);
}
