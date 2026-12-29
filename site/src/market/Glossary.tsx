import { MERCHANT_RATE } from "../logic/economy";
import { percent } from "../logic/format";

const WORDS: [string, string][] = [
  ["Si vende a", "il prezzo più basso a cui qualcuno lo vende, con i pezzi a quel prezzo."],
  ["Si compra a", "il prezzo più alto a cui qualcuno lo cerca, con i pezzi richiesti."],
  ["Spread", "differenza tra chi vende e chi compra. In percentuale, sul prezzo di vendita."],
  ["24 ore", "l'ultimo prezzo pagato rispetto all'ultimo di prima di queste 24 ore."],
  ["Venduti e Valore", "pezzi venduti nelle ultime 24 ore e Gold passati di mano."],
  ["Media", "prezzo medio pesato: ogni pezzo venduto conta una volta."],
  ["Commissioni nei guadagni", `quella del mercato più quella del mercante, presa per il più vicino (${percent(MERCHANT_RATE / 100)}): da chi sta in centro è più alta, fino al 2%.`],
];

export function Glossary() {
  return (
    <details className="more">
      <summary>Cosa vogliono dire queste parole</summary>
      <dl className="glossary">
        {WORDS.map(([word, meaning]) => (
          <div key={word}>
            <dt>{word}</dt>
            <dd>{meaning}</dd>
          </div>
        ))}
      </dl>
    </details>
  );
}
