import { useEffect, useRef, useState } from "react";
import { asset } from "../asset";
import { animate, calm, draw, SPRITES } from "./stage";

const WEAPONS: { id: string; blow: string; name: string; spells: [string, string, string][] }[] = [
  {
    id: "RunicSabre", blow: "Slash", name: "Sciabola",
    spells: [
      ["RunicSlice", "Taglio", "Un colpo a cono davanti a te: 30 danni, fino a 5 nemici."],
      ["RunicWave", "Onda", "Una linea lunga 6 caselle: 70 danni, fino a 8 nemici."],
      ["RunicDance", "Danza", "Scatti in avanti e colpisci: 50 danni. Puoi rilanciarla fino a 3 volte."],
    ],
  },
  {
    id: "RunicFlamberge", blow: "Slash", name: "Flamberga",
    spells: [
      ["RunicThrust", "Affondo", "Avanzi di 2 caselle e colpisci: 50 danni."],
      ["RunicOverhead", "Fendente dall'alto", "Si carica per mezzo secondo, poi 90 danni in linea."],
      ["RunicTidalPull", "Mareggiata", "Raduna i nemici davanti a te e infligge 90 danni."],
    ],
  },
  {
    id: "RunicRecurve", blow: "Shoot", name: "Arco ricurvo",
    spells: [
      ["RunicArrow", "Freccia", "Attraversa i nemici: 22 danni, fino a 4."],
      ["RunicFan", "Ventaglio", "Cinque frecce a ventaglio da 48 danni."],
      ["RunicDragonArrow", "Freccia del drago", "125 danni, e di più a chi colpisce dopo il primo."],
    ],
  },
  {
    id: "RunicLongbow", blow: "Shoot", name: "Arco lungo",
    spells: [
      ["RunicRunningShot", "Tiro in corsa", "Schivi di 2 caselle e tiri: 45 danni."],
      ["RunicTrap", "Trappola", "Resta nascosta fino a 10 secondi, poi scatta: 55 danni."],
      ["RunicSkyRain", "Frecce dal cielo", "Otto volte 18 danni sull'area che scegli."],
    ],
  },
  {
    id: "RunicCrook", blow: "Cast", name: "Pastorale",
    spells: [
      ["RunicOrb", "Sfera", "Scoppia sul primo nemico: 25 danni lì intorno."],
      ["RunicCircle", "Cerchio", "Un'area che per 5 secondi colpisce 5 volte, 17 danni."],
      ["RunicGrip", "Morsa", "Stordisce per 0,8 secondi e infligge 130 danni."],
    ],
  },
  {
    id: "RunicRod", blow: "Cast", name: "Verga",
    spells: [
      ["RunicSpark", "Scintilla", "Colpisce un punto lontano: 22 danni a un nemico."],
      ["RunicBarrier", "Barriera", "Un muro largo 6 caselle, per 4 secondi: 36 danni."],
      ["RunicCataclysm", "Cataclisma", "125 danni lungo una linea, che resta accesa per 3 secondi."],
    ],
  },
];

export function Armoury() {
  const [chosen, setChosen] = useState(0);
  const stage = useRef<HTMLCanvasElement>(null);
  const weapon = WEAPONS[chosen]!;

  // Strikes as soon as it is chosen, then every three seconds.
  useEffect(() => {
    const element = stage.current!;
    const ctx = element.getContext("2d")!;
    let since = 0;
    return animate(element, () => {}, (now, step) => {
      since = (since + step) % 3;
      const blow = Math.floor(since / 0.08);
      const count = SPRITES[`arm${weapon.id}`]!.length;
      let index = 6 + blow < count ? 6 + blow : Math.floor(now / 0.16) % 6;
      if (calm.matches) index = 0;
      ctx.clearRect(0, 0, 96, 84);
      draw(ctx, `armBody${weapon.blow}`, index, 46, 58);
      draw(ctx, `arm${weapon.id}`, index, 46, 58);
    });
  }, [weapon]);

  return (
    <form className="window armoury" onSubmit={(event) => event.preventDefault()}>
      <fieldset className="weapons">
        <legend className="hidden">Scegli un'arma</legend>
        {WEAPONS.map(({ id, name }, index) => (
          <label key={id} title={name}>
            <input type="radio" name="weapon" aria-label={name} checked={index === chosen} onChange={() => setChosen(index)} />
            <span className="slot"><img src={asset(`item-${id}.png`)} alt="" /></span>
          </label>
        ))}
      </fieldset>
      <canvas ref={stage} className="stage" width={96} height={84} role="img" aria-label="Il tuo personaggio con l'arma scelta" />
      <div className="kit" aria-live="polite">
        <h3>{weapon.name}</h3>
        <ul>
          {weapon.spells.map(([icon, name, text]) => (
            <li key={icon}>
              <span className="slot"><img src={asset(`spell-${icon}.png`)} alt="" /></span>
              <p><strong>{name}</strong><br />{text}</p>
            </li>
          ))}
        </ul>
      </div>
    </form>
  );
}
