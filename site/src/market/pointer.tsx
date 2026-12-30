import { useState } from "react";

/** What a chart of `count` columns is pointing at, by mouse, finger or arrows. */
export function usePointer(count: number) {
  const [pointed, setPointed] = useState<number | null>(null);
  const clamp = (index: number) => Math.max(0, Math.min(count - 1, index));
  const index = pointed === null || count === 0 ? null : clamp(pointed);
  /** `at` tells which column is under a pixel of the art of a drawing so wide. */
  const handlers = (at: (x: number, width: number) => number) => {
    const move = (event: React.PointerEvent<HTMLElement>) => {
      const canvas = event.currentTarget.querySelector("canvas");
      if (!canvas) return;
      const box = canvas.getBoundingClientRect();
      setPointed(clamp(at(((event.clientX - box.left) / box.width) * canvas.width, canvas.width)));
    };
    return {
      tabIndex: 0,
      onPointerDown: move,
      onPointerMove: move,
      // A finger leaves the screen: what it pointed at stays to be read.
      onPointerLeave: (event: React.PointerEvent) => {
        if (event.pointerType === "mouse") setPointed(null);
      },
      onBlur: () => setPointed(null),
      onKeyDown: (event: React.KeyboardEvent) => {
        const from = index ?? count;
        const to = { ArrowLeft: from - 1, ArrowRight: from + 1, Home: 0, End: count - 1 }[event.key];
        if (to !== undefined) setPointed(clamp(to));
        else if (event.key === "Escape") setPointed(null);
        else return;
        event.preventDefault();
      },
    };
  };
  return { index, handlers };
}

/** Built like the item card of the game: a ribbon with the name, then the facts. */
export function Tip({ title, lines, left }: { title: string; lines: string[]; left: number }) {
  return (
    <div className="tip" style={{ left }}>
      <p className="tip-name">{title}</p>
      {lines.map((line) => <p key={line}>{line}</p>)}
    </div>
  );
}

/** Where the box goes: beside the place pointed, without leaving the chart. */
export const tipLeft = (x: number, width: number) => Math.max(0, x > width / 2 ? x - 204 : Math.min(x + 12, width - 192));
