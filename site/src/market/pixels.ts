// The strokes of the charts: whole pixels, flat colours, a lighter edge and a
// darker side, as the sprites of the game. One unit is one pixel of the art.

export interface Paint {
  fill: string;
  light: string;
  dark: string;
}

export const NIGHT = "#211933";
export const LINE = "#383054";
export const PRICE: Paint = { fill: "#d98a00", light: "#ffc94d", dark: "#8a4a20" };
export const QUANTITY: Paint = { fill: "#3a9dc0", light: "#8cd7ff", dark: "#25607f" };

export function rect(ctx: CanvasRenderingContext2D, colour: string, x: number, y: number, w: number, h: number) {
  ctx.fillStyle = colour;
  ctx.fillRect(x, y, w, h);
}

/** A solid piece with its outline, if it is wide enough to carry one. */
export function block(ctx: CanvasRenderingContext2D, paint: Paint, x: number, y: number, w: number, h: number) {
  if (w > 4) {
    rect(ctx, NIGHT, x, y, w, h);
    x += 1;
    y += 1;
    w -= 2;
    h -= 1;
  }
  if (h <= 0) return;
  rect(ctx, paint.fill, x, y, w, h);
  if (w > 2) rect(ctx, paint.dark, x + w - 1, y, 1, h);
  rect(ctx, paint.light, x, y, w, 1);
}

/** A dotted line across, for the levels of the price. */
export function dots(ctx: CanvasRenderingContext2D, x: number, y: number, width: number) {
  for (let at = x; at < x + width; at += 4) rect(ctx, LINE, at, y, 2, 1);
}
