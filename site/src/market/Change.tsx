import { rounded } from "../logic/format";

/** A change in price, told by the arrow as well as the colour. */
export function Change({ value }: { value: number | null | undefined }) {
  if (value === null || value === undefined) return <span className="none">—</span>;
  if (value === 0) return <span>uguale</span>;
  return (
    <span className={value > 0 ? "up" : "down"}>
      <span aria-hidden="true">{value > 0 ? "▲ " : "▼ "}</span>
      {rounded(Math.abs(value))}%<span className="hidden">{value > 0 ? " in più" : " in meno"}</span>
    </span>
  );
}
