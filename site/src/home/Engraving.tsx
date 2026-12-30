// The words that will be engraved on the weapons. Not in the game yet: the blade
// shows the word one stroke at a time, and the Circle changes with it.

import { useEffect, useRef, useState } from "react";
import { asset } from "../asset";
import { animate, calm, draw } from "./stage";

/** The strokes of each letter, in a box of six pixels by twelve. */
const LETTERS: Record<string, number[][]> = {
  A: [[1, 12, 1, 0, 6, 4], [1, 5, 6, 9]],
  C: [[5, 0, 1, 6, 5, 12]],
  E: [[0, 12, 0, 0, 3, 4, 6, 0, 6, 12]],
  F: [[1, 12, 1, 0], [1, 6, 6, 1], [1, 10, 6, 5]],
  I: [[3, 0, 3, 12]],
  L: [[1, 12, 1, 0, 5, 4]],
  O: [[0, 12, 6, 5, 3, 0, 0, 5, 6, 12]],
  P: [[1, 0, 1, 12], [1, 0, 4, 3, 6, 1], [1, 12, 4, 9, 6, 11]],
  R: [[1, 12, 1, 0, 5, 3, 1, 6, 6, 12]],
  T: [[3, 12, 3, 0], [0, 4, 3, 0, 6, 4]],
  U: [[1, 12, 1, 0, 6, 4, 6, 12]],
};

const WORDS = {
  fuoco: { name: "Fuoco", light: ["#b3342c", "#ff7926", "#ffe08a"], effect: "Il Cerchio brucia chi ci sta dentro." },
  pietra: { name: "Pietra", light: ["#8a5a28", "#ffb52d", "#fff3b8"], effect: "Il Cerchio tira tutti al centro e li rallenta." },
  luce: { name: "Luce", light: ["#3a9dc0", "#a8ecff", "#ffffff"], effect: "Il Cerchio cura chi ci sta dentro." },
};
type Word = keyof typeof WORDS;
/** `cutting` while the strokes appear. */
type Phase = "blank" | "cutting" | "lit";

interface Spark { x: number; y: number; vx: number; vy: number; t: number }
/** What the two drawings read, and change, at every frame. */
interface Model {
  phase: Phase;
  word: Word;
  cut: [number, number][];
  done: number;
  /** Seconds since the word was finished. */
  since: number;
  sparks: Spark[];
}

const LEFT = 6;
const TOP = 13;
const MIDDLE = TOP + 22;

/** Every pixel of a word, in the order of the hand that engraves it. */
function strokes(text: string): [number, number][] {
  const pixels: [number, number][] = [];
  const step = 14;
  let left = LEFT + 111 - Math.round(((text.length - 1) * step + 7) / 2);
  for (const letter of text) {
    for (const line of LETTERS[letter]!) {
      for (let i = 0; i + 3 < line.length; i += 2) {
        const [x0, y0, x1, y1] = line.slice(i, i + 4) as [number, number, number, number];
        const long = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0));
        for (let s = i ? 1 : 0; s <= long; s++) {
          pixels.push([left + Math.round(x0 + ((x1 - x0) * s) / long), MIDDLE - 6 + Math.round(y0 + ((y1 - y0) * s) / long)]);
        }
      }
    }
    left += step;
  }
  return pixels;
}

function paintBlade(ctx: CanvasRenderingContext2D, sword: HTMLImageElement, model: Model, now: number, step: number) {
  const { cut, phase } = model;
  const { light } = WORDS[model.word];
  ctx.clearRect(0, 0, 200, 70);
  ctx.drawImage(sword, LEFT, TOP);
  const shown = Math.floor(model.done);
  // The light enters from the guard and fills one letter after the other.
  const filled = phase !== "lit" ? 0 : calm.matches ? cut.length : Math.min(cut.length, model.since * 90);
  const bright = filled < cut.length || (!calm.matches && Math.sin(now * 4) > 0.6);
  ctx.fillStyle = "#e8f0f4";
  for (const [x, y] of cut.slice(0, shown)) ctx.fillRect(x + 1, y + 1, 1, 1);
  cut.slice(0, shown).forEach(([x, y], i) => {
    ctx.fillStyle = i >= filled ? "#2a2140" : light[bright ? 2 : 1]!;
    ctx.fillRect(x, y, 1, 1);
    if (i < filled) {
      ctx.fillStyle = light[0]!;
      ctx.fillRect(x + 1, y + 1, 1, 1);
    }
  });
  for (const spark of model.sparks) {
    spark.t += step;
    spark.vy += 190 * step;
    spark.x += spark.vx * step;
    spark.y += spark.vy * step;
    ctx.fillStyle = spark.t < 0.16 ? "#fff7ce" : "#ffb52d";
    ctx.fillRect(Math.round(spark.x), Math.round(spark.y), 1, 1);
  }
  model.sparks = model.sparks.filter((spark) => spark.t < 0.45);
}

// The Circle: the same spell again and again, on the same goblins.
const TURN = 3.4;
const CENTER = { x: 122, y: 62 };
const RADIUS = 56;
const FOES = [{ x: -38, y: -4 }, { x: 20, y: -15 }, { x: 28, y: 13 }];

function shadow(ctx: CanvasRenderingContext2D, x: number, y: number, r: number) {
  ctx.fillStyle = "#21193355";
  for (let dy = -r / 2; dy <= r / 2; dy++) {
    const half = Math.round(Math.sqrt(1 - ((2 * dy) / r) ** 2) * r);
    ctx.fillRect(Math.round(x) - half, Math.round(y + dy), half * 2, 1);
  }
}

function ring(ctx: CanvasRenderingContext2D, color: string) {
  for (let dy = -RADIUS / 2; dy <= RADIUS / 2; dy++) {
    const half = Math.round(Math.sqrt(1 - ((2 * dy) / RADIUS) ** 2) * RADIUS);
    ctx.fillStyle = `${color}38`;
    ctx.fillRect(CENTER.x - half, CENTER.y + dy, half * 2, 1);
    const inner = Math.abs(dy) >= RADIUS / 2 - 1 ? 0 : Math.round(Math.sqrt(1 - ((2 * (Math.abs(dy) + 1)) / RADIUS) ** 2) * RADIUS);
    const edge = Math.max(1, half - inner);
    ctx.fillStyle = color;
    ctx.fillRect(CENTER.x - half, CENTER.y + dy, edge, 1);
    ctx.fillRect(CENTER.x + half - edge, CENTER.y + dy, edge, 1);
  }
}

/** `word` is null on a smooth blade: the Circle only strikes. */
function paintCircle(ctx: CanvasRenderingContext2D, word: Word | null, clock: number, now: number) {
  const still = calm.matches;
  const on = clock > 0.45 && clock < 2.9;
  ctx.clearRect(0, 0, 200, 104);
  if (on) ring(ctx, word ? WORDS[word].light[1]! : "#cfcde0");
  const things: { y: number; draw: () => void }[] = [];
  const casting = clock > 0.1 && clock < 0.6;
  things.push({
    y: 74,
    draw: () => {
      shadow(ctx, 34, 74, 9);
      const index = casting ? 6 + Math.floor((clock - 0.1) / 0.075) % 7 : still ? 0 : Math.floor(now / 0.16) % 6;
      draw(ctx, "armBodyCast", index, 34, 74);
      draw(ctx, "armRunicCrook", index, 34, 74);
    },
  });
  if (word === "luce") {
    // Allies in place of the goblins, and the life that goes up from them.
    for (const [name, x, y] of [["bruna", 104, 58], ["tullio", 142, 70]] as const) {
      things.push({
        y,
        draw: () => {
          draw(ctx, name, still ? 0 : Math.floor(now / 0.17) % 6, x, y);
          if (!on) return;
          ctx.fillStyle = "#8ee08a";
          for (let i = 0; i < 3; i++) {
            const px = x - 9 + i * 9;
            const py = Math.round(y - 12 - ((clock * 0.9 + i / 3) % 1) * 26);
            ctx.fillRect(px, py - 1, 1, 3);
            ctx.fillRect(px - 1, py, 3, 1);
          }
        },
      });
    }
  } else {
    FOES.forEach((foe, i) => {
      const pull = word === "pietra" && on ? Math.min(1, (clock - 0.45) / 0.35) * 0.62 : 0;
      const x = CENTER.x + foe.x * (1 - pull);
      const y = CENTER.y + 8 + foe.y * (1 - pull * 0.5);
      const slow = word === "pietra" && on ? 0.45 : 0.16;
      things.push({
        y,
        draw: () => {
          shadow(ctx, x, y, 12);
          const hit = !word && clock > 0.45 && clock < 0.6;
          draw(ctx, "goblin", still ? 0 : (Math.floor(now / slow) + i * 3) % 6, x + (hit ? 2 : 0), y, foe.x > 0);
          if (word === "fuoco" && on) {
            for (let k = 0; k < 3; k++) draw(ctx, "flame", (Math.floor(now / 0.07) + k * 3 + i) % 8, x - 10 + k * 10, y - 3 - (k % 2) * 6);
          }
        },
      });
    });
  }
  things.sort((a, b) => a.y - b.y).forEach((thing) => thing.draw());
}

export function Engraving() {
  const [word, setWord] = useState<Word>("fuoco");
  const [phase, setPhase] = useState<Phase>("blank");
  const blade = useRef<HTMLCanvasElement>(null);
  const circle = useRef<HTMLCanvasElement>(null);
  const model = useRef<Model>({ phase: "blank", word: "fuoco", cut: [], done: 0, since: 0, sparks: [] });

  // Both drawings run only while they are on the screen.
  useEffect(() => {
    const element = blade.current!;
    const ctx = element.getContext("2d")!;
    const sword = new Image();
    sword.src = asset("blade.png");
    let loaded = false;
    void sword.decode().then(() => { loaded = true; });
    return animate(element, () => {}, (now, step) => {
      if (!loaded) return;
      const state = model.current;
      state.since += step;
      if (state.phase === "cutting") {
        const before = Math.floor(state.done);
        state.done = Math.min(state.cut.length, state.done + step * 48);
        const tip = state.cut[Math.min(state.cut.length - 1, Math.floor(state.done))]!;
        if (Math.floor(state.done) !== before) {
          for (let i = 0; i < 2; i++) state.sparks.push({ x: tip[0], y: tip[1], vx: (Math.random() - 0.5) * 60, vy: -20 - Math.random() * 45, t: 0 });
        }
        if (state.done >= state.cut.length) {
          state.phase = "lit";
          state.since = 0;
          setPhase("lit");
        }
      }
      paintBlade(ctx, sword, state, now, step);
    });
  }, []);

  useEffect(() => {
    const element = circle.current!;
    const ctx = element.getContext("2d")!;
    let clock = 0;
    let last: Word | null = null;
    return animate(element, () => {}, (now, step) => {
      const state = model.current;
      const engraved = state.phase === "lit" ? state.word : null;
      if (engraved !== last) clock = 0;
      last = engraved;
      clock = calm.matches ? 1.6 : (clock + step) % TURN;
      paintCircle(ctx, engraved, clock, now);
    });
  }, []);

  function press(event: React.FormEvent) {
    event.preventDefault();
    const state = model.current;
    if (state.phase === "cutting") return;
    if (state.phase === "lit") {
      Object.assign(state, { phase: "blank", cut: [], done: 0, sparks: [] });
    } else {
      const cut = strokes(word.toUpperCase());
      // Without motion the word is there at once.
      Object.assign(state, { phase: calm.matches ? "lit" : "cutting", word, cut, done: calm.matches ? cut.length : 0 });
    }
    state.since = 0;
    setPhase(state.phase);
  }

  const button = phase === "lit" ? "Falla levigare da Selce" : phase === "cutting" ? "Incisione in corso" : `Incidi ${WORDS[word].name}`;
  const told = phase === "lit" ? WORDS[word].effect : phase === "cutting" ? "Una lettera alla volta." : "La lama è liscia: il Cerchio colpisce e basta.";

  return (
    <section className="engrave" aria-labelledby="t-engrave">
      <div className="text">
        <h3 id="t-engrave">Incidi una parola sulla tua arma</h3>
        <p className="status">In arrivo</p>
        <p>Oggi nell'arma monti una runa. Poi la inciderai tu: scegli una parola e resta scritta sulla lama. L'arma decide come colpisci, la parola decide cosa succede.</p>
      </div>
      <form className="window engraving" onSubmit={press}>
        <canvas ref={blade} width={200} height={70} role="img" aria-label={phase === "lit" ? `Una spada con la parola ${WORDS[word].name} incisa sulla lama` : "Una spada, con lo spazio per la parola sulla lama"} />
        <div className="choice">
          <fieldset>
            <legend>Scegli la parola</legend>
            {(Object.keys(WORDS) as Word[]).map((key) => (
              <label key={key}>
                <input type="radio" name="word" value={key} checked={key === word} disabled={phase !== "blank"} onChange={() => setWord(key)} />
                <span>{WORDS[key].name}</span>
              </label>
            ))}
          </fieldset>
          {/* Not `disabled` while it cuts: the keyboard would lose its place. */}
          <button className="button" aria-disabled={phase === "cutting"}>{button}</button>
        </div>
        <canvas ref={circle} className="circle" width={200} height={104} role="img" aria-label="Il personaggio lancia il Cerchio: l'effetto cambia con la parola incisa" />
        <p className="told" aria-live="polite">{told}</p>
      </form>
      <dl className="engrave-facts">
        <div><dt>Con l'usura si spegne</dt><dd>Un'incisione non si toglie: si crepa insieme all'arma. Selce leviga la lama e ne incide una nuova.</dd></div>
        <div><dt>Le parole si imparano</dt><dd>Fuoco, Pietra e Luce sono le prime. Le altre arriveranno dopo.</dd></div>
      </dl>
    </section>
  );
}
