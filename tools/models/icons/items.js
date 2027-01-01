/** The icons of what one carries. There is nothing behind them. */
import { M, crystal, frame, group, matter, model, put, relief, rock, soft } from './kit.js'
import { token } from './runes.js'
import * as t from './things.js'

/** What each tier is made of: copper and leather, then steel and blue, then black metal, gold and ember. */
const TIERS = [
  { tier: 1, metal: M.copper, trim: M.iron, grip: M.wood, leather: M.leather, cloth: M.leather, plume: M.leather },
  { tier: 2, metal: M.steel, trim: M.bronze, grip: M.wood, leather: M.darkLeather, cloth: M.blue, plume: M.blue, stone: () => M.gem(0x2f8cff) },
  {
    tier: 3, metal: M.black, trim: M.gold, grip: M.darkWood, leather: M.ink, cloth: M.red, plume: M.red, twin: true,
    stone: () => M.light(0xff5a14, 1.5), lines: () => M.light(0xff7a1c, 1.5), edge: () => M.light(0xff6a18, 1.3), tips: () => M.light(0xff6a18, 1.3),
  },
]
/** The same for the weapons of the game: their metal and the light in them. */
const ARMS = [{ plate: 0xc97c46, spark: 0xd89050 }, { plate: 0xc6d4ec, spark: 0x4ab4ff }, { plate: 0x6a566e, spark: 0xff5a14 }]

/** The best ones shine. */
const best = (p, tier, [x, y]) => {
  if (tier.tier === 3) p.star('gold', [x, y, 0.9], 0.24)
}
const tools = {
  PlateHelmet: (p, k) => { p.add(t.helmet(k), { turn: [8, 26, 0], size: k.tier === 3 ? 0.88 : 1.06, at: [0, k.tier === 1 ? 0 : -0.12, 0] }); best(p, k, [0.5, 0.66]) },
  PlateArmor: (p, k) => { p.add(t.cuirass(k), { turn: [6, 14, 0], size: k.tier === 3 ? 0.88 : 0.96, at: [0, k.tier === 3 ? -0.08 : 0.06, 0] }); best(p, k, [-0.66, 0.74]) },
  PlateBoots: (p, k) => {
    p.add(t.boot(k), { turn: [10, 24, 4], at: [-0.26, 0.16, -0.4], size: 0.88 })
    p.add(t.boot(k), { turn: [10, -22, 0], at: [0.16, -0.06, 0.3], size: 0.92 })
    best(p, k, [0.3, 0.66])
  },
  Axe: (p, k) => { p.add(t.axe(k), { turn: [0, -14, -38], size: 0.98, at: [-0.16, -0.1, 0] }); best(p, k, [0.72, 0.66]) },
  Mallet: (p, k) => { p.add(t.hammer({ ...k, metal: k.tier === 1 ? M.wood : k.metal, trim: k.tier === 1 ? M.copper : k.trim }), { turn: [0, -22, -38], size: 0.98, at: [-0.14, -0.14, 0] }); best(p, k, [0.72, 0.72]) },
  Pickaxe: (p, k) => { p.add(t.pickaxe(k), { turn: [0, -14, -40], size: 0.98, at: [-0.14, -0.14, 0] }); best(p, k, [0.76, 0.24]) },
  RunicSabre: async (p, k) => { p.add(await model('sabre', { size: 2.75, ...ARMS[k.tier - 1] }), { turn: [0, -14, -45] }); best(p, k, [0.66, 0.72]) },
  RunicLongbow: async (p, k) => { p.add(await model('longbow', { size: 2.6, ...ARMS[k.tier - 1] }), { turn: [0, -10, -45], size: [1.5, 1, 1.9] }); best(p, k, [0.6, 0.2]) },
  RunicRod: async (p, k) => { p.add(await model('rod', { size: 2.7, ...ARMS[k.tier - 1] }), { turn: [0, 20, -45], size: [1.75, 1, 1.75] }); best(p, k, [0.72, 0.3]) },
}

/** The head of an animal: the rest goes out of the square. */
async function bust(p, name, options, at) {
  p.isWhole = false
  p.add(await model(name, { bone: 'head', ...options }), { at })
}

/** Two logs on a third. */
const logs = (options) => group(
  put(t.log(options), { at: [-0.44, -0.4, 0], turn: [16, -38, 0], size: 0.86 }),
  put(t.log(options), { at: [0.42, -0.46, 0.1], turn: [16, -38, 0], size: 0.86 }),
  put(t.log(options), { at: [-0.02, 0.32, 0.1], turn: [16, -38, 0], size: 0.9 }),
)
/** A stone of a vein: dark, with pieces of metal in it. */
const ore = (stone, metal, seed) => group(
  t.heap(stone, seed),
  t.nuggets(metal, [[-0.38, 0.4, 0.42, 0.25], [0.12, 0.2, 0.56, 0.29], [-0.3, -0.06, 0.56, 0.2], [0.28, 0.56, 0.26, 0.2], [0.56, -0.38, 0.72, 0.21], [-0.55, -0.42, 0.72, 0.18], [0.06, -0.62, 0.84, 0.13], [-0.72, 0.14, 0.2, 0.16]], seed + 3),
)

export const ITEMS = {
  ...Object.fromEntries(TIERS.flatMap((tier, i) => Object.entries(tools).map(([name, paint]) => [`${name}${['', '2', '3'][i]}`, (p) => paint(p, tier)]))),

  Horse: (p) => bust(p, 'horse', { size: 1.4, turn: [4, 50, 0], up: -0.24 }, [0, 0.08]),
  FrostWolf: (p) => bust(p, 'frost-wolf', { size: 1.75, turn: [4, 40, 0], up: 0 }, [-0.1, 0.05]),
  VharokCub: (p) => bust(p, 'vharok-cub', { size: 1.55, turn: [4, 42, 0], up: 0.02 }, [-0.08, 0.05]),

  LightWood: (p) => void p.add(logs({ bark: () => matter(0xa87848, { dark: 0x5c3820, light: 0xdcb078, grain: 12, long: 5 }), heartwood: 0xf4d296, rings: 0xb07c44 }), { size: 0.98 }),
  DarkWood: (p) => void p.add(logs({ bark: () => matter(0x4a3034, { dark: 0x20141a, light: 0x7c5450, grain: 12, long: 5 }), heartwood: 0x9a6040, rings: 0x4c2a22 }), { size: 0.98 }),
  EmberWood(p) {
    p.add(logs({ bark: () => matter(0x2c2028, { dark: 0x120c10, light: 0x5c4048, grain: 12, long: 5 }), heartwood: 0x5a2a20, rings: 0xff7a20, ember: () => M.light(0xff5a10, 1.5) }), { size: 0.98 })
    p.sparks('fire', [0, 0.2, 0.9], 0.85, 12, { way: 90, spread: 120 })
  },
  Limestone: (p) => void p.add(t.heap(M.sand, 3), { size: 1.12, at: [0, 0.06, 0] }),
  Granite: (p) => void p.add(t.heap(() => matter(0x666b80, { dark: 0x34384c, light: 0xaab0c0, grain: 16, gloss: 0.3 }), 11), { size: 1.12, at: [0, 0.06, 0] }),
  Obsidian(p) {
    const glass = () => matter(0x33283e, { dark: 0x0e0a14, light: 0x7a62a0, metal: 0.5, gloss: 1, grain: 3 })
    p.add(t.crystals(glass, 4), { size: 1.02, at: [0, -0.02, 0] })
    p.add(group([[-0.12, -0.6, 0.45, 20], [0.3, -0.7, 0.4, -20], [-0.45, -0.74, 0.3, 34]].map(([x, y, z, turn], i) => put(crystal(0.5, 0.05, () => M.light(0xff5a14, 1.4), { seed: i + 2 }), { at: [x, y, z], turn: [0, 0, turn] }))))
    p.glow('fire', [0, -0.8, -0.2], 0.7, 0.5)
  },
  Copper: (p) => void p.add(ore(M.stone, M.copper, 3), { size: 1.08, at: [0, 0.06, 0] }),
  Iron: (p) => void p.add(ore(() => matter(0x6e5650, { dark: 0x3a2a2c, light: 0xa88470, grain: 6 }), M.bright, 11), { size: 1.08, at: [0, 0.06, 0] }),
  EmberOre(p) {
    p.add(ore(() => matter(0x352a34, { dark: 0x150f16, light: 0x6c5260, grain: 5, gloss: 0.4 }), () => M.light(0xff6414, 1.5), 21), { size: 1.08, at: [0, 0.06, 0] })
    p.sparks('fire', [0, 0.1, 0.9], 0.95, 14, { way: 90, spread: 160 })
  },
  DragonScale(p) {
    const outline = soft([[0, 0.98], [0.5, 0.74], [0.76, 0.2], [0.6, -0.4], [0, -1.02], [-0.6, -0.4], [-0.76, 0.2], [-0.5, 0.74]], 90)
    // It has grown by rings, and has a keel in the middle.
    const plate = (paint, rim) => group(
      relief(outline, (d, x) => 0.03 + 0.3 * Math.min(1, d / 0.55) ** 0.7 + 0.12 * Math.max(0, 1 - Math.abs(x) / 0.16) * Math.min(1, d * 5) + 0.02 * Math.max(0, Math.sin(d * 42)) ** 3, paint),
      frame(outline, 0.075, 0.08, rim),
    )
    const horn = (base, dark, light) => () => matter(base, { dark, light, gloss: 0.9, metal: 0.4, grain: 4 })
    p.add(plate(horn(0x7a1a1c, 0x30080f, 0xc83c28), M.black), { at: [-0.62, 0.3, -0.35], turn: [0, -20, 34], size: 0.7 })
    p.add(plate(horn(0x7a1a1c, 0x30080f, 0xc83c28), M.black), { at: [0.72, 0.26, -0.35], turn: [0, 20, -40], size: 0.66 })
    p.add(plate(horn(0xd23a18, 0x6a1410, 0xff9a3c), M.bronze), { at: [0, -0.04, 0.1], turn: [-6, 20, -6], size: 0.95 })
  },
  FieldBanner: (p) => void p.add(t.banner(), { turn: [0, 16, -8], size: 0.92 }),
  WoodenSword: (p) => void p.add(t.sword({ metal: () => matter(0xc08a50, { dark: 0x70442a, light: 0xeec080, gloss: 0.15, grain: 12, long: 7 }), trim: M.wood, grip: M.leather, wide: 0.2 }), { turn: [0, 18, -45], at: [-0.18, -0.18, 0], size: 1.18 }),

  FameElixir(p) {
    p.add(t.bottle({ shape: 'flask', liquid: 0xa040f0, sign: t.STAR, glow: 0.6 }), { turn: [6, 0, 10], size: 1.02, at: [0, 0.03, 0] })
    p.star('gold', [0.5, 0.36, 0.9], 0.26)
    p.star('gold', [-0.6, 0.1, 0.9], 0.18)
  },
  HealingPotion: (p) => void p.add(t.bottle({ sign: t.HEART }), { turn: [6, 0, -12], size: 1.0, at: [0, 0.08, 0] }),
  StonePotion: (p) => void p.add(t.bottle({ shape: 'square', liquid: 0x9a8c84, glow: 0.05, trim: M.iron, sign: t.SHIELD, signPaint: M.bronze }), { turn: [6, 14, 8], size: 1.02, at: [0, 0.08, 0] }),
  FireVial(p) {
    p.add(t.bottle({ shape: 'tall', liquid: 0xe83c08, glow: 0.7, trim: M.black, cork: M.red, sign: t.FLAME, signPaint: () => M.light(0xffc040, 1.5) }), { turn: [6, 0, -24] })
    p.sparks('fire', [0, 0, 0.9], 0.95, 12, { way: 90, spread: 140 })
  },
  MushroomSoup(p) {
    p.add(t.bowl({ inside: 0xd89a50 }), { at: [0, -0.24, 0], size: 1.04 })
    p.add(t.mushroom({ size: 0.72 }), { at: [-0.3, -0.12, 0.14], turn: [10, 0, 14] })
    p.add(t.mushroom({ size: 0.56, cap: M.leather, spots: null }), { at: [0.32, -0.12, 0.2], turn: [10, 0, -18] })
  },
  HunterStew(p) {
    p.add(t.bowl({ paint: M.iron, trim: M.bronze, inside: 0x8a3a1c }), { at: [0, -0.24, 0], size: 1.04 })
    p.add(t.meat(), { at: [0.0, 0.26, 0.1], turn: [0, 0, -36], size: 0.74 })
    p.add(group(put(rock(3, () => matter(0xf08a2c), { size: [0.17, 0.12, 0.14] }), { at: [-0.5, -0.04, 0.36] }), put(rock(5, M.green, { size: [0.13, 0.1, 0.1] }), { at: [0.46, -0.1, 0.42] }), put(rock(7, () => matter(0xf0d090), { size: [0.16, 0.12, 0.13] }), { at: [-0.06, -0.18, 0.52] })))
  },
  FrostBread(p) {
    p.add(t.bread(), { turn: [24, -24, 6], size: 1.0, at: [0, -0.1, 0] })
    const ice = () => M.gem(0x7cd0ff)
    p.add(group(put(crystal(0.62, 0.11, ice), { at: [0.34, 0.16, 0.3], turn: [10, 0, -24] }), put(crystal(0.46, 0.09, ice, { seed: 2 }), { at: [0.52, 0.08, 0.3], turn: [10, 0, -50] }), put(crystal(0.5, 0.09, ice, { seed: 3 }), { at: [0.16, 0.22, 0.24], turn: [6, 0, 8] })))
    p.star('ice', [-0.4, 0.3, 0.9], 0.2)
  },

  FireRune: (p) => void token(p, 0),
  StoneRune: (p) => void token(p, 1),
  HolyRune: (p) => void token(p, 2),
  ArcaneRune: (p) => void token(p, 3),
}
