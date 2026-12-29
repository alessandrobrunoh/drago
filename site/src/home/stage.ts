// The sheet of what moves, and the loop that draws it.

import { asset } from "../asset";
import sprites from "../sprites.json";

/** x, y, width, height and the point on the ground. */
export type Frame = [number, number, number, number, number, number];

export const SPRITES = sprites as unknown as Record<string, Frame[]>;

const sheet = new Image();
sheet.src = asset("sprites.png");
export const ready = sheet.decode();
export const calm = matchMedia("(prefers-reduced-motion: reduce)");

/** Draws a frame with its point on the ground at x, y. */
export function draw(ctx: CanvasRenderingContext2D, name: string, index: number, x: number, y: number, flip = false) {
  const frame = SPRITES[name]?.[index];
  if (!frame) return;
  const [sx, sy, w, h, ax, ay] = frame;
  x = Math.round(x);
  y = Math.round(y) - ay;
  if (!flip) return ctx.drawImage(sheet, sx, sy, w, h, x - ax, y, w, h);
  ctx.save();
  ctx.scale(-1, 1);
  ctx.drawImage(sheet, sx, sy, w, h, -x - ax, y, w, h);
  ctx.restore();
}

/**
 * Calls `frame(seconds, step)` only while the element is on the screen.
 * Returns how to stop.
 */
export function whileVisible(element: Element, frame: (now: number, step: number) => void): () => void {
  let request = 0;
  let last = 0;
  const tick = (now: number) => {
    request = requestAnimationFrame(tick);
    // The first frame can be a little older than the moment it was asked.
    const step = Math.max(0, Math.min(0.05, (now - last) / 1000));
    last = now;
    frame(now / 1000, step);
  };
  const observer = new IntersectionObserver(([entry]) => {
    cancelAnimationFrame(request);
    if (!entry?.isIntersecting) return;
    last = performance.now();
    request = requestAnimationFrame(tick);
  });
  observer.observe(element);
  return () => {
    observer.disconnect();
    cancelAnimationFrame(request);
  };
}

/** Starts an animation once the sheet is there. Returns how to stop it. */
export function animate(element: Element, start: () => void, frame: (now: number, step: number) => void): () => void {
  let stop: (() => void) | undefined;
  let gone = false;
  void ready.then(() => {
    if (gone) return;
    start();
    stop = whileVisible(element, frame);
  });
  return () => {
    gone = true;
    stop?.();
  };
}
