import { memo, useEffect } from "react";
import { asset } from "../asset";
import { startArena } from "./fight";

// The arrows of the runic longbow; the one that stuns is only of this page.
const SPELLS = [
  ["q", "Ventaglio", "RunicFan"],
  ["w", "Freccia stordente", "RunicRunningShot"],
  ["e", "Frecce dal cielo", "RunicSkyRain"],
] as const;

// The fight writes into these elements on its own: `memo` keeps React from
// drawing them again.
export const Arena = memo(function Arena() {
  useEffect(() => startArena(), []);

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
          <button className="link" type="button" id="again" hidden>Richiamalo subito</button>
        </div>
      </div>
    </div>
  );
});
