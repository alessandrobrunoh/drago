/** The icons of the spells: each tells what the spell does. */
import { M, RAD, ball, dice, gem, group, hoop, lerp, matter, model, put, relief, rock, slab, soft, taper, tube } from './kit.js'
import * as t from './things.js'

const lit = (color, glow) => () => M.light(color, glow)
/** A steel sword from a corner to the other, its point up on the right. */
const crossing = (p, options = {}, where = {}) => p.add(t.sword({ metal: M.bright, long: 1.7, wide: 0.21, ...options }), { turn: [0, 24, -45], at: [-0.3, -0.3, 0.1], ...where })
/** The sabre of the heroes, with the light of the spell in it. */
const sabre = async (p, spark, where = {}, size = 2.6) => p.add(await model('sabre', { size, plate: 0xc8d4ea, spark }), { turn: [0, -14, -45], ...where })
/** An arrow that flies up to the right, or where `turn` says. */
const flying = (p, options = {}, where = {}) => p.add(t.arrow({ wide: 0.27, ...options }), { turn: [0, 24, -45], size: 1.1, ...where })
/** Stones thrown up around a point. */
function rubble(p, [x, y, z], r, n = 9, paint = M.stone, seed = 1) {
  const roll = dice(seed * 91)
  p.add(group(Array.from({ length: n }, (_, i) => {
    const a = lerp(12, 168, (i + roll(0, 1)) / n) * RAD
    const far = r * roll(0.6, 1.1)
    const s = roll(0.05, 0.15)
    return put(rock(seed + i, paint, { size: [s, s * 0.8, s], points: 12 }), { at: [x + Math.cos(a) * far, y + Math.sin(a) * far * 0.8, z + roll(-0.2, 0.3)], turn: [roll(0, 360), roll(0, 360), 0] })
  })))
}
const teeth = (n, r, long, paint = M.bone, wide = 0.08) => group(Array.from({ length: n }, (_, i) => {
  const a = (i / n) * Math.PI * 2
  const [c, s] = [Math.cos(a), Math.sin(a)]
  return tube([[c * r, s * r, 0], [c * (r - long * 0.5), s * (r - long * 0.5), 0.1], [c * (r - long), s * (r - long), 0.04]], taper(wide, 0.005), paint, { rings: 10, sides: 8 })
}))
/** A round mouth full of teeth. */
const maw = (skin, rim) => group(ball(0.7, M.ink, [0, 0, -0.35], [1, 1, 0.4]), hoop(0.74, 0.17, skin), hoop(0.62, 0.09, rim), teeth(14, 0.66, 0.34), put(teeth(11, 0.5, 0.26), { at: [0, 0, -0.16], turn: [0, 0, 12] }))
const claws = (paint, n = 3) => group(Array.from({ length: n }, (_, i) => put(t.claw(paint, 0.17), { at: [(i - (n - 1) / 2) * 0.42, -Math.abs(i - (n - 1) / 2) * 0.16, 0], turn: [-20, 0, ((n - 1) / 2 - i) * 7] })))
/** Three cuts that go down to the left. */
function scratches(p, hue, size = 1) {
  for (const [x, y, k] of [[-0.42, 0.24, 0.85], [0, 0, 1], [0.42, -0.24, 0.85]]) {
    const at = (u, bow) => [x + (0.72 - u * 1.44) * k * size + bow, y + (0.72 - u * 1.44) * k * size - bow, 0.5]
    p.ray(hue, [at(0, 0), at(0.5, 0.07), at(1, 0)], (u) => 0.125 * size * Math.sin(Math.PI * Math.min(1, 0.06 + u * 0.92)) ** 0.8, { ends: [0.02, 0.02], power: 1.7, cover: 0.6 })
  }
}

export const SPELLS = {
  // ------------------------------------------------------------ enemies and old weapons
  Slash(p) {
    p.on('fire', { at: [0.1, 0.1], slant: 45, rays: 0.2 })
    p.slash('fire', [-0.45, -0.45, -0.35], 1.42, 1.1, -14, 104)
    p.slash('gold', [-0.3, -0.3, 0.4], 1.36, 0.3, 2, 52, { power: 1 })
    crossing(p)
    p.sparks('fire', [0.2, 0.2, 0.3], 1.1, 34, { way: 45, spread: 160 })
  },
  StunningBlow(p) {
    p.on('gold', { at: [0.3, 0.25], rays: 0.5 })
    p.burst('gold', [0.36, 0.34, -0.4], 1.25, { rays: 18, thin: 0.9 })
    p.add(t.mace({ metal: M.steel, trim: M.bronze }), { turn: [0, 20, -46], at: [-0.2, -0.2, 0.1], size: 1.02 })
    p.star('holy', [0.62, 0.62, 0.7], 0.42)
    for (const [x, y, s, turn] of [[-0.5, 0.66, 0.2, 10], [0.05, 0.84, 0.13, -14], [0.78, -0.24, 0.17, 24]]) p.add(t.horseshoeStar(lit(0xffd048, 1.1)), { at: [x, y, 0.3], size: s, turn: [0, 20, turn] })
  },
  Arrow(p) {
    p.on('teal', { slant: 45 })
    p.wind('teal', [[-1.1, -0.75, -0.3], [-0.2, -0.1, -0.3], [0.7, 0.75, -0.3]], 0.2)
    p.wind('teal', [[-0.75, -1.1, -0.3], [-0.1, -0.2, -0.3], [0.75, 0.7, -0.3]], 0.16)
    flying(p)
    p.sparks('teal', [0, 0, 0.4], 1, 14, { way: 45, drift: true })
  },
  PiercingArrow(p) {
    p.on('green', { at: [0.2, 0.2], rays: 0.4 })
    p.add(t.shield({ shape: 'round', face: M.wood, rim: M.iron, signPaint: M.iron }), { at: [0.2, 0.16, -0.32], turn: [0, -34, 0], size: 0.86 })
    p.burst('green', [0.24, 0.24, 0.1], 0.95, { rays: 20 })
    flying(p, { head: M.bright, vane: M.green }, { at: [0.12, 0.12, 0.42], size: 1.16 })
    p.add(group([[0.72, -0.1, 30], [0.0, 0.75, 80], [0.62, 0.78, 10], [-0.3, 0.42, 60]].map(([x, y, turn], i) => put(rock(i + 3, M.wood, { size: [0.13, 0.05, 0.06], points: 10 }), { at: [x, y, 0.4], turn: [0, 30, turn] }))))
  },
  Light(p) {
    p.on('holy', { rays: 0.8, wide: 1.1 })
    p.burst('holy', [0, 0, -0.3], 1.35, { rays: 24 })
    p.burst('gold', [0, 0, 0.1], 0.98, { rays: 9, thin: 0.8 })
    p.add(gem(0.42, lit(0xffe27a, 1.7), { sides: 8, high: 0.8 }), { turn: [10, -14, 0] })
    p.star('holy', [0, 0, 0.7], 0.95, { thin: 9 })
    p.sparks('holy', [0, 0, 0.5], 1.1, 22, { drift: true })
  },
  Heal(p) {
    p.on('green', { rays: 0.6 })
    p.burst('green', [0, 0, -0.5], 1.3, { rays: 20 })
    p.add(t.heart(() => matter(0xe03048, { gloss: 1, grain: 3, dark: 0x7a0c28, light: 0xff9a8a })), { size: 0.9, turn: [0, 14, -4] })
    p.add(t.sign(t.CROSS, lit(0xfff4c0, 1.35)), { size: 0.4, at: [0.05, 0.03, 0.44], turn: [0, 14, -4] })
    p.wind('green', [[-1, -0.5, 0.5], [-0.2, -0.86, 0.6], [0.7, -0.6, 0.6], [0.98, 0.1, 0.4]], 0.12)
    p.star('holy', [0.62, 0.62, 0.6], 0.3)
    p.star('holy', [-0.72, 0.3, 0.6], 0.2)
  },
  HolyCircle(p) {
    p.on('holy', { at: [0, -0.35], wide: 1.1 })
    p.pillar('gold', [0, -0.55, -0.6], 0.85, 1.7, { power: 0.8 })
    p.circle('gold', [0, -0.46, 0], 1.02, { points: 6, tilt: -60, power: 1.6 })
    p.add(t.sign(t.CROSS, M.gold), { size: 0.56, at: [0, 0.2, 0.3], turn: [0, 20, 0] })
    p.star('holy', [0.2, 0.44, 0.8], 0.36)
    p.sparks('holy', [0, 0.1, 0.5], 1, 26, { drift: true })
  },
  Claw(p) {
    p.on('red', { slant: 45 })
    p.add(claws(() => matter(0xe8d2b0, { dark: 0x7a3020, light: 0xfff4da, gloss: 0.7 })), { at: [0.34, 0.34, -0.1], turn: [0, 0, 140], size: 0.82 })
    scratches(p, 'red', 1.16)
    p.sparks('red', [0, 0, 0.6], 1.1, 26, { way: -135, spread: 90 })
  },
  async FireBreath(p) {
    p.on('fire', { at: [0.3, -0.3], wide: 1.1 })
    p.add(await model('dragon', { clip: 'breath', at: 0.9, bone: 'head', size: 0.6, turn: [10, 62, 0] }), { at: [-0.42, 0.4, 0] })
    p.flame('fire', [-0.16, 0.16, 0.5], 1.5, 1.9, { turn: -132, torn: 0.6, tip: 0.72, root: 0.85 })
    p.sparks('fire', [0.2, -0.2, 0.6], 1.1, 30, { way: -40, spread: 100 })
  },
  StoneSkin(p) {
    p.on('stone', { rays: 0.4 })
    p.burst('dust', [0, 0.1, -0.5], 1.2, { rays: 16 })
    p.add(t.fist({ skin: M.stone, chips: 0.07 }), { at: [0.05, 0.1, 0], turn: [4, -24, -10], size: 1.08 })
    p.cracks('gold', [0.02, 0.08, 0.62], 0.4, { tilt: 0, many: 1.8, wide: 0.07, power: 1.3 })
    rubble(p, [0, -0.2, 0.3], 1.0, 9)
  },
  Curse(p) {
    p.on('void', { rays: 0.4 })
    p.flame('void', [0, -0.95, -0.4], 1.5, 2.1, { torn: 0.75 })
    p.add(t.skull({ paint: () => matter(0xc8aee0, { dark: 0x55307c, light: 0xf6e8ff, gloss: 0.4 }), eyes: lit(0xff50e0, 2.2), jaw: 0.12 }), { size: 0.94, at: [0, 0.02, 0], turn: [6, 20, -4] })
    p.flame('void', [-0.62, -0.95, 0.6], 0.5, 1.0, { turn: 8 })
    p.flame('void', [0.66, -0.95, 0.6], 0.5, 0.9, { turn: -8 })
  },
  TailSweep(p) {
    p.on('fire', { at: [0, -0.1] })
    p.slash('gold', [0, 0.05, -0.2], 1.12, 0.7, 150, 400, { squash: 0.72 })
    const way = [[-1.3, 1.0, -0.6], [-0.92, 0.3, -0.2], [-0.5, -0.36, 0.1], [0.2, -0.5, 0.3], [0.7, -0.1, 0.25], [0.72, 0.62, 0.2]]
    p.add(tube(way, (u) => lerp(0.44, 0.07, u ** 0.8), () => matter(0xb8482c, { dark: 0x5a1420, light: 0xff9a58, grain: 5, long: 0.5, gloss: 0.6 }), { rings: 60, ridge: 0.05 }))
    // The spikes stand on the outside of the bend, and the last three are the club of the tail.
    p.add(group([[-0.98, -0.12, 128, 0.42], [-0.62, -0.62, 145, 0.42], [-0.06, -0.8, 176, 0.38], [0.52, -0.6, 222, 0.34], [0.86, -0.14, 262, 0.3]].map(([x, y, turn, long]) => put(relief([[-0.14, 0], [0.02, long], [0.14, 0]], slab(0.1, 0.08), M.bone, { cells: 40 }), { at: [x, y, 0.2], turn: [0, 0, turn] }))))
    p.add(group([[0, 0.5], [58, 0.36], [-58, 0.36]].map(([turn, long]) => put(relief([[-0.12, -0.06], [0, long], [0.12, -0.06]], slab(0.1, 0.08), M.bone, { cells: 40 }), { at: [0.72, 0.52, 0.25], turn: [0, 0, turn] }))))
    p.smoke('dust', [0.66, -0.8, 0.5], 0.4)
    p.smoke('dust', [-0.5, -0.92, 0.5], 0.36)
  },
  MeteorRain(p) {
    p.on('fire', { at: [-0.1, -0.7], wide: 1.1, slant: 55 })
    for (const [x, y, z, r, seed] of [[0.45, 0.28, -0.5, 0.2, 3], [-0.52, 0.42, -0.4, 0.17, 9], [-0.12, -0.3, 0.2, 0.36, 5]]) {
      p.comet('fire', [x, y, z - 0.1], r * 1.55, r * 6.4, { turn: -34 })
      p.add(t.meteorite({ r, seed }), { at: [x, y, z] })
    }
    p.flame('fire', [-0.6, -1.02, 0.4], 0.9, 0.6)
    p.flame('fire', [0.5, -1.02, 0.4], 0.9, 0.5)
    p.sparks('fire', [0, -0.3, 0.5], 1.2, 26, { way: 56, drift: true })
  },
  async Roar(p) {
    p.on('red', { rays: 0.7, at: [0, -0.1] })
    for (const r of [0.75, 1.0, 1.28]) p.ring('red', [0.12, -0.12, -0.2], r, { wide: 0.1, power: 0.9 })
    p.add(await model('dragon', { clip: 'breath', at: 0.9, bone: 'head', size: 0.56, turn: [-4, 24, 0] }), { at: [-0.04, 0.22, 0] })
    p.burst('red', [0.12, -0.24, 0.5], 1.1, { rays: 20, hole: 0.24, power: 0.9 })
  },
  CubClaw(p) {
    p.on('ember', { slant: 45 })
    p.add(claws(M.bone, 3), { at: [0.42, 0.42, -0.1], turn: [0, 0, 140], size: 0.62 })
    scratches(p, 'gold', 0.95)
    p.sparks('fire', [0, 0, 0.6], 1.0, 18, { way: -135, spread: 90 })
  },
  WingBeat(p) {
    p.on('dust', { at: [-0.2, -0.2], glow: 0xd08a50 })
    p.add(t.wing(), { at: [0.12, 0.12, 0], turn: [0, -16, 6], size: 0.95 })
    for (const [y, w] of [[-0.35, 0.14], [-0.68, 0.17], [-0.95, 0.1]]) p.wind('dust', [[0.95, y + 0.25, 0.5], [0.2, y - 0.08, 0.6], [-0.6, y, 0.6], [-1.1, y + 0.3, 0.5]], w, { power: 1.2 })
    p.smoke('dust', [-0.8, -0.8, 0.5], 0.36)
  },
  async Flame(p) {
    p.on('ember', { at: [0.3, -0.2], glow: 0xff7a1c })
    p.add(await model('vharok-cub', { clip: 'breath', at: 0.8, bone: 'head', size: 1.35, turn: [6, 58, 0] }), { at: [-0.46, 0.3, 0] })
    p.flame('fire', [-0.1, 0.16, 0.5], 1.15, 1.6, { turn: -122, torn: 0.6, tip: 0.7, root: 0.85 })
    p.sparks('fire', [0.3, -0.1, 0.6], 0.9, 18, { way: -30, spread: 100 })
  },
  HealingDraught(p) {
    p.on('red', { rays: 0.4 })
    p.add(t.bottle({ sign: t.HEART }), { turn: [6, 0, -16], size: 0.92, at: [-0.02, 0.02, 0] })
    p.wind('red', [[-0.95, -0.3, 0.5], [-0.3, -0.9, 0.7], [0.6, -0.7, 0.7], [0.95, 0.1, 0.5]], 0.13)
    for (const [x, y, s] of [[-0.68, 0.55, 0.13], [0.68, 0.42, 0.16], [0.8, -0.3, 0.1]]) p.add(t.sign(t.CROSS, lit(0xffb090, 1.4)), { at: [x, y, 0.5], size: s })
  },
  StoneDraught(p) {
    p.on('stone', { rays: 0.3 })
    p.add(t.bottle({ shape: 'square', liquid: 0x9a8c84, glow: 0.05, trim: M.bronze, sign: t.SHIELD, signPaint: M.bronze }), { turn: [6, 14, 10], size: 0.92, at: [0, 0.04, 0.1] })
    rubble(p, [0, -0.2, 0.1], 0.95, 12, M.stone, 4)
    p.smoke('dust', [-0.7, -0.8, 0.5], 0.4)
    p.smoke('dust', [0.7, -0.84, 0.5], 0.4)
  },
  FireFlask(p) {
    p.on('fire', { at: [0, -0.2] })
    p.burst('fire', [0, -0.2, -0.4], 1.3, { rays: 18 })
    p.flame('fire', [0, -1, -0.3], 1.8, 1.9)
    p.add(t.bottle({ shape: 'tall', liquid: 0xe83c08, glow: 0.8, trim: M.black, cork: M.red, sign: t.FLAME, signPaint: lit(0xffd060, 1.4) }), { turn: [6, 0, 32], size: 0.82, at: [0.05, 0.1, 0.1] })
    p.flame('fire', [-0.7, -1, 0.7], 0.8, 0.8)
    p.flame('fire', [0.66, -1, 0.7], 0.8, 0.9)
    p.sparks('fire', [0, 0, 0.8], 1.1, 30, { way: 90, spread: 200 })
  },
  Thrust(p) {
    p.on('red', { at: [0.5, 0.5], slant: 45 })
    p.ray('red', [[-1.1, -1.1, -0.2], [0.9, 0.9, -0.2]], (u) => 0.5 * (1 - u) + 0.05, { ends: [0.6, 0.05], power: 0.9 })
    p.burst('red', [0.66, 0.66, -0.1], 0.8, { rays: 16 })
    crossing(p, { wide: 0.15, trim: M.bronze }, { at: [-0.32, -0.32, 0.1] })
    for (const [a, b] of [[0.4, -0.2], [-0.2, 0.4]]) p.ray('steel', [[a - 0.9, b - 0.9, 0.3], [a + 0.5, b + 0.5, 0.3]], 0.035, { ends: [0.7, 0.05] })
    p.add(group([[0.86, 0.3, 0.12], [0.94, 0.02, 0.08], [0.36, 0.88, 0.09]].map(([x, y, s]) => put(t.drop(M.gem(0xd01020)), { at: [x, y, 0.4], size: s, turn: [0, 0, 130] }))))
  },
  Cleave(p) {
    p.on('blue', { at: [0, -0.4] })
    p.slash('blue', [-0.62, -0.7, -0.2], 1.62, 0.8, 0, 96, { lead: 0 })
    p.add(t.sword({ metal: M.bright, long: 1.55, wide: 0.24 }), { at: [0.1, 0.42, 0.1], turn: [0, 24, 172], size: 0.92 })
    p.ring('blue', [0.05, -0.8, 0.2], 0.85, { squash: 0.32 })
    p.burst('blue', [0.08, -0.8, 0.4], 0.8, { rays: 16, power: 1 })
    rubble(p, [0.05, -0.8, 0.4], 0.62, 9, M.dark, 6)
  },
  FuriousBlade(p) {
    p.on('red', { rays: 0.5 })
    p.flame('red', [0, -1, -0.4], 1.7, 2.1, { torn: 0.7 })
    p.add(t.sword({ metal: M.dark, trim: M.black, core: lit(0xff3a1c, 2), long: 1.3, wide: 0.24 }), { at: [0, -0.2, 0], turn: [0, 22, 0], size: 1.0 })
    p.flame('fire', [-0.32, -0.55, 0.5], 0.46, 1.15, { turn: 6 })
    p.flame('fire', [0.34, -0.55, 0.5], 0.46, 1.05, { turn: -6 })
    p.sparks('fire', [0, 0, 0.6], 1.1, 30, { way: 90, drift: true })
  },
  TripleArrow(p) {
    p.on('teal', { at: [0, 0.2], rays: 0.4 })
    for (const turn of [32, -32, 0]) {
      const [s, c] = [Math.sin(-turn * RAD), Math.cos(turn * RAD)]
      p.wind('teal', [[-s * 0.2, -1.1, -0.3], [s * 0.4, -0.3, -0.3], [s * 1.05, c * 0.8 - 0.2, -0.3]], 0.15)
      flying(p, { vane: M.green }, { at: [s * 0.55, c * 0.55 - 0.6, turn ? 0 : 0.2], turn: [0, 24, turn], size: turn ? 0.86 : 0.98 })
    }
  },
  SkyArrow(p) {
    p.on('blue', { at: [0, 0.6], slant: 90 })
    p.pillar('blue', [0, -0.95, -0.6], 0.55, 2.2, { fade: 0.2, power: 0.8 })
    for (const [x, y, s, z] of [[-0.42, 0.3, 0.66, -0.2], [0.46, 0.38, 0.66, -0.2], [0.02, 0.24, 1, 0.2]]) flying(p, { vane: M.blue, head: M.bright, wide: 0.42 }, { at: [x, y, z], turn: [0, 24, 180], size: s })
    for (const [x, y, r] of [[-0.72, 0.86, 0.46], [0.74, 0.9, 0.46], [0, 1.0, 0.42]]) p.smoke([0x4a6890, 0xa8c8ea, 0xffffff], [x, y, 0.6], r, { torn: 0.4 })
    p.ring('ice', [0, -0.86, 0], 0.8, { squash: 0.3 })
  },
  QuickHand(p) {
    p.on('gold', { at: [-0.3, 0] })
    for (const [y, w] of [[0.55, 0.12], [0.18, 0.17], [-0.22, 0.14], [-0.6, 0.17]]) p.wind('gold', [[-1.1, y - 0.1, -0.2], [-0.4, y + 0.04, -0.2], [0.35, y, -0.2]], w, { power: 1.3 })
    p.add(t.hand({ cuff: M.leather, trim: M.bronze }), { at: [0.24, -0.05, 0], turn: [0, -24, -20], size: 0.92 })
    p.ray('gold', [[-1.05, 0.4, 0.6], [0.35, 0.44, 0.6]], 0.03, { ends: [0.6, 0.05] })
    p.ray('gold', [[-1.05, -0.38, 0.6], [0.2, -0.36, 0.6]], 0.03, { ends: [0.6, 0.05] })
  },
  Fireball(p) {
    p.on('fire', { at: [0.2, -0.2], slant: -45 })
    p.comet('fire', [0.22, -0.22, 0], 0.62, 2.1, { turn: 45, tip: 0.5 })
    p.add(t.meteorite({ r: 0.36, core: lit(0xffd060, 2), stone: () => matter(0xa02c0c, { dark: 0x3c0a06, light: 0xff8a2c, gloss: 0.3 }) }), { at: [0.24, -0.24, 0.1] })
    p.glow('fire', [0.22, -0.22, 0.5], 0.85, 0.7)
    p.sparks('fire', [0.1, -0.1, 0.5], 1.2, 30, { way: 135, spread: 110 })
  },
  FirePool(p) {
    p.on('fire', { at: [0, -0.4] })
    p.cracks('fire', [0, -0.55, -0.2], 1.35, { many: 3.4, wide: 0.2, tilt: -62 })
    p.ring('fire', [0, -0.52, 0], 1.0, { squash: 0.42, power: 1.5 })
    for (const [x, y, w, h, z] of [[-0.4, -0.5, 0.75, 1.1, -0.1], [0.42, -0.5, 0.75, 1.0, -0.1], [0.02, -0.66, 1.0, 1.65, 0.1], [-0.7, -0.76, 0.55, 0.7, 0.3], [0.72, -0.76, 0.55, 0.75, 0.3], [0.1, -0.92, 0.6, 0.55, 0.4]]) p.flame('fire', [x, y, z], w, h, { power: 1 })
    p.sparks('fire', [0, 0, 0.5], 1.1, 24, { way: 90, drift: true })
  },
  FireTongue(p) {
    p.on('ember', { at: [0.3, 0.2], glow: 0xff7a1c })
    p.flame('fire', [-0.46, -0.46, 0.1], 1.5, 2.1, { turn: -45, torn: 0.62, tip: 0.72, root: 0.95 })
    p.add(t.fist({ skin: M.skin, cuff: M.bronze }), { at: [-0.52, -0.52, 0.2], turn: [0, 30, -45], size: 0.62 })
    p.glow('fire', [-0.3, -0.3, 0.7], 0.4, 0.8)
    p.sparks('fire', [0, 0, 0.8], 1.2, 26, { way: 45, spread: 80 })
  },
  Meteor(p) {
    p.on('fire', { at: [-0.1, -0.2], slant: 45, wide: 1.1 })
    p.comet('fire', [-0.14, -0.14, -0.2], 0.92, 2.6, { turn: -45, tip: 0.7 })
    p.add(t.meteorite({ r: 0.66, seed: 7 }), { at: [-0.16, -0.16, 0.05], turn: [0, 30, 0] })
    p.sparks('fire', [0, 0, 0.8], 1.3, 34, { way: 45, spread: 120 })
  },
  HolyTouch(p) {
    p.on('holy', { at: [0, 0.4], rays: 0.7 })
    p.burst('holy', [0.02, 0.28, -0.4], 1.25, { rays: 22 })
    p.add(t.hand({ cuff: M.white }), { at: [0, -0.18, 0], turn: [0, 14, 4], size: 0.92 })
    p.glow('holy', [0.02, 0.2, 0.7], 0.5, 1.2)
    p.star('holy', [0.02, 0.2, 0.8], 0.5)
    p.sparks('holy', [0, 0.2, 0.6], 1, 18, { drift: true })
  },
  HolyShield(p) {
    p.on('gold', { rays: 0.7, wide: 1 })
    p.burst('holy', [0, 0, -0.6], 1.5, { rays: 26 })
    p.add(t.shield({ face: M.gold, rim: M.bright, sign: t.CROSS.map(([x, y]) => [x * 0.5, y * 0.55 + 0.05]), signPaint: lit(0xfff0b0, 1.5) }), { size: 0.86, turn: [0, -20, 0] })
    p.sparks('holy', [0, 0, 0.5], 1.1, 20, { drift: true })
  },
  HeavyBlow(p) {
    p.on('stone', { at: [0.3, 0.3], glow: 0xff9a3c })
    p.burst('gold', [0.44, 0.34, -0.3], 1.1, { rays: 14, thin: 0.8 })
    p.slash('dust', [-0.5, -0.5, -0.4], 1.5, 0.8, 40, 120, { power: 0.8 })
    p.add(t.hammer({ metal: M.iron, trim: M.bronze }), { at: [-0.12, -0.14, 0.1], turn: [0, -24, -40], size: 1.02 })
    rubble(p, [0.4, 0.2, 0.4], 0.68, 8, M.stone, 12)
  },
  Chain(p) {
    p.on('steel', { at: [0.2, 0.2] })
    p.add(t.chain([[-1.1, 0.86, -0.3], [-0.4, 0.72, 0], [-0.62, 0.05, 0.1], [0.02, -0.05, 0.1], [0.28, 0.32, 0.1]], M.iron, { size: 0.82 }))
    p.add(group(
      tube([[0.2, 0.26, 0], [0.5, 0.42, 0], [0.86, 0.2, 0], [0.76, -0.35, 0], [0.34, -0.52, 0], [0.08, -0.22, 0]], (u) => lerp(0.13, 0.01, Math.max(0, (u - 0.55) / 0.45)), M.bright, { rings: 50 }),
      relief([[0.02, -0.3], [-0.06, 0.08], [0.32, -0.2]], slab(0.07, 0.06), M.bright, { cells: 40 }),
    ), { size: 1.12, at: [-0.08, -0.16, 0.2] })
    p.wind('steel', [[1.05, -0.9, 0.4], [0.3, -0.85, 0.4], [-0.6, -0.4, 0.2], [-1.05, 0.2, 0]], 0.13)
    p.sparks('gold', [0.2, 0, 0.5], 0.9, 16)
  },
  Stomp(p) {
    p.on('stone', { at: [0, -0.4] })
    p.cracks('gold', [0, -0.62, -0.1], 1.35)
    p.ring('gold', [0, -0.6, 0], 1.05, { squash: 0.36 })
    p.add(t.boot({ metal: M.dark, trim: M.bronze, tier: 2 }), { at: [-0.05, 0.18, 0.1], turn: [8, -28, -6], size: 0.92 })
    rubble(p, [0, -0.62, 0.3], 0.9, 8, M.stone, 22)
    p.smoke('dust', [-0.82, -0.66, 0.5], 0.36)
    p.smoke('dust', [0.86, -0.68, 0.5], 0.36)
  },
  Adrenaline(p) {
    p.on('red', { rays: 0.6 })
    p.burst('red', [0, 0, -0.5], 1.3, { rays: 22 })
    p.add(t.heart(() => matter(0xc81828, { gloss: 1, grain: 3, dark: 0x5a0818, light: 0xff7a5c })), { size: 0.96, turn: [0, 16, 6] })
    p.add(t.sign(t.BOLT, lit(0xffd23c, 1.7)), { size: 0.74, at: [0.06, -0.02, 0.5], turn: [0, 10, -10] })
    p.bolt('gold', [0.4, 0.7, 0.5], [0.95, 0.95, 0.5], 0.03, { seed: 3 })
    p.bolt('gold', [-0.4, -0.5, 0.5], [-0.95, -0.9, 0.5], 0.03, { seed: 5 })
  },
  Charge(p) {
    p.on('gold', { at: [0.4, 0], glow: 0xff9a2c })
    for (const [y, w] of [[0.7, 0.12], [0.35, 0.18], [-0.05, 0.2], [-0.45, 0.18], [-0.8, 0.12]]) p.wind('gold', [[-1.15, y, -0.4], [-0.3, y * 0.95, -0.3], [0.4, y * 0.8, -0.3]], w, { power: 1.1 })
    p.slash('gold', [-0.35, 0, 0.1], 1.24, 0.42, -62, 62, { lead: 0 })
    p.add(t.shield({ shape: 'tower', face: M.dark, rim: M.bronze, sign: t.STAR.map(([x, y]) => [x * 0.36, y * 0.36]), signPaint: M.gold }), { at: [0.2, 0, 0], turn: [0, 46, 6], size: 0.88 })
    p.sparks('fire', [0.7, 0, 0.5], 0.7, 18, { way: 0, spread: 150 })
  },
  VitalShield(p) {
    p.on('blue', { rays: 0.4 })
    p.add(t.shield({ face: () => matter(0x1d6ce0, { gloss: 0.9, grain: 3, light: 0x7cc8ff }), half: () => matter(0x1450b0, { gloss: 0.9, grain: 3 }), rim: lit(0x8ae0ff, 1.2), bosses: false }), { size: 0.88, turn: [0, -16, 0] })
    p.add(t.heart(() => matter(0xe82038, { gloss: 1, grain: 3, dark: 0x780c20, light: 0xffa090 })), { size: 0.42, at: [0, 0.1, 0.42], turn: [0, -16, 0] })
    p.glow('blue', [0, 0, -0.7], 1.2, 0.9)
    p.sparks('ice', [0, 0, 0.6], 1.1, 16, { drift: true })
  },
  Purification(p) {
    p.on('ice', { rays: 0.6 })
    p.burst('ice', [0, 0, -0.5], 1.3, { rays: 20 })
    p.add(t.drop(() => matter(0x3aa8f0, { gloss: 1, grain: 2.4, dark: 0x0c4a9c, light: 0xc8f4ff })), { size: 0.86, turn: [0, 16, 6], at: [0, 0.02, 0] })
    p.wind('ice', [[-0.98, 0.3, 0.6], [-0.5, -0.55, 0.7], [0.4, -0.66, 0.7], [0.98, 0.1, 0.5]], 0.14, { power: 1.2 })
    p.star('ice', [-0.2, 0.0, 0.8], 0.42)
    p.star('ice', [0.66, 0.6, 0.6], 0.3)
    p.star('ice', [-0.7, 0.62, 0.6], 0.2)
  },
  Concentration(p) {
    p.on('arcane', { rays: 0.4 })
    p.circle('arcane', [0, 0, -0.5], 1.05, { points: 8, tilt: 0, power: 1.1 })
    p.add(t.hourglass(), { size: 0.84, turn: [8, 20, -16] })
    p.wind('arcane', [[-0.9, 0.66, 0.4], [-1.02, -0.2, 0.5], [-0.4, -0.96, 0.5]], 0.12, { power: 1.3 })
    p.wind('arcane', [[0.9, -0.66, 0.4], [1.02, 0.2, 0.5], [0.4, 0.96, 0.5]], 0.12, { power: 1.3 })
  },
  Bubble(p) {
    p.on('teal', { rays: 0.2 })
    p.add(t.shield({ face: M.steel, rim: M.gold, signPaint: M.gold }), { size: 0.46, turn: [0, -18, 0], at: [0, -0.06, 0] })
    p.ring('teal', [0, -0.78, -0.2], 0.92, { squash: 0.28 })
    p.bubble('teal', [0, -0.02, 0.7], 0.92, { inside: 0.1, power: 1.3 })
    p.sparks('teal', [0, 0, 0.6], 1.1, 14, { drift: true })
  },
  Roll(p) {
    p.on('teal')
    p.slash('teal', [0, 0, -0.2], 1.0, 0.55, 20, 210, { lead: 0.2, power: 1.4 })
    p.slash('teal', [0, 0, -0.1], 1.0, 0.55, 200, 390, { lead: 0.2, power: 1.4 })
    p.add(t.boot({ metal: M.bronze, leather: M.leather, trim: M.bronze }), { size: 0.56, turn: [0, -20, -32], at: [0.02, 0, 0.1] })
    for (const s of [1, -1]) p.add(relief([[-0.3, -0.12], [0, -0.02], [0.3, -0.12], [0, 0.4]], slab(0.08, 0.06), lit(0x7af0e0, 1.2)), { at: [0.72 * s, 0.24 * s, 0.4], turn: [0, 0, s > 0 ? 14 : 194], size: 0.9 })
  },
  Rush(p) {
    p.on('green', { at: [-0.2, 0] })
    for (const [y, w] of [[0.5, 0.13], [0.05, 0.18], [-0.4, 0.15], [-0.76, 0.18]]) p.wind('green', [[-1.15, y - 0.06, -0.3], [-0.5, y + 0.06, -0.3], [0.35, y, -0.3]], w, { power: 1.2 })
    p.add(t.boot({ metal: M.gold, trim: M.gold, wing: M.white, tier: 1 }), { size: 0.86, at: [0.22, 0.0, 0], turn: [4, -20, -16] })
    p.sparks('green', [0, -0.3, 0.5], 1, 16, { way: 180, drift: true })
  },

  // ------------------------------------------------------------ the dead dragon
  async Heartbeat(p) {
    p.on('fire', { rays: 0.5 })
    for (const r of [0.86, 1.14]) p.ring('fire', [0, 0, -0.3], r, { wide: 0.12, torn: 0.3 })
    p.add(await model('heart', { clip: 'attack', at: 0.6, size: 1.75, turn: [8, 20, 0] }))
    p.glow('fire', [0, 0, 0.8], 0.7, 0.5)
    p.sparks('fire', [0, 0, 0.6], 1.2, 26)
  },
  Embers(p) {
    p.on('ember', { at: [0, -0.8], glow: 0xff6a1c, slant: 70 })
    for (const [x, y, z, r, seed] of [[-0.5, 0.36, -0.2, 0.2, 2], [0.52, 0.46, -0.3, 0.16, 4], [0.14, -0.28, 0.2, 0.27, 6]]) {
      p.flame('fire', [x, y - r * 0.9, z - 0.05], r * 2.5, r * 5, { turn: -8 })
      p.add(rock(seed, lit(0xff7a1c, 1.5), { size: [r, r * 1.15, r], points: 16 }), { at: [x, y, z] })
      p.add(group([0, 1, 2, 3].map((i) => put(rock(seed + i, M.black, { size: [r * 0.5, r * 0.4, 0.05], points: 10 }), { at: [x + Math.cos(i * 1.7) * r * 0.5, y + Math.sin(i * 1.7) * r * 0.6, z + r * 0.72] }))))
    }
    p.ring('fire', [0.1, -0.84, 0.1], 0.85, { squash: 0.3 })
    p.sparks('fire', [0, 0, 0.4], 1.2, 34, { way: 80, drift: true })
  },
  async Pounce(p) {
    p.on('red', { at: [0.2, 0] })
    for (const [y, w] of [[0.6, 0.12], [0.1, 0.18], [-0.5, 0.15]]) p.wind('red', [[-1.15, y + 0.1, -0.5], [-0.4, y + 0.1, -0.4], [0.3, y, -0.3]], w)
    p.add(await model('grub', { clip: 'attack', at: 0.35, bone: 'head', size: 1.9, turn: [14, 38, 0] }), { at: [0.16, -0.02, 0], turn: [0, 0, 8] })
    p.slash('red', [0.2, -0.1, 0.6], 0.92, 0.2, -70, 40, { power: 1.1 })
  },
  Grasp(p) {
    p.on('void', { at: [-0.4, 0.4], glow: 0xc02a50 })
    p.add(maw(() => matter(0x8a2a4c, { gloss: 0.6 }), M.red), { at: [-0.4, 0.4, -0.2], size: 0.72, turn: [16, 20, 0] })
    p.add(tube([[-0.4, 0.36, -0.2], [-0.3, -0.2, 0.3], [0.3, -0.12, 0.5], [0.4, -0.62, 0.5], [0.86, -0.5, 0.4], [0.74, -0.12, 0.3]], (u) => lerp(0.2, 0.09, u) + 0.07 * Math.max(0, 1 - Math.abs(u - 0.97) / 0.08), () => matter(0xe85a78, { dark: 0x8c1c40, light: 0xffb0b8, gloss: 1 }), { rings: 70, flat: 0.8 }))
    p.sparks('red', [0.4, -0.4, 0.7], 0.7, 14)
  },
  Drain(p) {
    p.on('red', { rays: 0.3 })
    p.add(maw(() => matter(0x0e6a62, { gloss: 0.8, light: 0x4cc8a8 }), () => matter(0xc84048, { gloss: 0.8 })), { size: 0.98, turn: [8, 16, 0] })
    for (let i = 0; i < 5; i++) {
      const a = (i * 72 + 20) * RAD
      p.wind('blood', [[Math.cos(a) * 1.25, Math.sin(a) * 1.25, 0.7], [Math.cos(a + 0.5) * 0.8, Math.sin(a + 0.5) * 0.8, 0.7], [Math.cos(a + 1.1) * 0.2, Math.sin(a + 1.1) * 0.2, 0.3]], 0.12, { power: 1.4, cover: 0.8 })
    }
    p.glow('red', [0, 0, 0.3], 0.5, 1)
  },
  Bile(p) {
    p.on('ember', { at: [0, -0.3], glow: 0xffa01c })
    const slime = () => matter(0xf08a10, { gloss: 1, dark: 0x8a2c08, light: 0xffe070, grain: 3 })
    p.add(relief(soft([[-0.98, -0.62], [-0.66, -0.4], [-0.3, -0.46], [0, -0.3], [0.34, -0.46], [0.7, -0.38], [0.98, -0.64], [0.6, -0.86], [0.1, -0.92], [-0.6, -0.86]], 80), (d) => 0.2 * Math.min(1, d / 0.12) ** 0.6, slime))
    p.add(group(put(t.drop(slime), { at: [0.06, 0.3, 0.1], size: 0.6, turn: [0, 0, -14] }), put(t.drop(slime), { at: [-0.6, 0.16, 0], size: 0.24, turn: [0, 0, 24] }), put(t.drop(slime), { at: [0.68, 0.1, 0.1], size: 0.2, turn: [0, 0, -30] }), ball(0.09, slime, [-0.36, -0.2, 0.3]), ball(0.07, slime, [0.42, -0.14, 0.3])))
    p.flame('fire', [-0.5, -0.66, 0.5], 0.5, 0.75)
    p.flame('fire', [0.56, -0.66, 0.5], 0.45, 0.65)
    p.glow('gold', [0.06, 0.2, 0.7], 0.5, 0.5)
  },
  async Rupture(p) {
    p.on('fire', { rays: 0.7, wide: 1.1 })
    p.burst('fire', [0, 0.1, -0.5], 1.45, { rays: 18, power: 1.4 })
    p.add(await model('bloat', { clip: 'cast', at: 0.9, size: 1.5, turn: [8, 22, 0] }), { at: [0, -0.16, 0] })
    p.flame('fire', [0, 0.2, 0.4], 0.8, 0.9)
    p.flame('fire', [-0.4, 0.06, 0.6], 0.5, 0.9, { turn: 50 })
    p.flame('fire', [0.42, 0.06, 0.6], 0.5, 0.9, { turn: -50 })
    p.sparks('fire', [0, 0.1, 0.8], 1.2, 36)
  },

  // ------------------------------------------------------------ the court of the masks
  MirrorCut(p) {
    p.on('ice', { slant: 45 })
    const roll = dice(12)
    const glass = () => matter(0x8cd0f4, { metal: 0.8, gloss: 1, grain: 1.5, dark: 0x2a5c98, light: 0xffffff })
    p.add(group(Array.from({ length: 13 }, (_, i) => {
      const a = (i / 13) * Math.PI * 2
      const far = roll(0.42, 0.72)
      const s = roll(0.2, 0.34)
      return put(relief([[0, s], [s * 0.6, -s * 0.2], [s * 0.1, -s], [-s * 0.5, -s * 0.3]], slab(0.03, 0.02), glass, { cells: 40 }), { at: [Math.cos(a) * far, Math.sin(a) * far, roll(-0.2, 0.2)], turn: [roll(-30, 30), roll(-40, 40), a / RAD - 90] })
    })))
    for (const s of [1, -1]) p.ray('ice', [[-0.98 * s, -0.95, 0.5], [0.06, 0.02, 0.5], [0.98 * s, 0.95, 0.5]], (u) => 0.13 * Math.sin(Math.PI * Math.min(1, 0.04 + u * 0.94)), { ends: [0.02, 0.02], power: 1.8 })
    p.star('ice', [0, 0, 0.7], 0.6)
  },
  async MirrorStep(p) {
    p.on('blue', { at: [0.1, 0] })
    p.add(t.mirror({ glass: 0x5ab8f0, glow: 0.8 }), { at: [0.2, -0.06, -0.3], turn: [0, -24, 0], size: 0.86 })
    p.glow('ice', [0.15, -0.1, 0.0], 0.7, 0.9)
    p.add(await model('faceless', { clip: 'run', at: 0.25, size: 1.6, turn: [6, -52, 0] }), { at: [-0.22, -0.14, 0.3] })
    p.wind('ice', [[0.95, -0.7, 0.5], [0.1, -0.92, 0.7], [-0.95, -0.6, 0.7]], 0.13)
    p.sparks('ice', [0.2, 0, 0.6], 0.9, 18)
  },
  VainCurse(p) {
    p.on('void', { at: [0, -0.4] })
    p.circle('void', [0, -0.66, -0.1], 1.05, { points: 5, tilt: -64 })
    p.pillar('void', [0, -0.7, -0.1], 0.8, 1.6, { power: 0.9 })
    p.add(t.mask({ tear: lit(0xd060ff, 1.8), eyes: lit(0x50108c, 0.7) }), { size: 0.82, at: [0, 0.14, 0.2], turn: [4, 20, -6] })
    p.flame('void', [-0.74, -0.95, 0.6], 0.5, 1.0)
    p.flame('void', [0.78, -0.95, 0.6], 0.5, 0.85)
  },

  // ------------------------------------------------------------ the lighthouse
  async Swoop(p) {
    p.on('gold', { at: [0.3, -0.3], slant: -45, glow: 0xe08a3c })
    for (const [a, w] of [[-0.45, 0.13], [0, 0.2], [0.45, 0.13]]) p.wind('dust', [[-1.05 + a, 0.95 + a, -0.5], [-0.3 + a, 0.3 + a, -0.4], [0.3 + a, -0.3 + a, -0.3]], w, { power: 1.2 })
    p.add(await model('moth', { clip: 'attack', at: 0.35, size: 1.5, turn: [30, 40, 0] }), { at: [0.12, -0.08, 0], turn: [0, 0, -18] })
    p.slash('gold', [-0.1, 0.1, 0.5], 1.12, 0.24, -92, 2, { power: 1 })
  },
  async WingDust(p) {
    p.on('void', { at: [0.2, -0.3] })
    p.add(await model('great-moth', { clip: 'idle', at: 0.1, size: 1.5, turn: [52, -10, 0] }), { at: [-0.2, 0.34, -0.3] })
    p.smoke([0x3c1a66, 0x9a4cc8, 0xf0b0ff], [0.4, -0.5, 0.5], 0.66)
    p.smoke([0x3c1a66, 0x9a4cc8, 0xf0b0ff], [-0.42, -0.66, 0.6], 0.5)
    p.smoke([0x3c1a66, 0x9a4cc8, 0xf0b0ff], [0.86, 0.0, 0.4], 0.4)
    p.sparks('void', [0.1, -0.3, 0.8], 1.0, 46, { way: -40, drift: true, long: 0.022, wide: 0.02 })
  },
  Gale(p) {
    p.on('steel', { at: [0, 0] })
    for (const [y, r, w] of [[0.6, 0.86, 0.2], [0.22, 0.66, 0.19], [-0.14, 0.48, 0.17], [-0.46, 0.32, 0.14], [-0.74, 0.18, 0.11]]) {
      p.wind('steel', [[-r, y + 0.03, -0.3], [0, y + 0.2, -0.4], [r, y + 0.05, -0.2]], w * 0.7, { power: 0.7 })
      p.wind('ice', [[r * 1.02, y + 0.08, 0.2], [r * 0.5, y - 0.12, 0.4], [-r * 0.5, y - 0.14, 0.4], [-r * 1.05, y + 0.06, 0.2]], w, { power: 1.15, cover: 0.8 })
    }
    rubble(p, [0, -0.2, 0.5], 0.92, 7, M.stone, 31)
    p.smoke('dust', [0.3, -0.92, 0.5], 0.4)
    p.smoke('dust', [-0.36, -0.94, 0.5], 0.36)
  },
  async SnuffingWings(p) {
    p.on('void', { at: [0, -0.4], glow: 0x4a7aff })
    p.add(await model('great-moth', { clip: 'cast', at: 0.7, size: 1.25, turn: [26, 0, 0] }), { at: [0, 0.3, 0] })
    p.flame('blue', [0, -0.98, 0.5], 0.62, 0.95, { torn: 0.75 })
    p.smoke('smoke', [0.3, -0.34, 0.4], 0.26)
    p.smoke('smoke', [-0.26, -0.18, 0.4], 0.2)
    p.wind('steel', [[-1.05, -0.2, 0.4], [-0.66, -0.7, 0.5], [-0.2, -0.8, 0.5]], 0.12)
    p.wind('steel', [[1.05, -0.2, 0.4], [0.66, -0.7, 0.5], [0.2, -0.8, 0.5]], 0.12)
  },
  DustPuff(p) {
    p.on('dust', { glow: 0xd09a5c })
    const cloud = () => matter(0xe6d2b4, { grain: 2, gloss: 0, dark: 0x9a765c, light: 0xfff6e0 })
    const roll = dice(5)
    p.add(group([[0, 0, 0.44, 0.2], [-0.44, 0.02, 0.32, 0], [0.44, 0.1, 0.33, 0], [-0.24, 0.36, 0.32, -0.1], [0.2, 0.42, 0.34, -0.1], [-0.5, -0.34, 0.28, 0.1], [0.5, -0.32, 0.29, 0.1], [0.02, -0.42, 0.34, 0.15], [0.76, -0.04, 0.17, 0], [-0.78, -0.12, 0.17, 0], [0.7, 0.62, 0.1, 0], [-0.68, 0.58, 0.12, 0], [0.84, 0.4, 0.07, 0]].map(([x, y, r, z]) => group(ball(r, cloud, [x, y, z]), ball(r * 0.5, cloud, [x + r * 0.6, y + r * roll(0.3, 0.7), z + r * 0.3]), ball(r * 0.42, cloud, [x - r * 0.62, y + r * roll(0.2, 0.6), z + r * 0.4])))))
    for (const [x, y, r] of [[-0.62, -0.72, 0.5], [0.62, -0.72, 0.5], [0, -0.86, 0.5]]) p.smoke('dust', [x, y, 0.7], r, { torn: 0.45, soft: 0.6 })
    p.sparks('gold', [0, 0, 0.7], 1.1, 26, { way: 90, drift: true, long: 0.03, wide: 0.02 })
  },

  // ------------------------------------------------------------ the sabre
  async RunicStrike(p) {
    p.on('fire', { slant: 45, at: [0.1, 0.1] })
    p.ray('fire', [[-1.05, -1.05, -0.4], [1.05, 1.05, -0.4]], (u) => 0.62 * Math.sin(Math.PI * Math.min(1, 0.1 + u * 0.85)), { ends: [0.2, 0.2], power: 0.8 })
    p.flame('fire', [-0.75, -0.95, -0.2], 0.75, 2.1, { turn: -45, torn: 0.75 })
    p.flame('fire', [-0.95, -0.7, -0.2], 0.6, 1.8, { turn: -45, torn: 0.8 })
    await sabre(p, 0xff8a24)
    p.sparks('fire', [0.4, 0.4, 0.4], 1.1, 26, { way: 45, spread: 120 })
  },
  async RunicSpin(p) {
    p.on('blue')
    p.slash('blue', [0, 0, -0.3], 1.02, 0.5, 60, 245, { lead: 0, power: 1.4 })
    p.slash('blue', [0, 0, 0.4], 1.02, 0.5, 240, 425, { lead: 0, power: 1.4 })
    await sabre(p, 0x58c8ff, { size: 0.86, turn: [0, -14, -45] })
    p.sparks('ice', [0, 0, 0.6], 1.15, 26)
  },
  async RunicOverhead(p) {
    p.on('gold', { at: [0, -0.6], rays: 0.5 })
    p.slash('gold', [-0.5, -0.62, -0.3], 1.6, 0.75, 14, 102, { lead: 0 })
    await sabre(p, 0xffb030, { at: [0.12, 0.06, 0.2], turn: [0, 16, 176] }, 1.75)
    p.cracks('gold', [0.05, -0.82, 0], 1.0, { tilt: -66 })
    p.burst('holy', [0.1, -0.74, 0.4], 0.95, { rays: 18, power: 1.1 })
    rubble(p, [0.08, -0.8, 0.5], 0.66, 9, M.stone, 41)
  },
  async RunicDance(p) {
    p.on('red')
    p.slash('red', [0, 0.02, -0.4], 1.1, 0.5, 30, 180, { lead: 0.1 })
    await sabre(p, 0xff4a30, { at: [0, 0, -0.1] }, 2.05)
    await sabre(p, 0xff4a30, { turn: [0, 166, 45], at: [0, 0, 0.15] }, 2.05)
    p.slash('red', [0, 0, 0.5], 1.02, 0.34, 150, 268, { lead: 0.1, power: 1.5 })
    p.slash('red', [0, 0, 0.5], 1.02, 0.34, 270, 388, { lead: 0.1, power: 1.5 })
    p.slash('red', [0, 0, 0.5], 1.02, 0.34, 30, 148, { lead: 0.1, power: 1.5 })
  },
  RunicHush(p) {
    p.on('arcane')
    p.slash('arcane', [-0.4, -0.3, -0.4], 1.5, 0.9, -30, 80, { power: 1.1 })
    const lips = soft([[-0.86, 0.02], [-0.42, 0.36], [-0.14, 0.42], [0, 0.34], [0.14, 0.42], [0.42, 0.36], [0.86, 0.02], [0.44, -0.36], [0, -0.48], [-0.44, -0.36]], 90)
    const seam = (x) => 0.05 * Math.cos(x * 3)
    p.add(relief(lips, (d, x, y) => 0.26 * Math.min(1, d / 0.24) ** 0.6 - 0.18 * Math.max(0, 1 - Math.abs(y - seam(x)) / 0.07), () => matter(0xb03060, { dark: 0x541434, light: 0xff9ab0, gloss: 0.9, grain: 5 })), { size: 0.86, turn: [0, -12, 6], at: [-0.02, -0.04, 0] })
    p.add(group([-0.5, -0.25, 0, 0.25, 0.5].map((x, i) => tube([[x - 0.06, 0.26, 0.2], [x, 0.04, 0.3], [x + 0.06, -0.24, 0.2]], 0.032, lit(0xc890ff, 1.5), { rings: 12 }) && tube([[x - (i % 2 ? 0.08 : -0.08), 0.24, 0.24], [x, 0.03, 0.32], [x + (i % 2 ? 0.08 : -0.08), -0.24, 0.24]], 0.034, lit(0xd8a8ff, 1.5), { rings: 12 }))), { size: 0.86, turn: [0, -12, 6], at: [-0.02, -0.04, 0] })
    p.ray('arcane', [[-1, -0.86, 0.6], [0.1, 0.06, 0.6], [1, 0.9, 0.6]], (u) => 0.1 * Math.sin(Math.PI * Math.min(1, 0.04 + u * 0.94)), { ends: [0.02, 0.02], power: 1.8 })
  },

  // ------------------------------------------------------------ the bow
  async RunicFan(p) {
    p.on('green', { at: [0.2, 0.2], rays: 0.2 })
    p.add(await model('longbow', { size: 2.1, plate: 0xd8a860, spark: 0xa0ff50 }), { at: [-0.4, -0.4, -0.2], turn: [0, 0, 45], size: [1.6, 1, 1.6] })
    for (const turn of [-17, -73, -45]) {
      const [x, y] = [-Math.sin(turn * RAD), Math.cos(turn * RAD)]
      p.ray('green', [[-0.5, -0.5, 0.1], [-0.5 + x * 1.5, -0.5 + y * 1.5, 0.1]], (u) => 0.12 * (1 - u * 0.6), { ends: [0.5, 0.05], power: 0.9 })
      flying(p, { vane: M.green, head: M.bright }, { at: [-0.5 + x * 0.85, -0.5 + y * 0.85, 0.3], turn: [0, 24, turn], size: 0.62 })
    }
    p.sparks('green', [0.3, 0.3, 0.6], 1, 16, { way: 45, spread: 120 })
  },
  RunicArrow(p) {
    p.on('blue', { slant: 45, at: [0.2, 0.2] })
    p.ray('blue', [[-1.1, -1.1, -0.2], [0.8, 0.8, -0.2]], (u) => 0.3 * (1 - u * 0.7), { ends: [0.7, 0.05], power: 1 })
    p.add(t.sign(t.SHIELD, M.iron, 0.1, 0.06, { holes: [soft([[-0.2, -0.2], [0.05, -0.32], [0.3, -0.1], [0.24, 0.26], [-0.06, 0.32], [-0.28, 0.1]], 30)] }), { at: [0.12, 0.12, -0.1], size: 0.7, turn: [0, -34, -10] })
    flying(p, { head: lit(0x9ae4ff, 1.2), vane: M.blue }, { size: 1.22, at: [0.02, 0.02, 0.35] })
    p.ring('blue', [0.3, 0.3, 0.3], 0.5, { squash: 0.5, turn: 45 })
    p.sparks('ice', [0.3, 0.3, 0.6], 0.9, 24, { way: 45, spread: 180 })
  },
  RunicSkyArrow(p) {
    p.on('teal', { at: [0, -0.6], slant: 90 })
    p.pillar('teal', [0, -0.95, -0.6], 0.75, 2.3, { fade: 0.15, power: 0.75 })
    p.circle('teal', [0, -0.7, -0.1], 1.0, { points: 5, tilt: -64 })
    p.burst('teal', [0, -0.6, -0.3], 1.0, { rays: 16 })
    flying(p, { head: M.gold, vane: M.gold, wide: 0.38 }, { at: [0, 0.34, 0.4], turn: [0, 24, 180], size: 1.06 })
    rubble(p, [0, -0.7, -0.1], 0.9, 9, M.stone, 15)
  },
  RunicExplosiveArrows(p) {
    p.on('fire', { at: [0.3, 0.3], rays: 0.4 })
    p.burst('fire', [0.46, 0.46, -0.4], 1.1, { rays: 18, power: 1.4 })
    for (const [a, z, size] of [[-0.36, -0.1, 0.86], [0.36, -0.1, 0.86], [0, 0.2, 1.04]]) {
      p.add(t.arrow({ head: lit(0xffb040, 1.4), vane: M.red, wide: 0.3 }), { at: [a * 0.8 - 0.12, -a * 0.8 - 0.12, z], turn: [0, 24, -45], size })
      p.flame('fire', [a * 0.8 + 0.24 * size + 0.1, -a * 0.8 + 0.24 * size + 0.1, z + 0.2], 0.42, 0.72, { turn: -8, power: 1 })
    }
    p.sparks('fire', [0.4, 0.4, 0.6], 1.1, 34)
  },
  async RunicDemonArrow(p) {
    p.on('void', { at: [0.2, 0.2], slant: 45, glow: 0xd02a70 })
    p.comet('void', [0.3, 0.3, -0.3], 0.72, 2.3, { turn: 135, tip: 0.5 })
    p.add(t.skull({ paint: () => matter(0x6a3a5c, { dark: 0x240c2c, light: 0xf088a0, gloss: 0.6 }), eyes: lit(0xffd040, 2.4), horns: M.black, jaw: 0.16 }), { at: [0.22, 0.22, 0], size: 0.66, turn: [0, 26, -30] })
    p.add(t.arrow({ head: lit(0xff4a80, 1.4), vane: M.red, shaft: M.black, wide: 0.3 }), { at: [0.02, 0.02, -0.4], turn: [0, 24, -45], size: 1.26 })
    p.flame('void', [-0.2, -0.05, 0.6], 0.4, 1.0, { turn: 120 })
    p.flame('void', [0.05, -0.2, 0.6], 0.4, 1.0, { turn: 150 })
  },

  // ------------------------------------------------------------ the rod
  RunicOrb(p) {
    p.on('arcane', { at: [0.05, 0.05], rays: 0.5 })
    p.comet('arcane', [0.1, -0.1, -0.1], 0.72, 2.1, { turn: 45, power: 1 })
    p.add(ball(0.46, () => matter(0x9a48f4, { gloss: 1, grain: 3, dark: 0x3c0f98, light: 0xf0b8ff })), { at: [0.12, -0.12, 0] })
    p.bubble('arcane', [0.12, -0.12, 0.5], 0.52, { inside: 0.12, power: 1.3 })
    p.bolt('arcane', [0.12, -0.1, 0.6], [-0.75, -0.7, 0.6], 0.035, { seed: 4 })
    p.bolt('arcane', [0.12, -0.1, 0.6], [0.9, -0.75, 0.6], 0.035, { seed: 7 })
    p.bolt('arcane', [0.12, -0.1, 0.6], [0.72, 0.7, 0.6], 0.03, { seed: 11 })
    p.sparks('arcane', [0.1, -0.1, 0.7], 1.1, 22)
  },
  async RunicCircle(p) {
    p.on('blue', { at: [0, -0.4] })
    p.pillar('blue', [0, -0.5, -0.2], 0.95, 1.5, { power: 0.8 })
    p.circle('blue', [0, -0.36, 0], 1.08, { points: 6, tilt: -56, power: 2 })
    p.add(await model('rod', { size: 1.7, plate: 0xe0b050, spark: 0x8ae0ff }), { at: [0, 0.12, 0.1], turn: [0, 20, 0], size: [1.6, 1, 1.6] })
    p.glow('blue', [0, 0.62, 0.6], 0.42, 1)
    p.sparks('ice', [0, 0, 0.5], 1, 22, { drift: true })
  },
  RunicBarrier(p) {
    p.on('teal', { at: [0, -0.2] })
    const ice = () => matter(0x4cc4dc, { gloss: 1, metal: 0.3, grain: 2.5, dark: 0x0e5478, light: 0xe0ffff })
    p.add(group([-0.84, -0.44, 0, 0.44, 0.84].map((x, i) => put(rock(60 + i, ice, { size: [0.27, 0.72 + 0.14 * Math.cos(x * 2) + (i % 2) * 0.12, 0.2], points: 24, rough: 0.12 }), { at: [x, -0.06, -Math.abs(x) * 0.3 + (i % 2) * 0.12], turn: [0, x * 24, -x * 6] }))))
    p.add(group([-0.84, 0, 0.84].map((x) => put(t.sign(t.STAR, lit(0xd0ffff, 1.5), 0.05, 0.04), { at: [x, 0.14, 0.24 - Math.abs(x) * 0.3], size: 0.13 }))))
    p.ring('teal', [0, -0.8, 0.2], 1.1, { squash: 0.26, power: 1.4 })
    p.glow('teal', [0, -0.1, 0.6], 1.0, 0.35)
    p.sparks('teal', [0, 0, 0.6], 1.1, 18, { drift: true })
  },
  RunicFireArt(p) {
    p.on('red', { at: [0, 0], glow: 0xff5a30 })
    for (const [y, r] of [[-0.72, 0.98], [-0.2, 0.74], [0.26, 0.52]]) p.circle('fire', [0, y, -0.2], r, { points: 5, tilt: -66, power: 1.6 })
    p.pillar('fire', [0, -0.86, -0.2], 0.62, 1.9, { power: 1, fade: 0.4 })
    const almond = soft([[-0.62, 0], [-0.3, 0.3], [0, 0.4], [0.3, 0.3], [0.62, 0], [0.3, -0.27], [0, -0.35], [-0.3, -0.27]], 70)
    p.add(group(relief(almond, slab(0.09, 0.07), M.white), relief(almond, (d) => (d < 0.09 ? 0.15 : -0.1), M.gold), ball(0.25, lit(0xff6a1c, 1.5), [0, 0.02, 0.04], [1, 1, 0.5]), ball(0.09, M.ink, [0, 0.02, 0.15], [0.7, 1.6, 0.5])), { at: [0, 0.2, 0.35], size: 0.98, turn: [0, 14, 0] })
    p.flame('fire', [-0.7, -0.95, 0.5], 0.5, 1)
    p.flame('fire', [0.7, -0.95, 0.5], 0.5, 1)
  },
  RunicArtCircle(p) {
    p.on('red', { at: [0, -0.3], glow: 0xff5a30 })
    p.circle('fire', [0, -0.3, 0], 1.08, { points: 5, tilt: -50, power: 2 })
    p.flame('fire', [0, -0.42, 0.1], 0.9, 1.35)
    p.flame('fire', [-0.62, -0.4, 0.05], 0.46, 0.75)
    p.flame('fire', [0.62, -0.4, 0.05], 0.46, 0.75)
    p.sparks('fire', [0, 0, 0.5], 1, 22, { drift: true })
  },
  RunicMeteor(p) {
    p.on('arcane', { at: [-0.1, -0.2], slant: 45, wide: 1.1 })
    p.comet('arcane', [-0.12, -0.02, -0.2], 0.86, 2.5, { turn: -45, tip: 0.7 })
    p.add(t.meteorite({ r: 0.58, seed: 5, core: lit(0xc070ff, 1.8), stone: () => matter(0x40305c, { dark: 0x18102a, light: 0x8a70c0, metal: 0.3, gloss: 0.6 }) }), { at: [-0.14, -0.04, 0.05], turn: [0, 30, 0] })
    p.circle('arcane', [-0.1, -0.86, 0.2], 0.9, { points: 6, tilt: -74 })
    p.sparks('arcane', [0, 0, 0.8], 1.3, 30, { way: 45, spread: 120 })
  },
}
