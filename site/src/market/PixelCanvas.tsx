import { useCallback, useEffect, useRef, useState } from "react";

interface Props {
  /** Height in pixels of the art. */
  height: number;
  /** Must paint the whole canvas of this size. */
  draw: (ctx: CanvasRenderingContext2D, width: number) => void;
  /** Words over the drawing, told its width in pixels of the art. */
  children?: (width: number, px: number) => React.ReactNode;
}

/**
 * A drawing as wide as its place, made of the pixels of the art: one is `--px`
 * pixels of the page, as everywhere on the site.
 */
export function PixelCanvas({ height, draw, children }: Props) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const [size, setSize] = useState({ width: 0, px: 2 });
  const box = useCallback((node: HTMLDivElement | null) => {
    if (!node) return;
    const observer = new ResizeObserver(([entry]) => {
      const px = Number(getComputedStyle(node).getPropertyValue("--px")) || 2;
      const width = Math.floor(entry!.contentRect.width / px);
      setSize((old) => (old.width === width && old.px === px ? old : { width, px }));
    });
    observer.observe(node);
    return () => observer.disconnect();
  }, []);
  const { width, px } = size;

  // After every render: the drawing is small and follows what is pointed.
  useEffect(() => {
    const ctx = canvas.current?.getContext("2d");
    if (!ctx || width === 0) return;
    ctx.clearRect(0, 0, width, height);
    draw(ctx, width);
  });

  return (
    <div ref={box} className="pixel-box">
      {width > 0 && (
        <div className="pixel-art" style={{ width: width * px }}>
          <canvas ref={canvas} width={width} height={height} style={{ width: width * px, height: height * px }} aria-hidden="true" />
          {children?.(width, px)}
        </div>
      )}
    </div>
  );
}
