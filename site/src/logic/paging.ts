// Which rows and which page numbers a paginated table shows.

export const SIZES = [10, 20, 50] as const;

export function paging(total: number, asked: string | null, size: number) {
  const pages = Math.max(1, Math.ceil(total / size));
  const page = Math.min(pages, Math.max(1, Math.floor(Number(asked)) || 1));
  const from = (page - 1) * size;
  return { page, pages, from, to: Math.min(total, from + size) };
}

/** The first, the last and those around the current one; `null` is a jump. */
export function pageList(page: number, pages: number): (number | null)[] {
  const shown = [...new Set([1, page - 1, page, page + 1, pages])]
    .filter((one) => one >= 1 && one <= pages)
    .sort((a, b) => a - b);
  return shown.flatMap((one, index) => (index && one - shown[index - 1]! > 1 ? [null, one] : [one]));
}

/** Rows without a value stay at the bottom, whichever the direction. */
export function compare(a: string | number | null | undefined, b: string | number | null | undefined, down: boolean) {
  const x = a ?? null;
  const y = b ?? null;
  if (x === null || y === null) return Number(x === null) - Number(y === null);
  const order = typeof x === "string" ? x.localeCompare(String(y), "it", { numeric: true }) : x - Number(y);
  return down ? -order : order;
}
