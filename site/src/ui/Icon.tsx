import icons from "../icons.json";
import type { IconKind } from "../logic/catalog";

type Place = [x: number, y: number, width: number, height: number];

const [sheetWidth = 0, sheetHeight = 0] = icons.size;

interface Props {
  kind: IconKind;
  name: string;
  /** Whole multiples only, so that the pixels stay square. */
  scale?: number;
  /** The side of a box to fill as much as a whole multiple allows. */
  fit?: number;
}

export function Icon({ kind, name, scale = 2, fit }: Props) {
  const place = (icons[kind] as unknown as Record<string, Place | undefined>)[name];
  // Content newer than the icons: an empty square.
  if (!place) return <span className="icon" />;
  const [x, y, width, height] = place;
  const times = fit ? Math.max(1, Math.floor(fit / Math.max(width, height))) : scale;
  return (
    <span
      className="icon"
      aria-hidden="true"
      style={{
        width: width * times,
        height: height * times,
        backgroundPosition: `${-x * times}px ${-y * times}px`,
        backgroundSize: `${sheetWidth * times}px ${sheetHeight * times}px`,
      }}
    />
  );
}
