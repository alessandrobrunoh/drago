import { useEffect, useRef, useState } from "react";
import { asset } from "../asset";
import { animate, calm, draw, SPRITES } from "./stage";

const WEAPONS: { id: string; blow: string; name: string; spells: [string, string, string][] }[] = [
  {
    id: "RunicSabre", blow: "Slash", name: "Spada",
    spells: [
      ["RunicStrike", "Colpo netto", "90 danni al nemico che scegli."],
      ["RunicSpin", "Giro di lama", "Un giro su te stesso: 55 danni a chi hai intorno."],
      ["RunicOverhead", "Fendente dall'alto", "170 danni davanti a te, e stordisce chi colpisce."],
      ["RunicDance", "Danza della lama", "Avanzi con tre giri di lama, 60 danni l'uno."],
      ["RunicHush", "Taglio del silenzio", "240 danni, e per 2 secondi nessuno lancia abilità."],
    ],
  },
  {
    id: "RunicLongbow", blow: "Shoot", name: "Arco",
    spells: [
      ["RunicFan", "Freccia multipla", "60 danni a chi hai davanti a cono, e lo rallenta."],
      ["RunicArrow", "Freccia perforante", "70 danni, e toglie difese fino a 3 volte."],
      ["RunicSkyArrow", "Freccia dal cielo", "160 danni nel punto che scegli, e stordisce per 2 secondi."],
      ["RunicExplosiveArrows", "Frecce esplosive", "Le prossime 10 frecce che colpiscono esplodono."],
      ["RunicDemonArrow", "Freccia demoniaca", "230 danni in linea, il doppio dal quarto nemico in poi."],
    ],
  },
  {
    id: "RunicRod", blow: "Cast", name: "Bastone da mago",
    spells: [
      ["RunicOrb", "Sfera", "85 danni al nemico che scegli."],
      ["RunicCircle", "Cerchio", "Resta a terra 4 secondi: 30 danni ogni secondo."],
      ["RunicBarrier", "Muro", "Largo 7 caselle, per 5 secondi: 130 danni a chi lo passa."],
      ["RunicFireArt", "Fire Art", "Segui un nemico per 3 secondi: i cerchi si aprono sotto di lui."],
      ["RunicMeteor", "Meteorite", "280 danni dove cade."],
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
