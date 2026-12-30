import { useEffect, useRef } from "react";
import { rounded } from "../logic/format";
import { PRICE, rect } from "./pixels";

/** The price of the last seven days as seven columns; a dot where nothing was sold. */
export function Spark({ values }: { values: (number | null)[] }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const sold = values.filter((value) => value !== null);

  useEffect(() => {
    const ctx = canvas.current?.getContext("2d");
    if (!ctx) return;
    const least = Math.min(...sold);
    const span = Math.max(...sold) - least;
    ctx.clearRect(0, 0, 27, 12);
    values.forEach((value, day) => {
      if (value === null) return rect(ctx, "#6e5442", day * 4 + 1, 11, 1, 1);
      const tall = span ? 3 + Math.round(((value - least) / span) * 9) : 6;
      rect(ctx, PRICE.fill, day * 4, 12 - tall, 3, tall);
      rect(ctx, PRICE.light, day * 4, 12 - tall, 3, 1);
      rect(ctx, PRICE.dark, day * 4 + 2, 13 - tall, 1, tall - 1);
    });
  });

  if (sold.length === 0) return <span className="none">—</span>;
  return (
    <canvas
      ref={canvas}
      className="spark"
      width="27"
      height="12"
      role="img"
      aria-label={`Ultimi 7 giorni: da ${rounded(sold[0]!)} a ${rounded(sold.at(-1)!)} Gold`}
    />
  );
}
