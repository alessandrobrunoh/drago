// Small drawings in the pixels of the game, for the controls.

const draw = (width: number, height: number, path: string) => (
  <svg className="mark" viewBox={`0 0 ${width} ${height}`} shapeRendering="crispEdges" aria-hidden="true">
    <path d={path} fill="currentColor" />
  </svg>
);

export const Arrow = () => draw(7, 4, "M0 0h7v1H0zM1 1h5v1H1zM2 2h3v1H2zM3 3h1v1H3z");
export const Tick = () => draw(7, 5, "M6 0h1v2H6zM5 1h1v2H5zM4 2h1v2H4zM3 3h1v2H3zM2 2h1v2H2zM1 1h1v2H1zM0 1h1v1H0z");
