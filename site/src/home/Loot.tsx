// What is in the chest Vharok leaves, over it.

import { useEffect, useRef } from "react";
import { Link } from "react-router";
import { Icon } from "../ui/Icon";

/** The names the game gives to what the chest can hold. */
const NAMES: Record<string, string> = {
  dragon_scale: "5 Scaglie di drago",
  leather_helmet: "Elmo di cuoio",
  plate_helmet: "Elmo di piastre",
  cloth_hood: "Cappuccio di stoffa",
  leather_jacket: "Giacca di cuoio",
  plate_armor: "Corazza di piastre",
  cloth_robe: "Tunica di stoffa",
  leather_boots: "Stivali di cuoio",
  plate_boots: "Stivali di piastre",
  cloth_sandals: "Sandali di stoffa",
  vharok_cub: "Cucciolo di Vharok",
};

interface Props {
  loot: string[];
  /** Opened from the keyboard: the focus comes in. */
  keyboard: boolean;
  /** `focus` says that the focus was inside, and must go back. */
  onClose: (focus: boolean) => void;
}

export function Loot({ loot, keyboard, onClose }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const close = () => onClose(box.current!.contains(document.activeElement));

  useEffect(() => {
    if (keyboard) button.current!.focus({ preventScroll: true });
  }, [keyboard]);

  useEffect(() => {
    const escape = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
    };
    addEventListener("keydown", escape);
    return () => removeEventListener("keydown", escape);
  });

  return (
    <div className="window loot" role="dialog" aria-labelledby="t-loot" ref={box}>
      <div className="loot-head">
        <h2 id="t-loot">Nel forziere</h2>
        <button className="link" type="button" ref={button} onClick={close}>Chiudi</button>
      </div>
      <ul>
        {loot.map((key, index) => (
          <li key={index}>
            <span className="slot"><Icon kind="items" name={key} fit={36} /></span>
            <Link to={`/wiki/oggetto/${key}`}>{NAMES[key]}</Link>
          </li>
        ))}
      </ul>
    </div>
  );
}
