// The keys and the place of a list to choose from, as the WAI-ARIA
// "select-only combobox" pattern asks.

import { fold } from "./catalog";

/** Where a key moves the active option; `undefined` if it moves nothing. */
export function step(key: string, at: number, count: number): number | undefined {
  const to = { ArrowUp: at - 1, ArrowDown: at + 1, PageUp: at - 10, PageDown: at + 10, Home: 0, End: count - 1 }[key];
  return to === undefined ? undefined : Math.max(0, Math.min(count - 1, to));
}

/**
 * The option that the letters typed so far point at, looking from the active
 * one. One letter typed again goes through those that start with it.
 */
export function typed(labels: string[], letters: string, at: number): number | undefined {
  const wanted = fold(letters);
  const one = [...wanted].every((letter) => letter === wanted[0]);
  const start = one ? at + 1 : at;
  const find = (prefix: string) =>
    labels.map((_, index) => (start + index) % labels.length).find((index) => fold(labels[index]!).startsWith(prefix));
  return find(wanted) ?? (one ? find(wanted[0]!) : undefined);
}

export interface Place {
  left: number;
  width: number;
  top?: number;
  bottom?: number;
  maxHeight: number;
}

const MARGIN = 8;
const TALLEST = 420;
const ENOUGH = 240;

/**
 * Under the box; above it only when too little fits below and there is more
 * room there. Never past the sides of the window, nor over what ends at `head`.
 */
export function place(
  box: { left: number; top: number; bottom: number; width: number },
  view: { width: number; height: number; head: number },
  wanted: number,
): Place {
  const width = Math.min(view.width - MARGIN * 2, Math.max(box.width, 300));
  const left = Math.max(MARGIN, Math.min(box.left, view.width - MARGIN - width));
  const below = view.height - box.bottom - MARGIN;
  const above = box.top - MARGIN - Math.max(0, view.head);
  const up = below < Math.min(wanted, ENOUGH) && above > below;
  const maxHeight = Math.max(0, Math.min(TALLEST, up ? above : below));
  return up ? { left, width, bottom: view.height - box.top + 2, maxHeight } : { left, width, top: box.bottom + 2, maxHeight };
}
