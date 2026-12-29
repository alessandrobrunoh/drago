import { change } from "../logic/format";

/** A change in price, told by the arrow and the sign as well as the colour. */
export function Change({ value }: { value: number | null | undefined }) {
  if (value === null || value === undefined) return <span className="none">—</span>;
  return <span className={value > 0 ? "up" : value < 0 ? "down" : undefined}>{change(value)}</span>;
}
