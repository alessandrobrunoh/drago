import { useEffect, useRef, useState } from "react";
import { asset } from "../asset";
import { animate, calm, draw, SPRITES } from "./stage";

const WEAPONS: { id: string; blow: string; name: string; spells: [string, string, string][] }[] = [
  {
    id: "Sword", blow: "Slash", name: "Spada",
    spells: [
      ["Thrust", "Affondo", "95 danni e una ferita: per un po' il nemico si cura meno."],
      ["Whirlwind", "Turbine", "Tre colpi da 100 a tutti quelli che hai intorno."],
      ["FuriousBlade", "Lama furiosa", "Per 8 secondi colpisci più forte e più in fretta."],
    ],
  },
  {
    id: "Bow", blow: "Shoot", name: "Arco",
    spells: [
      ["TripleArrow", "Tripla freccia", "Tre frecce a ventaglio, 80 danni ciascuna."],
      ["SkyArrow", "Freccia del cielo", "Cade dall'alto: 200 danni, e il nemico resta stordito."],
      ["ArrowRain", "Pioggia di frecce", "Sei ondate da 125 danni sull'area che scegli."],
    ],
  },
  {
    id: "HolyStaff", blow: "Cast", name: "Bastone sacro",
    spells: [
      ["HolyTouch", "Tocco di luce", "Cura un alleato."],
      ["HolyCircle", "Cerchio sacro", "Per 6 secondi benedice e cura chi resta nel cerchio."],
      ["Miracle", "Miracolo", "Toglie gli effetti negativi e cura tutti gli alleati vicini."],
    ],
  },
  {
    id: "FireStaff", blow: "Cast", name: "Bastone di fuoco",
    spells: [
      ["Fireball", "Palla di fuoco", "60 danni, poi il nemico continua a bruciare."],
      ["FireWall", "Muro di fuoco", "Respinge e brucia chi prova ad attraversarlo."],
      ["Meteor", "Meteorite", "750 danni su un'area. Ci mette un po' a cadere."],
    ],
  },
  {
    id: "Mace", blow: "Slash", name: "Mazza",
    spells: [
      ["HeavyBlow", "Colpo pesante", "60 danni, e il nemico diventa più debole e più lento."],
      ["Chain", "Catena", "120 danni, e tiri il nemico verso di te."],
      ["Earthquake", "Terremoto", "320 danni a tutti intorno, che restano storditi."],
    ],
  },
  {
    id: "DragonSpear", blow: "Point", name: "Lancia del drago",
    spells: [
      ["Claw", "Artiglio", "75 danni a tutti quelli che hai davanti."],
      ["Scales", "Scaglie", "Per 5 secondi subisci meno danni."],
      ["FireBreath", "Soffio di fuoco", "Quattro fiammate da 110 danni, e chi le prende brucia."],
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
      ctx.clearRect(0, 0, 96, 72);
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
      <canvas ref={stage} className="stage" width={96} height={72} role="img" aria-label="Il tuo personaggio con l'arma scelta" />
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
