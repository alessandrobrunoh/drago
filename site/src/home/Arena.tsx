import { memo, useEffect, useRef, useState } from "react";
import { asset } from "../asset";
import { Loot } from "./Loot";
import { startArena, type ChestView } from "./fight";

// The arrows of the runic longbow; the one that stuns is only of this page.
const SPELLS = [
  ["q", "Ventaglio", "RunicFan"],
  ["w", "Freccia stordente", "RunicRunningShot"],
  ["e", "Frecce dal cielo", "RunicSkyRain"],
] as const;

// The fight writes into these elements on its own: `memo` keeps the page from
// drawing them again. Its own state is only the chest, and React then changes
// nothing that the fight has written.
export const Arena = memo(function Arena() {
  const fight = useRef<ReturnType<typeof startArena>>(null);
  const [chest, setChest] = useState<ChestView>(null);
  const opener = useRef<HTMLButtonElement>(null);
  const back = useRef(false);

  useEffect(() => {
    fight.current = startArena(setChest);
    return fight.current.stop;
  }, []);

  // The focus goes back where it was, once the button is there again.
  useEffect(() => {
    if (back.current) opener.current?.focus({ preventScroll: true });
    back.current = false;
  }, [chest]);

  function close(focus: boolean) {
    back.current = focus;
    fight.current?.closeChest();
  }

  return (
    <div className="arena" id="arena">
      <canvas className="arena-field" id="field" tabIndex={0} aria-label="L'arena di Vharok. Muoviti con un clic o con le frecce della tastiera, colpisci con Q, W ed E." />

      <div className="arena-title">
        <h1>Drago di Cenere</h1>
        <p>Un gioco d'azione in pixel art, da solo o online. Lui è Vharok: affrontalo subito, qui nella pagina.</p>
        <a className="button" href="#scarica">Come si gioca</a>
      </div>

      <div className="foe" id="foe">
        <span className="foe-name">Vharok, il Drago di Cenere</span>
        <div className="bar" role="meter" aria-label="Vita di Vharok" aria-valuemin={0} aria-valuemax={100} aria-valuenow={100} id="foe-life"><i /></div>
      </div>

      {chest?.state === "open" && <Loot loot={chest.loot} keyboard={chest.keyboard} onClose={close} />}

      <div className="actions">
        <div className="spells" role="group" aria-label="Abilità dell'arco">
          {SPELLS.map(([key, name, icon]) => (
            <button key={key} className="spell" type="button" data-spell={key} aria-label={`${key.toUpperCase()}, ${name}`} title={name}>
              <img src={asset(`spell-${icon}.png`)} alt="" /><i /><b /><kbd>{key.toUpperCase()}</kbd>
            </button>
          ))}
        </div>
        <div className="hint">
          <p id="hint" aria-live="polite">Clicca a terra per camminare. Usa Q, W ed E per colpirlo.</p>
          {chest?.state === "closed" && (
            // A click without a pointer comes from the keyboard.
            <button className="link" type="button" ref={opener} onClick={(event) => fight.current?.openChest(event.detail === 0)}>Apri il forziere</button>
          )}
          <button className="link" type="button" id="again" hidden>Richiamalo subito</button>
        </div>
      </div>
    </div>
  );
});
