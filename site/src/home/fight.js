// The fight at the top of the page. Places are in "flat" units, as wide as a
// pixel of the art: on the screen the ground is seen from above at an angle, so
// it is half as tall. A tile of the game is 34 units.

import { asset } from "../asset";
import SPRITES from "../sprites.json";
import { calm, draw, ready, whileVisible } from "./stage";

// As in the game (crates/rules/src/items/chest.rs): the scales, two random
// pieces and, rarely, a cub of Vharok.
const PIECES = [
  "leather_helmet", "plate_helmet", "cloth_hood", "leather_jacket", "plate_armor",
  "cloth_robe", "leather_boots", "plate_boots", "cloth_sandals",
];
const CUB_CHANCE = 0.1;

function fillChest() {
  const piece = () => PIECES[Math.floor(Math.random() * PIECES.length)];
  const loot = ["dragon_scale", piece(), piece()];
  if (Math.random() < CUB_CHANCE) loot.push("vharok_cub");
  return loot;
}

/**
 * Starts the fight in the page already drawn. `tell` hears what becomes of the
 * chest: null when there is none. Returns how to end the fight, and how to open
 * and close the chest.
 */
export function startArena(tell) {
  // Ends every listener at once: the page can be left and opened again.
  const listening = new AbortController();
  const { signal } = listening;
  let observer = null;
  let lower = null;
  let stopFrames = null;

  const root = document.getElementById("arena");
  const canvas = document.getElementById("field");
  const ctx = canvas.getContext("2d");
  const actions = root.querySelector(".actions");
  const hint = document.getElementById("hint");
  const again = document.getElementById("again");
  const foe = document.getElementById("foe");
  const life = document.getElementById("foe-life");

  // Less than in the game, where one does not fight him alone.
  const DRAGON_LIFE = 900;
  const HERO_LIFE = 1000;
  const RANGE = 230;
  const SPEED = 150;
  const DODGE = 68;
  const RESPAWN = 60;
  // The view of a body for every eighth of a turn, from down and right.
  const VIEWS = [[1, false], [0, false], [1, true], [2, true], [3, true], [4, false], [3, false], [2, false]];
  const SPELLS = {
    q: { wait: 4, left: 0 },
    w: { wait: 12, left: 0 },
    e: { wait: 35, left: 0 },
  };

  let px = 3;
  let width = 0;
  let height = 0;
  let ground = null;
  let props = [];
  let started = false;
  let shake = 0;
  let zones = [];
  let shots = [];
  let falling = [];
  let sparks = [];
  let numbers = [];
  let timers = [];
  let clock = 0;
  // What he leaves, where he fell. "closed", then "seek" while the hero walks to
  // it, "opening" and "open".
  let chest = null;

  const hero = { x: 0, y: 0, life: HERO_LIFE, face: -Math.PI / 4, goal: null, attack: false, state: "idle", t: 0, rest: 0, queued: null, hurt: 0, dodge: null };
  const dragon = { x: 0, y: 0, life: DRAGON_LIFE, face: Math.PI * 0.75, state: "idle", t: 0, next: 1.4, kind: "", back: 0 };

  const distance = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);
  const angle = (a, b) => Math.atan2(b.y - a.y, b.x - a.x);
  const view = (face) => VIEWS[((Math.round((face - Math.PI / 4) / (Math.PI / 4)) % 8) + 8) % 8];
  const later = (wait, run) => timers.push({ at: clock + wait, run });
  const say = (text) => { if (hint.textContent !== text) hint.textContent = text; };

  /** A danger on the ground, drawn once pixel by pixel: a circle or a cone. */
  function area(radius, color, face = 0, half = Math.PI) {
    const picture = document.createElement("canvas");
    picture.width = radius * 2 + 1;
    picture.height = radius + 1;
    const c = picture.getContext("2d");
    const image = c.createImageData(picture.width, picture.height);
    const inside = (x, y) => {
      const u = x - radius;
      const v = (y - radius / 2) * 2;
      if (u * u + v * v > radius * radius) return false;
      const turn = Math.atan2(v, u) - face;
      return Math.abs(Math.atan2(Math.sin(turn), Math.cos(turn))) <= half;
    };
    for (let y = 0; y < picture.height; y++) {
      for (let x = 0; x < picture.width; x++) {
        if (!inside(x, y)) continue;
        const edge = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
        image.data.set([...color, edge ? 255 : 90], (y * picture.width + x) * 4);
      }
    }
    c.putImageData(image, 0, 0);
    return {
      picture, radius,
      holds: (from, p) => {
        const turn = angle(from, p) - face;
        return distance(from, p) <= radius && Math.abs(Math.atan2(Math.sin(turn), Math.cos(turn))) <= half;
      },
    };
  }
  const DANGER = [237, 66, 39];
  const OURS = [255, 181, 45];
  const rainArea = area(102, OURS);
  const stoneArea = area(44, DANGER);

  function measure() {
    const old = { width, height };
    px = Number(getComputedStyle(document.documentElement).getPropertyValue("--px"));
    width = Math.ceil(root.clientWidth / px);
    height = Math.ceil(root.clientHeight / px);
    if (old.width === width && old.height === height) return;
    canvas.width = width;
    canvas.height = height;
    const narrow = root.clientWidth < 900;
    const moved = { x: dragon.x, y: dragon.y };
    dragon.x = Math.round(width * (narrow ? 0.5 : 0.68));
    // On a phone he stands under the title, whatever its height.
    const free = root.querySelector(".arena-title").offsetTop + root.querySelector(".arena-title").offsetHeight + 60;
    dragon.y = (narrow ? Math.round(Math.max(height * 0.66, free / px + 80)) : Math.round(height * 0.6)) * 2;
    if (old.width) {
      hero.x += dragon.x - moved.x;
      hero.y += dragon.y - moved.y;
      keepInside(hero);
      hero.goal = null;
    } else {
      hero.x = Math.round(width * (narrow ? 0.3 : 0.46));
      hero.y = narrow ? dragon.y + 76 : Math.round(height * 0.79) * 2;
      keepInside(hero);
      hero.face = angle(hero, dragon);
      dragon.face = angle(dragon, hero);
    }
    foe.style.left = `${dragon.x * px}px`;
    foe.style.top = `${(dragon.y / 2 - 80) * px - (narrow ? 44 : 34)}px`;
    // For the window of what is inside the chest, which stands over it.
    root.style.setProperty("--chest-x", `${dragon.x * px}px`);
    root.style.setProperty("--chest-top", `${(dragon.y / 2 - 30) * px}px`);
    props = [
      ["dead", 0, 0.95, 0.34], ["boulder", 1, 0.9, 0.86], ["bones", 1, 0.8, 0.8], ["bones", 2, 0.56, 0.42],
      ["pebbles", 0, 0.52, 0.66], ["pebbles", 2, 0.74, 0.9], ["boulder", 2, 0.03, 0.72], ["pebbles", 1, 0.2, 0.74],
    ].filter((p) => !narrow || p[3] > 0.6).map(([name, index, x, y]) => ({ name, index, x: x * width, y: y * height * 2 }));
  }

  function keepInside(p) {
    // On a phone the hint lies across the screen: nobody walks under it.
    const below = root.clientWidth < 900 ? root.clientHeight - actions.offsetTop : 100;
    p.x = Math.max(12, Math.min(width - 12, p.x));
    p.y = Math.max(height * 0.6, Math.min((height - below / px) * 2, p.y));
  }

  // The hero -----------------------------------------------------------------

  function start() {
    if (started) return;
    started = true;
    say("Quando il terreno diventa rosso, spostati.");
  }

  function walkTo(x, y, mark) {
    start();
    if (hero.state === "down") return;
    const p = { x, y };
    keepInside(p);
    hero.goal = p;
    hero.attack = false;
    hero.queued = null;
    // Walking elsewhere leaves the chest as it is.
    if (chest && chest.state !== "open") chest.state = "closed";
    if (mark) sparks.push({ name: "click", x: p.x, y: p.y, z: 0, t: 0, life: 0.3 });
  }

  function cast(key) {
    start();
    if (hero.state === "down" || dragon.state === "dead" || SPELLS[key].left > 0) return;
    hero.queued = key;
    hero.attack = true;
  }

  // The chest ----------------------------------------------------------------

  /** `keyboard` says whether the focus must follow into the window. */
  function openChest(keyboard) {
    if (!chest || chest.state === "open") return;
    start();
    chest.keyboard = keyboard;
    if (chest.state !== "closed") return;
    chest.state = "seek";
    hero.attack = false;
    hero.queued = null;
  }

  function closeChest() {
    if (chest?.state !== "open") return;
    chest.state = "closed";
    hero.goal = null;
    tell({ state: "closed" });
  }

  function moveChest(step) {
    if (chest?.state !== "opening") return;
    chest.t += step;
    if (!calm.matches && chest.t < 0.48) return;
    chest.state = "open";
    say("Hai trovato le Scaglie di drago. Vharok torna tra un minuto.");
    tell({ state: "open", loot: chest.loot, keyboard: chest.keyboard });
  }

  /** Arrows of the same `volley` strike once between them. */
  function shoot(spread, damage, volley = { struck: false }) {
    const face = angle(hero, dragon) + spread;
    shots.push({ x: hero.x, y: hero.y, vx: Math.cos(face) * 420, vy: Math.sin(face) * 420, damage, volley, left: RANGE + 60 });
  }

  function drop(x, y, wait, land) {
    falling.push({ x, y, t: -wait, land });
  }

  // Damage, waits and reach are those of the game, with no rune.
  const RELEASE = {
    hit: () => shoot(0, 34),
    // Tiro in corsa: the shot, then two tiles back, or aside where back is too far.
    q: () => {
      shoot(0, 45);
      const away = angle(dragon, hero);
      const turn = [0, Math.PI / 2, -Math.PI / 2].find((side) => {
        const p = { x: hero.x + Math.cos(away + side) * DODGE, y: hero.y + Math.sin(away + side) * DODGE };
        const before = { ...p };
        keepInside(p);
        return distance(p, before) < 1 && distance(p, dragon) <= RANGE;
      }) ?? 0;
      hero.dodge = { way: away + turn, left: DODGE };
    },
    // Ventaglio: five arrows that open out. Who more than one reaches is struck once.
    w: () => {
      const fan = { struck: false };
      [-2, -1, 0, 1, 2].forEach((i) => shoot((i * Math.PI) / 12, 48, fan));
    },
    // Frecce dal cielo: eight volleys, half a second apart.
    e: () => {
      const center = { x: dragon.x, y: dragon.y };
      zones.push({ ...rainArea, ...center, until: clock + 3.8 });
      for (let wave = 0; wave < 8; wave++) {
        for (let i = 0; i < 5; i++) {
          const turn = Math.random() * 7;
          const far = Math.sqrt(Math.random()) * (rainArea.radius - 8);
          drop(center.x + Math.cos(turn) * far, center.y + Math.sin(turn) * far, wave * 0.5 + Math.random() * 0.12, i ? null : () => strike(18));
        }
      }
    },
  };

  function moveHero(step) {
    hero.t += step;
    hero.rest -= step;
    hero.hurt -= step;
    if (hero.state === "down") {
      if (hero.t < 3) return;
      hero.state = "idle";
      hero.life = HERO_LIFE;
      hero.dodge = null;
      dragon.next = 1.5;
      say("Di nuovo in piedi. Quando il terreno diventa rosso, spostati.");
    }
    if (hero.dodge) {
      const stride = Math.min(hero.dodge.left, 460 * step);
      hero.x += Math.cos(hero.dodge.way) * stride;
      hero.y += Math.sin(hero.dodge.way) * stride;
      keepInside(hero);
      hero.dodge.left -= stride;
      if (hero.dodge.left <= 0) hero.dodge = null;
    }
    if (hero.state === "shoot") {
      if (hero.t >= 0.24 && hero.release) {
        RELEASE[hero.release]();
        hero.release = null;
      }
      if (hero.t < 0.36) return;
      hero.state = "idle";
    }
    const alive = dragon.state !== "dead";
    if (chest?.state === "seek") {
      // `dragon` is also where the chest is.
      if (distance(hero, dragon) <= 41) {
        hero.goal = null;
        hero.face = angle(hero, dragon);
        chest.state = "opening";
        chest.t = 0;
      } else {
        hero.goal = { x: dragon.x, y: dragon.y };
      }
    }
    if (alive && hero.attack && distance(hero, dragon) <= RANGE) {
      const key = hero.queued;
      hero.goal = null;
      if (key || hero.rest <= 0) {
        if (key) SPELLS[key].left = SPELLS[key].wait;
        hero.queued = null;
        hero.rest = 1;
        hero.release = key || "hit";
        hero.face = angle(hero, dragon);
        hero.state = "shoot";
        hero.t = 0;
        return;
      }
    } else if (alive && hero.attack) {
      hero.goal = { x: dragon.x, y: dragon.y };
    }
    if (!hero.goal) {
      hero.state = "idle";
      return;
    }
    const left = distance(hero, hero.goal);
    const stride = SPEED * step;
    hero.face = left > 1 ? angle(hero, hero.goal) : hero.face;
    if (left <= stride) {
      Object.assign(hero, { x: hero.goal.x, y: hero.goal.y, goal: null });
    } else {
      hero.x += Math.cos(hero.face) * stride;
      hero.y += Math.sin(hero.face) * stride;
    }
    // Nobody walks through a dragon, or through his chest.
    const room = alive ? 52 : chest ? 40 : 0;
    if (distance(hero, dragon) < room) {
      const out = angle(dragon, hero);
      hero.x = dragon.x + Math.cos(out) * room;
      hero.y = dragon.y + Math.sin(out) * room;
      if (hero.goal && distance(hero.goal, dragon) < room) hero.goal = null;
    }
    hero.state = "walk";
  }

  function wound(damage) {
    if (hero.state === "down") return;
    hero.life -= damage;
    hero.hurt = 0.16;
    numbers.push({ x: hero.x, y: hero.y / 2 - 38, text: damage, color: "#ff8a6b", t: 0 });
    if (hero.life > 0) return;
    Object.assign(hero, { life: 0, state: "down", t: 0, goal: null, attack: false, queued: null, release: null });
    say("Sei a terra. Un mostro ti stende soltanto: tra poco ti rialzi.");
  }

  // The dragon ---------------------------------------------------------------

  function strike(damage) {
    if (dragon.state === "dead") return;
    dragon.life = Math.max(0, dragon.life - damage);
    numbers.push({ x: dragon.x + (Math.random() - 0.5) * 50, y: dragon.y / 2 - 62, text: damage, color: "#fff7ce", t: 0 });
    showLife();
    if (dragon.life > 0) return;
    Object.assign(dragon, { state: "dead", t: 0, back: performance.now() + RESPAWN * 1000 });
    say("Vharok è caduto.");
    zones = [];
    timers = [];
    hero.attack = false;
    hero.goal = null;
    again.hidden = false;
  }

  function showLife() {
    const part = dragon.life / DRAGON_LIFE;
    life.firstElementChild.style.transform = `scaleX(${part})`;
    life.setAttribute("aria-valuenow", Math.ceil(part * 100));
  }

  function comeBack() {
    Object.assign(dragon, { life: DRAGON_LIFE, state: "idle", t: 0, next: 1.5 });
    if (chest?.state === "seek") hero.goal = null;
    chest = null;
    tell(null);
    showLife();
    foe.style.visibility = "";
    again.hidden = true;
    say("Vharok è tornato.");
  }

  /** The seconds he warns, the seconds he strikes, and his frames for each. */
  const ATTACKS = {
    claw: { warn: 0.8, act: 0.24, windup: [6, 7, 8, 9], blow: [10, 11, 12] },
    breath: { warn: 1.05, act: 0.9, windup: [13, 14, 15, 16, 17, 18], blow: [19, 20, 21] },
    roar: { warn: 0.35, act: 0.6, windup: [22, 23, 24], blow: [25, 26, 27, 28] },
  };

  function attack() {
    const far = distance(hero, dragon);
    dragon.kind = far < 100 ? "claw" : Math.random() < 0.62 ? "breath" : "roar";
    dragon.state = "warn";
    dragon.t = 0;
    dragon.face = angle(dragon, hero);
    const { warn, act } = ATTACKS[dragon.kind];
    if (dragon.kind === "claw") dragon.area = area(112, DANGER, dragon.face, 0.9);
    if (dragon.kind === "breath") dragon.area = area(270, DANGER, dragon.face, 0.36);
    if (dragon.kind !== "roar") {
      zones.push({ ...dragon.area, x: dragon.x, y: dragon.y, cone: true, until: clock + warn + (dragon.kind === "breath" ? act : 0) });
      return;
    }
    for (const [dx, dy] of [[0, 0], [70, -36], [-62, 44]]) {
      const p = { x: hero.x + dx, y: hero.y + dy };
      const wait = 1.15 + (dx ? 0.25 : 0);
      zones.push({ ...stoneArea, ...p, until: clock + wait });
      later(wait, () => {
        sparks.push({ name: "boom", x: p.x, y: p.y, z: 0, t: 0, life: 0.55 });
        if (!calm.matches) shake = 0.25;
        if (distance(hero, p) <= 44) wound(260);
      });
    }
  }

  function moveDragon(step) {
    dragon.t += step;
    if (dragon.state === "dead") {
      const left = Math.ceil((dragon.back - performance.now()) / 1000);
      if (left <= 0) return comeBack();
      if (dragon.t > 1.3 && !chest) {
        chest = { state: "closed", t: 0, keyboard: false, loot: fillChest() };
        foe.style.visibility = "hidden";
        say("Clicca sul forziere per aprirlo.");
        tell({ state: "closed" });
      }
      return;
    }
    if (dragon.state === "idle") {
      dragon.face = angle(dragon, hero);
      if (started) dragon.next -= step;
      if (dragon.next > 0) return;
      if (hero.state !== "down") attack();
      return;
    }
    const { warn, act } = ATTACKS[dragon.kind];
    if (dragon.state === "warn" && dragon.t >= warn) {
      dragon.state = "act";
      dragon.t = 0;
      if (dragon.kind === "claw" && dragon.area.holds(dragon, hero)) wound(220);
      if (dragon.kind === "breath") {
        for (let i = 0; i < 4; i++) {
          later(0.08 + i * 0.2, () => { if (dragon.area.holds(dragon, hero)) wound(110); });
        }
      }
    } else if (dragon.state === "act") {
      if (dragon.kind === "breath") {
        for (let i = 0; i < 2; i++) {
          const face = dragon.face + (Math.random() - 0.5) * 0.66;
          sparks.push({ name: "flame", x: dragon.x + Math.cos(face) * 50, y: dragon.y + Math.sin(face) * 50, z: 16, vx: Math.cos(face) * 400, vy: Math.sin(face) * 400, t: 0, life: 0.5 + Math.random() * 0.05 });
        }
      }
      if (dragon.t >= act) Object.assign(dragon, { state: "idle", t: 0, next: 0.9 + Math.random() * 0.6 });
    }
  }

  // Every frame --------------------------------------------------------------

  function update(step) {
    clock += step;
    const due = timers.filter((timer) => timer.at <= clock);
    timers = timers.filter((timer) => timer.at > clock);
    due.forEach((timer) => timer.run());
    for (const [key, spell] of Object.entries(SPELLS)) {
      spell.left = Math.max(0, spell.left - step);
      const text = spell.left > 0 ? String(Math.ceil(spell.left)) : "";
      spell.button.style.setProperty("--wait", spell.left / spell.wait);
      if (spell.label.textContent !== text) spell.label.textContent = text;
    }
    moveHero(step);
    moveDragon(step);
    moveChest(step);
    zones = zones.filter((zone) => zone.until > clock);
    for (const shot of shots) {
      shot.x += shot.vx * step;
      shot.y += shot.vy * step;
      shot.left -= 420 * step;
      if (dragon.state !== "dead" && distance(shot, dragon) < 40) {
        shot.left = 0;
        if (!shot.volley.struck) strike(shot.damage);
        shot.volley.struck = true;
      }
    }
    shots = shots.filter((shot) => shot.left > 0);
    for (const arrow of falling) {
      arrow.t += step;
      if (arrow.t >= 0.3 && arrow.land) {
        arrow.land();
        arrow.land = null;
      }
    }
    falling = falling.filter((arrow) => arrow.t < 0.6);
    for (const spark of sparks) {
      spark.t += step;
      spark.x += (spark.vx || 0) * step;
      spark.y += (spark.vy || 0) * step;
    }
    sparks = sparks.filter((spark) => spark.t < spark.life);
    numbers.forEach((number) => { number.t += step; });
    numbers = numbers.filter((number) => number.t < 0.8);
    shake = Math.max(0, shake - step);
  }

  const pick = (frames, part) => frames[Math.min(frames.length - 1, Math.floor(part * frames.length))];

  function heroFrame() {
    if (hero.state === "down") {
      const up = Math.max(0, (hero.t - 2.6) / 0.4);
      return 22 + Math.min(6, Math.floor(Math.min(hero.t / 0.08, (1 - up) * 7)));
    }
    if (hero.state === "shoot") return 14 + Math.min(5, Math.floor(hero.t / 0.06));
    if (hero.hurt > 0) return 20;
    if (hero.state === "walk") return 6 + (Math.floor(hero.t / 0.08) % 8);
    return calm.matches ? 0 : Math.floor(clock / 0.16) % 6;
  }

  function dragonFrame() {
    if (dragon.state === "dead") return 29 + Math.min(9, Math.floor(dragon.t / 0.13));
    if (dragon.state === "idle") return calm.matches && !started ? 0 : Math.floor(clock / 0.16) % 6;
    const { warn, act, windup, blow } = ATTACKS[dragon.kind];
    if (dragon.state === "warn") return pick(windup, dragon.t / warn);
    if (dragon.kind === "breath") return blow[Math.floor(dragon.t / 0.09) % 3];
    return pick(blow, dragon.t / act);
  }

  function shadow(x, y, r) {
    ctx.fillStyle = "#21193355";
    for (let dy = -r / 2; dy <= r / 2; dy++) {
      const half = Math.round(Math.sqrt(1 - ((2 * dy) / r) ** 2) * r);
      ctx.fillRect(Math.round(x) - half, Math.round(y / 2 + dy), half * 2, 1);
    }
  }

  function paint() {
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    // The same place of the pattern as the border of the next section.
    const left = Math.round(width / 2 - 192);
    ground.setTransform(new DOMMatrix().translate(left, height % 192));
    ctx.fillStyle = ground;
    if (shake > 0) ctx.translate(Math.round(Math.sin(clock * 90) * 2), 0);
    ctx.fillRect(-4, 0, width + 8, height);

    for (const zone of zones) ctx.drawImage(zone.picture, Math.round(zone.x - zone.radius), Math.round(zone.y / 2 - zone.radius / 2));

    const things = props.map((p) => ({ y: p.y, draw: () => draw(ctx, p.name, p.index, p.x, p.y / 2) }));
    if (chest) {
      const lid = chest.state === "open" ? 4 : chest.state === "opening" ? Math.min(4, Math.floor(chest.t / 0.12)) : 0;
      things.push({ y: dragon.y, draw: () => draw(ctx, "chest", lid, dragon.x, dragon.y / 2) });
    } else {
      const [side, flip] = view(dragon.face);
      things.push({ y: dragon.y, draw: () => {
        shadow(dragon.x, dragon.y, 44);
        draw(ctx, `dragon${side}`, dragonFrame(), dragon.x, dragon.y / 2, flip);
      } });
    }
    {
      const [side, flip] = view(hero.face);
      things.push({ y: hero.y, draw: () => {
        shadow(hero.x, hero.y, 9);
        const index = heroFrame();
        draw(ctx, `hero${side}`, index, hero.x, hero.y / 2, flip);
        draw(ctx, `RunicLongbow${side}`, index, hero.x, hero.y / 2, flip);
      } });
    }
    for (const spark of sparks) {
      things.push({ y: spark.y, draw: () => draw(ctx, spark.name, Math.floor((spark.t / spark.life) * SPRITES[spark.name].length), spark.x, spark.y / 2 - spark.z) });
    }
    for (const shot of shots) {
      const turn = Math.atan2(shot.vy / 2, shot.vx);
      things.push({ y: shot.y, draw: () => draw(ctx, "arrow", ((Math.round(turn / (Math.PI / 8)) % 16) + 16) % 16, shot.x, shot.y / 2 - 14) });
    }
    for (const arrow of falling) {
      if (arrow.t < 0) continue;
      things.push({ y: arrow.y, draw: () => draw(ctx, "arrow", 4, arrow.x, arrow.y / 2 - 8 - Math.max(0, 0.3 - arrow.t) * 700) });
    }
    things.sort((a, b) => a.y - b.y).forEach((thing) => thing.draw());

    if (started && hero.state !== "down") {
      const x = Math.round(hero.x) - 14;
      const y = Math.round(hero.y / 2) - 46;
      ctx.fillStyle = "#211933";
      ctx.fillRect(x - 1, y - 1, 30, 5);
      ctx.fillStyle = "#6daa5c";
      ctx.fillRect(x, y, Math.ceil((28 * hero.life) / HERO_LIFE), 3);
    }
    // The font has its own pixels: at 20 they are as big as those of the art,
    // if it starts at a whole one.
    ctx.font = '20px "Jersey 10"';
    for (const number of numbers) {
      const x = Math.round(number.x - ctx.measureText(number.text).width / 2);
      const y = Math.round(number.y - number.t * 18);
      ctx.fillStyle = "#211933";
      for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1], [0, 2]]) ctx.fillText(number.text, x + dx, y + dy);
      ctx.fillStyle = number.color;
      ctx.fillText(number.text, x, y);
    }
  }

  // The controls -------------------------------------------------------------

  const place = (event) => {
    const box = canvas.getBoundingClientRect();
    return { x: (event.clientX - box.left) / px, y: ((event.clientY - box.top) / px) * 2 };
  };
  const onDragon = (p) => dragon.state !== "dead" && Math.abs(p.x - dragon.x) < 50 && p.y / 2 > dragon.y / 2 - 74 && p.y / 2 < dragon.y / 2 + 12;

  // Wider than the picture, for a finger.
  const onChest = (p) => chest !== null && Math.abs(p.x - dragon.x) < 30 && p.y / 2 > dragon.y / 2 - 40 && p.y / 2 < dragon.y / 2 + 14;

  function order(event) {
    const p = place(event);
    if (onChest(p)) {
      // Or the hand that moves while held would walk away from it.
      held = false;
      return openChest(false);
    }
    if (!onDragon(p)) return walkTo(p.x, p.y, true);
    start();
    if (hero.state !== "down") hero.attack = true;
  }

  let held = false;
  canvas.addEventListener("pointerdown", (event) => {
    if (event.pointerType !== "mouse") return;
    held = true;
    // Who uses the mouse does not need the frame that shows the focus.
    canvas.classList.add("pointed");
    order(event);
  }, { signal });
  canvas.addEventListener("pointermove", (event) => {
    if (event.pointerType !== "mouse") return;
    const p = place(event);
    canvas.style.cursor = onChest(p) ? "pointer" : onDragon(p) ? "crosshair" : "";
    if (held && !hero.attack) walkTo(p.x, p.y, false);
  }, { signal });
  addEventListener("pointerup", () => { held = false; }, { signal });
  // With a finger only a tap walks, so that the page can still be scrolled.
  canvas.addEventListener("click", (event) => { if (event.pointerType !== "mouse") order(event); }, { signal });
  // In the game one walks with the right button.
  canvas.addEventListener("contextmenu", (event) => event.preventDefault(), { signal });

  canvas.addEventListener("blur", () => canvas.classList.remove("pointed"), { signal });

  const ARROWS = { ArrowUp: [0, -60], ArrowDown: [0, 60], ArrowLeft: [-40, 0], ArrowRight: [40, 0] };
  canvas.addEventListener("keydown", (event) => {
    const way = ARROWS[event.key];
    if (!way) return;
    event.preventDefault();
    walkTo(hero.x + way[0], hero.y + way[1], false);
  }, { signal });
  let visible = true;
  const onScreen = new IntersectionObserver(([entry]) => { visible = entry.isIntersecting; }, { threshold: 0.4 });
  onScreen.observe(root);
  addEventListener("keydown", (event) => {
    if (!visible || event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
    const key = event.key.toLowerCase();
    if (key in SPELLS) cast(key);
  }, { signal });
  for (const [key, spell] of Object.entries(SPELLS)) {
    spell.button = root.querySelector(`[data-spell="${key}"]`);
    spell.label = spell.button.querySelector("b");
    spell.button.addEventListener("click", () => cast(key), { signal });
  }
  again.addEventListener("click", comeBack, { signal });

  const tiles = new Image();
  tiles.src = asset("ground-arena.png");
  Promise.all([ready, tiles.decode()]).then(() => {
    if (signal.aborted) return;
    ground = ctx.createPattern(tiles, "repeat");
    measure();
    observer = new ResizeObserver(measure);
    observer.observe(root);
    // The hint grows with its words and buttons: whoever is under it steps back.
    lower = new ResizeObserver(() => {
      keepInside(hero);
      if (hero.goal) keepInside(hero.goal);
    });
    lower.observe(actions);
    stopFrames = whileVisible(canvas, (now, step) => {
      update(step);
      paint();
    });
  });

  const stop = () => {
    listening.abort();
    onScreen.disconnect();
    observer?.disconnect();
    lower?.disconnect();
    stopFrames?.();
  };
  return { stop, openChest, closeChest };
}
