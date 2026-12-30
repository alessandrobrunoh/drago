import { useEffect, useRef } from "react";
import { animate, calm, draw, SPRITES } from "./stage";

interface Props {
  name: string;
  /** Milliseconds a frame stays. */
  ms: number;
  boss?: boolean;
  label?: string;
}

export function Sprite({ name, ms, boss, label }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const frames = SPRITES[name]!;
  // Room for every frame around the same point on the ground.
  const left = Math.max(...frames.map((f) => f[4]));
  const top = Math.max(...frames.map((f) => f[5]));
  const width = left + Math.max(...frames.map((f) => f[2] - f[4]));
  const height = top + Math.max(...frames.map((f) => f[3] - f[5]));

  useEffect(() => {
    const element = canvas.current!;
    const ctx = element.getContext("2d")!;
    let shown = -1;
    const show = (index: number) => {
      if (index === shown) return;
      shown = index;
      ctx.clearRect(0, 0, element.width, element.height);
      draw(ctx, name, index, left, top);
    };
    return animate(element, () => show(0), (now) => show(calm.matches ? 0 : Math.floor((now * 1000) / ms) % frames.length));
  }, [name, ms, left, top, frames]);

  return (
    <span className={boss ? "sprite boss" : "sprite"} role={label ? "img" : undefined} aria-label={label}>
      <canvas ref={canvas} width={width} height={height} style={{ width: `calc(${width} * var(--one))` }} />
    </span>
  );
}
