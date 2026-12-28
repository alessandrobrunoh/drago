"use strict";
// What moves outside the arena: the sprites in the sections and the armoury.

const sheet = new Image();
sheet.src = "assets/sprites.png";
const ready = sheet.decode();
const calm = matchMedia("(prefers-reduced-motion: reduce)");

/** Draws a frame with its point on the ground at x, y. */
function draw(ctx, name, index, x, y, flip = false) {
  const [sx, sy, w, h, ax, ay] = SPRITES[name][index];
  x = Math.round(x);
  y = Math.round(y) - ay;
  if (!flip) return ctx.drawImage(sheet, sx, sy, w, h, x - ax, y, w, h);
  ctx.save();
  ctx.scale(-1, 1);
  ctx.drawImage(sheet, sx, sy, w, h, -x - ax, y, w, h);
  ctx.restore();
}

/** Calls `frame(seconds, step)` only while the element is on the screen. */
function whileVisible(element, frame) {
  let request = 0;
  let last = 0;
  const tick = (now) => {
    request = requestAnimationFrame(tick);
    // The first frame can be a little older than the moment it was asked.
    const step = Math.max(0, Math.min(0.05, (now - last) / 1000));
    last = now;
    frame(now / 1000, step);
  };
  new IntersectionObserver(([entry]) => {
    cancelAnimationFrame(request);
    if (!entry.isIntersecting) return;
    last = performance.now();
    request = requestAnimationFrame(tick);
  }).observe(element);
}

for (const holder of document.querySelectorAll("[data-sprite]")) {
  const name = holder.dataset.sprite;
  const frames = SPRITES[name];
  const most = (of) => Math.max(...frames.map(of));
  const left = most((f) => f[4]);
  const top = most((f) => f[5]);
  const canvas = document.createElement("canvas");
  canvas.width = left + most((f) => f[2] - f[4]);
  canvas.height = top + most((f) => f[3] - f[5]);
  canvas.style.width = `calc(${canvas.width} * var(--one))`;
  holder.append(canvas);
  const ctx = canvas.getContext("2d");
  let shown = -1;
  const show = (index) => {
    if (index === shown) return;
    shown = index;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    draw(ctx, name, index, left, top);
  };
  ready.then(() => {
    show(0);
    whileVisible(canvas, (now) => {
      show(calm.matches ? 0 : Math.floor((now * 1000) / holder.dataset.ms) % frames.length);
    });
  });
}

const WEAPONS = [
  ["Sword", "Slash", "Spada", [
    ["Thrust", "Affondo", "95 danni e una ferita: per un po' il nemico si cura meno."],
    ["Whirlwind", "Turbine", "Tre colpi da 100 a tutti quelli che hai intorno."],
    ["FuriousBlade", "Lama furiosa", "Per 8 secondi colpisci più forte e più in fretta."],
  ]],
  ["Bow", "Shoot", "Arco", [
    ["TripleArrow", "Tripla freccia", "Tre frecce a ventaglio, 80 danni ciascuna."],
    ["SkyArrow", "Freccia del cielo", "Cade dall'alto: 200 danni, e il nemico resta stordito."],
    ["ArrowRain", "Pioggia di frecce", "Sei ondate da 125 danni sull'area che scegli."],
  ]],
  ["HolyStaff", "Cast", "Bastone sacro", [
    ["HolyTouch", "Tocco di luce", "Cura un alleato."],
    ["HolyCircle", "Cerchio sacro", "Per 6 secondi benedice e cura chi resta nel cerchio."],
    ["Miracle", "Miracolo", "Toglie gli effetti negativi e cura tutti gli alleati vicini."],
  ]],
  ["FireStaff", "Cast", "Bastone di fuoco", [
    ["Fireball", "Palla di fuoco", "60 danni, poi il nemico continua a bruciare."],
    ["FireWall", "Muro di fuoco", "Respinge e brucia chi prova ad attraversarlo."],
    ["Meteor", "Meteorite", "750 danni su un'area. Ci mette un po' a cadere."],
  ]],
  ["Mace", "Slash", "Mazza", [
    ["HeavyBlow", "Colpo pesante", "60 danni, e il nemico diventa più debole e più lento."],
    ["Chain", "Catena", "120 danni, e tiri il nemico verso di te."],
    ["Earthquake", "Terremoto", "320 danni a tutti intorno, che restano storditi."],
  ]],
  ["DragonSpear", "Point", "Lancia del drago", [
    ["Claw", "Artiglio", "75 danni a tutti quelli che hai davanti."],
    ["Scales", "Scaglie", "Per 5 secondi subisci meno danni."],
    ["FireBreath", "Soffio di fuoco", "Quattro fiammate da 110 danni, e chi le prende brucia."],
  ]],
];

{
  const form = document.getElementById("armoury");
  const stage = document.getElementById("stage");
  const ctx = stage.getContext("2d");
  stage.width = 96;
  stage.height = 72;
  let chosen = WEAPONS[0];
  let since = 0;

  const fill = () => {
    document.getElementById("weapon-name").textContent = chosen[2];
    document.getElementById("weapon-spells").innerHTML = chosen[3]
      .map(([icon, name, text]) => `<li><span class="slot"><img src="assets/spell-${icon}.png" alt=""></span><p><strong>${name}</strong><br>${text}</p></li>`)
      .join("");
  };
  form.querySelector("fieldset").insertAdjacentHTML("beforeend", WEAPONS.map(([id, , name], i) =>
    `<label title="${name}"><input type="radio" name="weapon" value="${i}" aria-label="${name}"${i ? "" : " checked"}><span class="slot"><img src="assets/item-${id}.png" alt=""></span></label>`).join(""));
  form.addEventListener("change", (event) => {
    chosen = WEAPONS[event.target.value];
    since = 0;
    fill();
  });
  form.addEventListener("submit", (event) => event.preventDefault());
  fill();

  // Strikes as soon as it is chosen, then every three seconds.
  ready.then(() => whileVisible(stage, (now, step) => {
    since = (since + step) % 3;
    const blow = Math.floor(since / 0.08);
    const count = SPRITES[`arm${chosen[0]}`].length;
    let index = 6 + blow < count ? 6 + blow : Math.floor(now / 0.16) % 6;
    if (calm.matches) index = 0;
    ctx.clearRect(0, 0, 96, 72);
    draw(ctx, `armBody${chosen[1]}`, index, 46, 58);
    draw(ctx, `arm${chosen[0]}`, index, 46, 58);
  }));
}
