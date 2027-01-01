/** The icons of the statuses: one bold thing each, because they are drawn very small. */
import { M, ball, group, hoop, lerp, matter, mirrored, put, relief, rock, slab, soft, taper, tube } from './kit.js'
import * as t from './things.js'

const lit = (color, glow) => () => M.light(color, glow)
const rays = (p, hue) => {
  p.on(hue, { rays: 0.4 })
  p.burst(hue === 'stone' ? 'dust' : hue, [0, 0, -0.6], 1.3, { rays: 18, power: 0.9 })
}
const cross = (t.CROSS).map(([x, y]) => [x * 0.5, y * 0.55 + 0.05])
/** An arrow that points up: what is raised. Turned over: what is lowered. */
const ARROW = mirrored([[0, 1], [0.8, 0.12], [0.34, 0.12], [0.34, -0.9]])
const CHEVRON = [[-0.62, 0.9], [-0.06, 0.9], [0.68, 0], [-0.06, -0.9], [-0.62, -0.9], [0.1, 0]]
/** Two arrow heads that run to the right. */
const hurry = (paint) => group(put(relief(CHEVRON, slab(0.16, 0.1), paint), { at: [-0.4, 0, 0], size: 0.86 }), put(relief(CHEVRON, slab(0.16, 0.1), paint), { at: [0.36, 0, 0.1], size: 0.86 }))
/** The mark of what lowers a number: a red arrow down in the corner. */
const lowered = (p, paint = lit(0xff3a2c, 1.1)) => p.add(relief(ARROW, slab(0.14, 0.1), paint), { at: [0.5, -0.46, 0.6], turn: [0, 0, 180], size: 0.4 })
const raised = (p, paint = lit(0xffd040, 1.1)) => p.add(relief(ARROW, slab(0.14, 0.1), paint), { at: [0.5, 0.42, 0.6], size: 0.4 })
/** The bomb of a rune: the same black ball, with the colour and the light of its rune. */
const bomb = (hue, glow, stone, spark = 'fire') => (p) => {
  rays(p, hue)
  p.add(group(
    ball(0.66, stone, [-0.08, -0.16, 0]),
    put(hoop(0.2, 0.09, M.gold), { at: [0.36, 0.36, 0.14], turn: [-40, 40, 0] }),
    tube([[0.36, 0.36, 0.1], [0.52, 0.62, 0.1], [0.74, 0.6, 0.1]], 0.06, M.bone),
  ))
  p.add(relief(t.FLAME, slab(0.05, 0.04), lit(glow, 1.5)), { at: [-0.1, -0.16, 0.66], size: 0.42 })
  p.burst(spark, [0.76, 0.64, 0.5], 0.5, { rays: 12, power: 1.5 })
  p.sparks(spark, [0.7, 0.6, 0.5], 0.6, 14)
}
/** The guard of a rune that stands around: a shield, its sign in the light. */
const guarded = (p, options, turn = -16) => p.add(t.shield(options), { size: 0.92, turn: [0, turn, 0] })
const steam = (p, x, y, h) => p.wind('dust', [[x, y, 0.6], [x + 0.14, y + h * 0.35, 0.6], [x - 0.12, y + h * 0.7, 0.6], [x + 0.08, y + h, 0.6]], 0.09, { power: 1 })
const footprint = () => group(t.boot({ metal: M.gold, trim: M.gold, leather: M.leather }))

export const STATUSES = {
  // ------------------------------------------------------------ good
  Furious(p) {
    rays(p, 'red')
    for (const s of [1, -1]) p.add(t.sword({ metal: M.bright, long: 1.35, wide: 0.24 }), { at: [-0.3 * s, -0.36, s * 0.14], turn: [0, 18, -42 * s], size: 0.98 })
    p.flame('fire', [0, -1.0, 0.6], 1.0, 1.0)
  },
  Nimble(p) {
    p.on('teal')
    p.wind('teal', [[-1.1, -0.86, -0.4], [0, -0.7, -0.3], [1, -0.86, -0.4]], 0.16)
    p.add(hurry(lit(0x4cf0d0, 0.8)), { turn: [0, -18, 0], size: 0.98 })
  },
  Blessed(p) {
    rays(p, 'holy')
    p.add(t.sign(t.CROSS, M.gold, 0.2, 0.14), { size: 0.84, turn: [0, 18, 0], at: [0, -0.08, 0] })
    p.ring('holy', [0, 0.68, 0.3], 0.62, { squash: 0.34, power: 1.6 })
  },
  Warded(p) {
    rays(p, 'blue')
    guarded(p, { face: () => matter(0x2a90f0, { gloss: 1, grain: 3, light: 0xb0e8ff }), rim: M.gold, sign: cross,signPaint: lit(0xfff0b0, 1.3) })
  },
  Guarded(p) {
    p.on('steel')
    guarded(p, { shape: 'tower', face: M.iron, rim: M.bronze, sign: t.STAR.map(([x, y]) => [x * 0.4, y * 0.4]), signPaint: M.gold }, -26)
  },
  Hardened(p) {
    p.on('stone', { rays: 0.4 })
    p.add(rock(17, M.stone, { size: [0.92, 0.82, 0.6], points: 26, rough: 0.14 }), { turn: [10, 24, 0] })
    p.cracks('gold', [0, 0, 0.62], 0.5, { tilt: 0, many: 1.6, wide: 0.06, power: 1.2 })
    raised(p)
  },
  Thrilled(p) {
    rays(p, 'gold')
    p.add(t.sign(t.BOLT, lit(0xffd23c, 1.2), 0.18, 0.12), { size: 0.96, turn: [0, 18, -8] })
  },
  Tailwind(p) {
    p.on('ice')
    for (const [y, x, curl] of [[0.36, 0.5, 0.36], [-0.12, 0.72, -0.34], [-0.58, 0.3, -0.24]]) {
      p.add(tube([[-1.1, y, 0], [-0.3, y + 0.05, 0.05], [x - 0.1, y, 0.1], [x + 0.2, y + curl * 0.7, 0.1], [x - 0.02, y + curl * 1.35, 0.1], [x - 0.24, y + curl * 0.75, 0.1]], taper(0.12, 0.03, 0.7), lit(0xc4f0ff, 0.9), { rings: 60 }))
    }
    p.sparks('ice', [0, 0, 0.4], 1, 14, { drift: true })
  },
  // ------------------------------------------------------------ bad
  Stunned(p) {
    p.on('gold', { rays: 0.6 })
    p.add(t.horseshoeStar(M.gold), { size: 0.85, turn: [0, 14, -10] })
    p.ring('holy', [0, 0, 0.1], 0.95, { squash: 0.35, turn: -14 })
  },
  Knocked(p) {
    p.on('ember', { glow: 0xff7a2c })
    p.slash('fire', [-0.9, 0, 0], 0.86, 0.36, -62, 62, { lead: 0, power: 1.5 })
    p.slash('fire', [-0.9, 0, 0], 1.3, 0.34, -48, 48, { lead: 0, power: 1.5 })
    p.add(relief(ARROW, slab(0.16, 0.1), M.steel), { at: [0.2, 0, 0.3], turn: [0, 14, -90], size: 0.7 })
  },
  Rooted(p) {
    p.on('green')
    const root = () => matter(0x7a4a24, { grain: 7, long: 0.4, dark: 0x3a1c14, light: 0xd89a54 })
    p.add(footprint(), { size: 0.72, at: [0.02, 0.1, 0], turn: [4, -20, 0] })
    p.add(group(
      tube([[-1.1, -0.9, 0], [-0.6, -0.5, 0.4], [0.1, -0.4, 0.56], [0.6, -0.1, 0.3], [0.5, 0.3, -0.1]], taper(0.17, 0.05, 0.7), root),
      tube([[1.1, -1.0, 0.1], [0.6, -0.7, 0.5], [0, -0.1, 0.5], [-0.5, 0.2, 0.3], [-0.36, 0.56, 0]], taper(0.17, 0.04, 0.7), root),
      tube([[-0.5, -1.1, 0.5], [0, -0.8, 0.7], [0.7, -0.5, 0.6], [0.95, 0.1, 0.4]], taper(0.13, 0.02, 0.6), root),
    ))
    p.add(group([[0.86, 0.3, 20], [-0.5, 0.66, 60], [-0.86, -0.4, 80]].map(([x, y, turn]) => put(relief(soft([[0, -0.2], [0.13, 0.04], [0, 0.28], [-0.13, 0.04]], 30), slab(0.04, 0.05), M.green), { at: [x, y, 0.5], turn: [0, 0, turn], size: 1.1 }))))
  },
  Silenced(p) {
    p.on('arcane')
    const lips = soft([[-0.9, 0.02], [-0.42, 0.4], [-0.14, 0.46], [0, 0.36], [0.14, 0.46], [0.42, 0.4], [0.9, 0.02], [0.44, -0.4], [0, -0.52], [-0.44, -0.4]], 90)
    p.add(relief(lips, (d, x, y) => 0.26 * Math.min(1, d / 0.24) ** 0.6 - 0.18 * Math.max(0, 1 - Math.abs(y - 0.05 * Math.cos(x * 3)) / 0.07), () => matter(0xc03a68, { dark: 0x541434, light: 0xff9ab0, gloss: 0.9, grain: 5 })))
    const bar = [[-0.16, 1.1], [0.16, 1.1], [0.16, -1.1], [-0.16, -1.1]]
    p.add(group(put(relief(bar, slab(0.12, 0.08), M.iron), { turn: [0, 0, 50] }), put(relief(bar, slab(0.12, 0.08), M.iron), { turn: [0, 0, -50], at: [0, 0, 0.1] })), { at: [0, 0, 0.36], size: 0.9 })
  },
  Burning(p) {
    p.on('fire', { at: [0, -0.2] })
    p.flame('fire', [0, -1.02, 0], 1.5, 2.1, { torn: 0.55 })
    p.flame('fire', [-0.5, -1.02, 0.2], 0.8, 1.2, { torn: 0.6 })
    p.flame('fire', [0.52, -1.02, 0.2], 0.8, 1.3, { torn: 0.6 })
  },
  Wounded(p) {
    p.on('red')
    p.add(t.drop(() => matter(0xd01024, { gloss: 1, grain: 2.6, dark: 0x5a0614, light: 0xff8a7a })), { size: 0.92, turn: [0, 18, 0], at: [-0.12, 0, 0] })
    p.add(t.drop(() => matter(0xd01024, { gloss: 1, grain: 2.6, dark: 0x5a0614, light: 0xff8a7a })), { size: 0.36, turn: [0, 18, 0], at: [0.62, -0.42, 0.2] })
  },
  Pierced(p) {
    p.on('red', { slant: 45 })
    guarded(p, { face: M.iron, rim: M.steel, bosses: false }, 0)
    p.cracks('red', [0.05, 0.05, 0.4], 0.62, { tilt: 0, many: 2, wide: 0.1, power: 1.5 })
    p.add(t.arrow({ wide: 0.3, vane: M.red }), { at: [-0.02, -0.02, 0.5], turn: [0, 34, 135], size: 1.05 })
  },
  Weakened(p) {
    p.on('void')
    p.add(t.sword({ metal: M.iron, snapped: true, wide: 0.26 }), { at: [-0.18, -0.12, 0], turn: [0, 18, -30], size: 1.1 })
    p.add(relief([[-0.2, -0.3], [0.02, -0.12], [0.2, -0.34], [0.16, 0.2], [0, 0.5], [-0.16, 0.2]], slab(0.08, 0.1), M.iron), { at: [0.5, 0.52, 0.1], turn: [0, 18, -74], size: 0.98 })
    lowered(p)
  },
  Hampered(p) {
    p.on('stone')
    p.add(t.chain([[-1.05, 0.95, -0.2], [-0.5, 0.7, 0.1], [0, 0.42, 0.1]], M.iron, { size: 0.9 }))
    p.add(ball(0.62, () => matter(0x565c70, { metal: 0.7, gloss: 0.6, dark: 0x1c2032, light: 0xb4c4e0 }), [0.16, -0.26, 0]))
    p.add(group([[0.16, 0.36, 0], [0.76, -0.2, 0.1], [-0.42, -0.4, 0.2], [0.24, -0.86, 0.1]].map(([x, y, z], i) => put(rock(i, M.iron, { size: [0.1, 0.1, 0.1], points: 12 }), { at: [x, y, z] }))))
    lowered(p, lit(0xffb02c, 1.1))
  },
  Staggered(p) {
    p.on('gold')
    p.add(footprint(), { size: 0.76, at: [-0.1, 0.12, 0.1], turn: [0, -16, 34] })
    p.add(group([[-0.6, -0.8, 0.3], [0.1, -0.86, 0.34], [0.72, -0.76, 0.26]].map(([x, y, r], i) => put(rock(i + 3, M.stone, { size: [r, r * 0.5, r], points: 20 }), { at: [x, y, 0] }))))
    p.slash('gold', [0.1, 0.1, 0.4], 0.92, 0.2, 10, 70, { power: 1.3 })
    p.slash('gold', [-0.1, 0.1, 0.4], 0.92, 0.2, 130, 190, { power: 1.3 })
  },
  Cursed(p) {
    p.on('void', { rays: 0.3 })
    p.flame('void', [0, -0.75, -0.5], 1.5, 1.85)
    p.add(t.skull({ paint: M.bone, eyes: () => M.light(0xd050ff, 2) }), { size: 0.98, at: [0, -0.02, 0], turn: [6, 18, 0] })
  },
  Terrified(p) {
    p.on('ice', { glow: 0x5a6aff })
    const ghost = soft(mirrored([[0, 0.92], [0.4, 0.84], [0.68, 0.5], [0.72, 0], [0.78, -0.9], [0.52, -0.66], [0.26, -0.92], [0, -0.68]]), 130)
    p.add(relief(ghost, (d) => 0.34 * Math.min(1, d / 0.4) ** 0.55, () => matter(0xc8dcff, { gloss: 0.3, grain: 2.6, dark: 0x4a5cb0, light: 0xffffff })))
    p.add(group(ball(0.17, M.ink, [-0.26, 0.3, 0.32], [0.8, 1.2, 0.4]), ball(0.17, M.ink, [0.26, 0.3, 0.32], [0.8, 1.2, 0.4]), ball(0.22, M.ink, [0, -0.2, 0.34], [0.8, 1.25, 0.3])))
    p.glow('ice', [0, 0, -0.5], 1.2, 0.8)
  },
  Unmasked(p) {
    p.on('red', { rays: 0.4 })
    p.add(t.mask({ broken: true, tear: M.red }), { size: 0.96, turn: [4, 16, -6] })
    p.ray('red', [[-0.6, 1.0, 0.7], [0.12, 0.1, 0.7], [0.5, -1.0, 0.7]], (u) => 0.1 * Math.sin(Math.PI * Math.min(1, 0.05 + u * 0.92)), { ends: [0.05, 0.05], power: 1.6 })
  },
  Called(p) {
    p.on('gold')
    p.add(group(
      tube([[-0.86, 0.36, 0], [-0.62, -0.22, 0.1], [-0.02, -0.4, 0.2], [0.44, 0, 0.2], [0.6, 0.42, 0.2]], (u) => lerp(0.07, 0.34, u ** 1.5), () => matter(0xe8d0a0, { gloss: 0.7, dark: 0x8a5230, light: 0xfff6d8, grain: 4, long: 0.6 }), { rings: 70 }),
      put(hoop(0.35, 0.07, M.gold), { at: [0.6, 0.42, 0.2], turn: [62, 24, 0] }), put(hoop(0.2, 0.05, M.gold), { at: [-0.04, -0.4, 0.2], turn: [0, 80, 0] }),
    ), { size: 0.88, at: [-0.08, -0.12, 0] })
    for (const r of [0.4, 0.62]) p.slash('holy', [0.4, 0.24, 0.5], r + 0.12, 0.14, 20, 110, { power: 1.5 })
  },
  // ------------------------------------------------------------ helmet, armour and shoes
  HalfShield(p) {
    p.on('red', { rays: 0.4 })
    p.add(t.heart(() => matter(0xe02238, { gloss: 1, grain: 3, dark: 0x6a0a1c, light: 0xff9a8a })), { size: 0.84, at: [-0.14, 0.12, 0], turn: [0, 14, 0] })
    p.add(t.shield({ face: M.blue, rim: M.gold, signPaint: M.gold }), { size: 0.54, at: [0.42, -0.36, 0.56], turn: [0, -10, 0] })
  },
  Focused(p) {
    p.on('arcane')
    p.add(t.hourglass(), { size: 0.9, turn: [8, 20, -10] })
    raised(p, lit(0xd0a0ff, 1.1))
  },
  Sheltered(p) {
    p.on('ice', { at: [0, 0] })
    p.add(t.shield({ face: M.steel, rim: M.gold, signPaint: M.gold }), { size: 0.5, turn: [0, -18, 0], at: [0, -0.04, 0] })
    p.bubble('ice', [0, 0, 0.7], 0.92, { inside: 0.1, power: 1.5 })
  },
  Rolling(p) {
    p.on('teal')
    for (const s of [0, 180]) {
      p.slash('teal', [0, 0, 0], 0.92, 0.42, s + 10, s + 160, { lead: 0.1, power: 1.7 })
      const a = (s + 158) * Math.PI / 180
      p.add(relief([[-0.36, -0.12], [0, 0], [0.36, -0.12], [0, 0.46]], slab(0.1, 0.07), lit(0x7af0e0, 1.1)), { at: [Math.cos(a) * 0.66, Math.sin(a) * 0.66, 0.3], turn: [0, 0, s + 166], size: 0.94 })
    }
    p.glow('teal', [0, 0, -0.3], 0.7, 0.8)
  },
  Swift(p) {
    p.on('green', { at: [-0.2, 0] })
    p.add(t.boot({ metal: M.gold, trim: M.gold, wing: M.white, tier: 1 }), { size: 0.94, at: [0.12, 0, 0], turn: [4, -20, -10] })
  },
  Rushing(p) {
    p.on('fire', { at: [-0.3, -0.2] })
    p.flame('fire', [-0.1, -0.3, -0.2], 1.0, 1.5, { turn: 82, torn: 0.7 })
    p.flame('fire', [0, 0.3, -0.3], 0.8, 1.4, { turn: 84, torn: 0.7 })
    p.add(t.boot({ metal: M.bronze, trim: M.gold }), { size: 0.9, at: [0.24, 0, 0.1], turn: [4, -20, -20] })
  },
  Renowned(p) {
    p.on('arcane', { rays: 0.5 })
    p.add(t.sign(t.STAR, () => matter(0xa050f0, { gloss: 1, grain: 3, dark: 0x40127c, light: 0xf0c0ff }), 0.2, 0.3), { size: 0.96, turn: [0, 16, -8] })
    p.star('holy', [0.62, 0.6, 0.6], 0.4)
    p.star('holy', [-0.7, -0.5, 0.6], 0.24)
  },
  // ------------------------------------------------------------ runic weapons
  RunicBurning(p) {
    p.on('arcane', { at: [0, -0.2] })
    p.flame('arcane', [0, -1.02, -0.2], 1.7, 2.1, { torn: 0.55 })
    p.flame('fire', [0, -1.02, 0.2], 1.0, 1.4, { torn: 0.5 })
  },
  RunicWeakened(p) {
    p.on('arcane', { rays: 0.4 })
    p.add(t.sword({ metal: M.dark, snapped: true, wide: 0.26 }), { at: [-0.18, -0.12, 0], turn: [0, 18, -30], size: 1.1 })
    p.add(relief([[-0.2, -0.3], [0.02, -0.12], [0.2, -0.34], [0.16, 0.2], [0, 0.5], [-0.16, 0.2]], slab(0.08, 0.1), M.dark), { at: [0.5, 0.52, 0.1], turn: [0, 18, -74] })
    p.bolt('arcane', [0.05, 0.3, 0.4], [0.4, 0.52, 0.4], 0.05, { seed: 3 })
    lowered(p, lit(0xd060ff, 1.2))
  },
  Riddled(p) {
    p.on('red')
    guarded(p, { face: M.steel, rim: M.iron, bosses: false }, 0)
    p.add(group([[-0.34, 0.36, 0.17], [0.3, 0.42, 0.13], [0.04, -0.06, 0.2], [0.36, -0.2, 0.12], [-0.26, -0.3, 0.13]].map(([x, y, r], i) => group(ball(r, M.ink, [x, y, 0.3], [1, 1, 0.3]), put(hoop(r, 0.035, M.bright), { at: [x, y, 0.33] }), put(rock(i, M.iron, { size: [r * 0.5, r * 0.3, 0.05], points: 10 }), { at: [x + r, y + r * 0.7, 0.36] })))))
  },
  Stoneguard(p) {
    p.on('stone', { rays: 0.4 })
    guarded(p, { shape: 'tower', face: M.stone, rim: M.stone, sign: cross, signPaint: lit(0xffc850, 1.3), bosses: false }, -22)
    p.add(group([[-0.84, -0.7, 0.24], [0.84, -0.74, 0.22], [0, -0.92, 0.26]].map(([x, y, r], i) => put(rock(i + 9, M.stone, { size: [r, r * 0.7, r], points: 18 }), { at: [x, y, 0.4] }))))
  },
  RunicFireExplosive: bomb('fire', 0xff8a24, () => matter(0x8c2410, { gloss: 0.9, metal: 0.4, dark: 0x300a08, light: 0xffa050 })),
  RunicStoneExplosive: bomb('stone', 0xffc070, () => matter(0x8c8078, { gloss: 0.4, grain: 5, dark: 0x3c3034, light: 0xe8d8c4 })),
  RunicHolyExplosive: bomb('holy', 0xfffbe0, () => matter(0xe0a028, { gloss: 1, metal: 0.6, dark: 0x7c4410, light: 0xfff0a0 }), 'holy'),
  RunicPlainExplosive: bomb('steel', 0xe8f0ff, () => matter(0x3c4256, { gloss: 0.9, metal: 0.6, dark: 0x10121e, light: 0xa8b8d8 })),
  // ------------------------------------------------------------ banner and food
  Bannered(p) {
    p.on('gold', { rays: 0.5 })
    p.add(t.banner(), { size: 0.96, turn: [0, 16, 0] })
  },
  SoupFed(p) {
    p.on('ember', { glow: 0xff9040 })
    p.add(t.bowl({ inside: 0xe0702c }), { size: 0.98, at: [0, -0.28, 0] })
    for (const x of [-0.36, 0.06, 0.44]) steam(p, x, 0.02, 0.86)
  },
  StewFed(p) {
    p.on('ember', { glow: 0xff7a40 })
    p.add(t.meat(), { size: 0.98, turn: [0, 0, 0] })
    steam(p, 0.3, 0.3, 0.66)
  },
  BreadFed(p) {
    p.on('gold')
    p.add(t.bread(), { size: 0.98 })
  },
  StoneDrunk(p) {
    p.on('stone', { rays: 0.4 })
    p.add(t.bottle({ shape: 'square', liquid: 0x9a8c84, glow: 0.05, trim: M.bronze, sign: t.SHIELD, signPaint: M.gold }), { size: 0.98, turn: [4, 14, 8] })
  },
  // ------------------------------------------------------------ arcane
  ArcaneMark(p) {
    p.on('arcane')
    p.ring('arcane', [0, 0, 0], 0.86, { wide: 0.12, power: 1.6 })
    p.add(group([0, 90, 180, 270].map((turn) => put(relief([[-0.17, 0.98], [0.17, 0.98], [0, 0.36]], slab(0.1, 0.07), lit(0xff4a80, 1.1)), { turn: [0, 0, turn] }))), { at: [0, 0, 0.3] })
    p.add(ball(0.2, lit(0xe0a0ff, 1.7), [0, 0, 0.2]))
  },
  ArcaneSurge(p) {
    rays(p, 'arcane')
    p.add(relief(ARROW, slab(0.18, 0.12), () => matter(0x9a48f0, { gloss: 1, grain: 3, dark: 0x3c1080, light: 0xf0c0ff })), { size: 0.9, turn: [0, 18, 0] })
    p.bolt('arcane', [-0.8, -0.9, 0.5], [-0.6, 0.5, 0.5], 0.045, { seed: 4 })
    p.bolt('arcane', [0.8, -0.9, 0.5], [0.66, 0.5, 0.5], 0.045, { seed: 8 })
  },
  ArcaneWard(p) {
    rays(p, 'arcane')
    guarded(p, { face: () => matter(0x7a30e0, { gloss: 1, grain: 3, dark: 0x2c0c70, light: 0xd8a0ff }), rim: lit(0xd8a0ff, 1), sign: t.STAR.map(([x, y]) => [x * 0.42, y * 0.42 + 0.06]), signPaint: lit(0xfff0c0, 1.4), bosses: false })
  },
  RunicArcaneExplosive: bomb('arcane', 0xe8b0ff, () => matter(0x6a28c8, { gloss: 1, metal: 0.4, dark: 0x240a5c, light: 0xd898ff }), 'arcane'),
}

/** The golden frame of a shield behind what is resisted: the same for the four. */
const resisted = (hue, paint) => (p) => {
  p.on(hue, { rays: 0.4 })
  p.add(t.shield({ face: M.dark, rim: M.gold, signPaint: M.dark }), { size: 0.98, turn: [0, 0, 0] })
  paint(p)
}

/** What is not a spell nor a status: the focus, what is resisted, the gold and the fame. */
export const SIGNS = {
  Focus(p) {
    p.on('blue', { rays: 0.4 })
    p.glow('blue', [0, 0, -0.4], 1, 1)
    p.add(t.sign(soft([[0, 0.98], [0.5, 0.42], [0.62, 0], [0.5, -0.42], [0, -0.98], [-0.5, -0.42], [-0.62, 0], [-0.5, 0.42]], 8), () => matter(0x2a8cff, { gloss: 1, grain: 2.6, dark: 0x0c2c90, light: 0xc0ecff }), 0.36, 0.5), { turn: [0, 18, -12], size: 0.94 })
    p.star('ice', [-0.16, 0.34, 0.8], 0.5)
  },
  ResistStun: resisted('gold', (p) => p.add(t.horseshoeStar(M.gold), { size: 0.5, at: [0, 0.1, 0.4], turn: [0, 14, -10] })),
  ResistRoot: resisted('green', (p) => {
    const root = () => matter(0x9a6030, { grain: 7, long: 0.4, dark: 0x4a2414, light: 0xf0b468 })
    const leaf = (x, y, turn) => put(relief(soft([[0, -0.24], [0.17, 0.04], [0, 0.34], [-0.17, 0.04]], 30), slab(0.05, 0.05), M.green), { at: [x, y, 0.1], turn: [0, 0, turn] })
    // A stump with its roots spread below, and two leaves.
    p.add(group(
      tube([[0, 0.42, 0], [0.02, 0.05, 0.1], [-0.12, -0.3, 0.1], [-0.02, -0.74, 0.05]], taper(0.17, 0.02, 0.6), root),
      tube([[0, 0.3, 0.05], [0.1, -0.02, 0.12], [0.42, -0.16, 0.1], [0.4, -0.5, 0.08]], taper(0.14, 0.02, 0.5), root),
      tube([[0, 0.3, 0.05], [-0.1, 0, 0.12], [-0.44, -0.04, 0.1], [-0.46, -0.4, 0.08]], taper(0.14, 0.02, 0.5), root),
      leaf(0.24, 0.56, -50), leaf(-0.22, 0.6, 46),
    ), { at: [0, 0.1, 0.34], size: 0.98 })
  }),
  ResistSilence: resisted('arcane', (p) => {
    p.add(relief(soft([[-0.9, 0.02], [-0.42, 0.4], [0, 0.34], [0.42, 0.4], [0.9, 0.02], [0.44, -0.4], [0, -0.52], [-0.44, -0.4]], 70), (d, x, y) => 0.26 * Math.min(1, d / 0.24) ** 0.6 - 0.2 * Math.max(0, 1 - Math.abs(y) / 0.09), () => matter(0xb060ff, { dark: 0x3c1070, light: 0xf0c0ff, gloss: 0.9 })), { size: 0.6, at: [0, 0.1, 0.34] })
  }),
  ResistShove: resisted('ember', (p) => p.add(relief(ARROW, slab(0.16, 0.1), lit(0xff8a34, 0.9)), { at: [0, 0.08, 0.36], turn: [0, 10, -90], size: 0.56 })),
  Gold(p) {
    const edge = (Math.PI * 2) / 80
    const coin = Array.from({ length: 80 }, (_, i) => [Math.cos(i * edge), Math.sin(i * edge)])
    p.add(group(
      relief(coin, (d) => (d < 0.17 ? 0.16 * Math.min(1, d / 0.05) : 0.09), M.gold, { back: true }),
      put(t.sign(t.STAR, M.gold, 0.07, 0.12), { size: 0.52, at: [0, 0, 0.1] }),
    ), { turn: [-10, 26, 0] })
  },
  Fame(p) {
    p.add(t.sign(t.STAR, () => matter(0xa050f0, { gloss: 1, grain: 3, dark: 0x40127c, light: 0xf0c0ff }), 0.2, 0.3, { back: true }), { turn: [0, 20, -8] })
  },
}
