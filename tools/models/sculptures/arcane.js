/**
 * Arcane: a long open coat of violet with heavy tails, a collar taller than the ears, white
 * hair combed back by the wind, horns of silver on the shoulders, and splinters of the rune
 * that float behind them.
 */
import { hypot } from '../hero-body.js'
import { tress } from '../hero-head.js'
import { add, blend, clamp, egg, hex, melt, mix, mul, place, smooth, uniform, unit, worked } from '../sculpt.js'
import { bell, cloth, gathers, onShoulders, over, strip, swags, torn } from './drape.js'
import { LIGHT, brand, crystal, cut, edge, gem, piping, plumes } from './forge.js'
import { APART, BONES, boots, chest, dye, hands, head, longSleeves, ofSide, person, sash, slight, trousers, trunk } from './person.js'

const VIOLET = worked(hex(0x6a48b4), hex(0x33205e), hex(0xa27ee6), 18)
const violet = (p) => mix(hex(0x6a48b4), VIOLET(p), 0.5)
const SILVER = worked(hex(0xb4b0c8), hex(0x625c7e), hex(0xf0ecfa), 26)
const SILVERED = (wide) => ({ matter: 'metal', paint: SILVER, wide })
/** White hair in a violet light. */
const PALE = [hex(0x8f82b4), hex(0xd6cfe6), hex(0xfffaff)]

const FRONT = strip({ top: 1.0, low: 0.42, wide: 0.085, out: 0.19, away: 0.13 })

/** Cloth that stands around the head, open in front: its inside is of the colour of the side. */
function collar(s) {
  s.follow(['chest', 'neck'], () => {
    const field = (off, thick) => (x, y, z) => {
      const t = clamp((y - 1.4) / 0.36)
      const angle = Math.atan2(x, z + 0.02)
      const [a, b] = [0.105 + 0.12 * t ** 1.2, 0.1 + 0.105 * t ** 1.2]
      const r = hypot(x, z + 0.02)
      const far = hypot(x / a, (z + 0.02) / b)
      if (far < 0.2) return 0.06
      // It is highest at its two points, behind the ears.
      const high = 1.67 + 0.1 * Math.exp(-(((Math.abs(angle) - 1.75) / 0.5) ** 2)) - 0.03 * smooth(2.4, 3.1, Math.abs(angle))
      const by = Math.max(y - high, 1.4 - y, (0.62 + 0.5 * t - Math.abs(angle)) * r)
      return -melt(-(Math.abs((r - r / far) * 0.8 - off) - thick), -by, 0.008) * 0.8
    }
    const grid = uniform([-0.27, 1.38, -0.26], [0.27, 1.8, 0.19], 0.0064)
    s.sculpt('cloth', field(0.012, 0.0125), grid, violet)
    s.sculpt('team', field(-0.01, 0.0125), grid, ofSide(1))
  })
}

/** Leaves of the side with a rib of silver, and horns that rise from them. */
function shoulders(s) {
  s.sides((side, name) => s.follow([`shoulder.${name}`, `arm.${name}`], () => {
    const cloths = ofSide(0.95)
    plumes(s, side, [
      { from: 0.9, to: 2.0, count: 5, wide: 0.05, matter: 'team', paint: (p) => mul(cloths(p), 0.6) },
      { from: 0.5, to: 1.62, count: 5, wide: 0.055, lift: 0.02, matter: 'team', paint: (p) => mul(cloths(p), 0.85) },
      { from: 0.0, to: 1.2, count: 3, wide: 0.055, lift: 0.04, spread: 0.85, paint: (p) => SILVER(p, [0, 1, 0]) },
      { from: -0.6, to: 0.6, count: 2, wide: 0.05, lift: 0.05, spread: 0.7, matter: 'team', paint: cloths },
    ], { middle: [0.226, 1.392, -0.012] })
    const down = unit([side * 0.62, -0.78, 0])
    const out = unit([side * 0.78, 0.62, 0])
    const spot = (along, away) => add(add([side * 0.236, 1.42, -0.012], down, along), out, away)
    piping(s, 'metal', [spot(-0.02, 0.12), add(spot(0.0, 0.2), [0, 0.02, 0]), add(spot(-0.01, 0.27), [0, 0.09, -0.02])], (u) => 0.036 * (1 - u) ** 0.7 + 0.002, SILVER, { sides: 6, rows: 6 })
    gem(s, place(add(spot(0.0, 0.165), [0, 0, 0.055]), unit([side * 0.5, 0.6, 0.9])), 0.028, LIGHT.arcane, { setting: SILVER })
  }))
}

function splinters(s) {
  s.follow(['cape.1'], () => {
    for (const [x, y, z, size, lean] of [[0.36, 1.66, -0.28, 1, 0.25], [-0.38, 1.6, -0.26, 0.86, -0.3], [0.05, 1.84, -0.42, 0.78, 0.08], [-0.17, 1.3, -0.5, 0.62, -0.1], [0.24, 1.22, -0.48, 0.7, 0.18]]) {
      crystal(s, place([x, y, z], [0.3, 0, 1], [lean, 1, -0.1]), 0.044 * size, 0.17 * size, LIGHT.arcane, { sides: 5 })
    }
  })
}

/** Thick locks from the forehead back over the head, each on its own way: millimetres in the head, from the root to the tip. */
const COMBED = [
  // Behind the ears and on the nape.
  [30, [84, 40, -20], [104, 0, -62], [104, -44, -108], [122, -72, -150]],
  [30, [-84, 40, -20], [-106, 4, -60], [-106, -40, -112], [-120, -62, -158]],
  [34, [44, 90, -120], [58, 20, -150], [54, -50, -150], [74, -104, -182]],
  [34, [-44, 90, -120], [-58, 20, -150], [-54, -56, -152], [-66, -112, -186]],
  [36, [0, 100, -128], [4, 20, -162], [0, -60, -160], [8, -128, -192]],
  // The sides, from the temples to the nape.
  [28, [76, 82, 34], [104, 92, -20], [110, 70, -84], [128, 56, -142]],
  [28, [-76, 82, 34], [-104, 94, -18], [-112, 76, -82], [-134, 70, -134]],
  [31, [64, 112, 48], [96, 140, 0], [102, 128, -74], [116, 126, -146]],
  [31, [-64, 112, 48], [-98, 142, 2], [-104, 128, -72], [-122, 118, -148]],
  // The crown.
  [33, [36, 116, 66], [62, 176, 26], [70, 178, -58], [78, 176, -140]],
  [33, [-38, 116, 66], [-66, 172, 28], [-72, 172, -56], [-84, 158, -142]],
  [35, [-4, 118, 74], [-12, 192, 38], [-6, 202, -50], [-14, 196, -146]],
  // One has fallen on the forehead.
  [17, [14, 118, 76], [38, 146, 88], [62, 112, 86], [58, 70, 84]],
]
function hair(s) {
  s.follow(['head'], () => COMBED.forEach(([wide, ...points], i) => tress(s, points.map((p) => mul(p, 0.001)), wide * 0.001, {
    tones: PALE, rows: 16, thick: 0.62, root: 0.62, peak: 0.42, ridge: i % 2 ? 0.3 : -0.3, groove: 0.15,
  })))
}

/** The coat: open in front, with its lining turned out along the edges. */
function coat(s) {
  s.follow(['chest', 'spine'], () => {
    const over = blend(0.03, (x, y, z) => chest(x, y, z) - 0.018, egg([0, 1.1, 0.004], [0.2, 0.09, 0.15]))
    const by = (x, y, z) => Math.max(1.03 - y, y - 1.46, z > 0 ? 0.05 + 0.1 * smooth(1.1, 1.42, y) - Math.abs(x) : -1, Math.abs(x) - 0.19 - 0.2 * Math.max(0, y - 1.36))
    const grid = uniform([-0.24, 1.02, -0.19], [0.24, 1.49, 0.19], 0.0074)
    s.sculpt('cloth', cut(over, by, 0.01), grid, violet)
    s.sculpt('metal', edge(over, by, 0.018, 0.007), grid, SILVER)
  })
  // Wide enough for the legs, that are open while he is sculpted: it follows the hips more than them.
  const shape = (from, to, more) => bell({ top: 1.05, low: 0.2, wide: 0.52, deep: 0.46, round: 0.58, waist: [0.205, 0.158], from, to, open: [0.26, 0.26], ...more })
  const rags = torn([[0.16, 0.02, 0.05], [0.37, 0.025, 0.08], [0.66, 0.02, 0.06], [0.86, 0.02, 0.05]], 0.008)
  s.loose(() => {
    s.follow(BONES.legs, () => s.spend(1900, () => cloth(s, 'cloth', shape(0.9, Math.PI * 2 - 0.9), {
      rows: 15, columns: 88, tall: 0.9, wide: 1.9, high: 0.062, lift: gathers(12, { seed: 31, tight: 0.75 }), paint: violet, light: [1.1, 0.8, 0.02], hem: 0.013, torn: rags, border: SILVERED(0.035),
    })))
    // The two edges in front are turned out, and show the colour of the side.
    s.sides((side, name) => s.follow(['hips', `thigh.${name}`, `calf.${name}`], () => cloth(s, 'team', shape(side * 0.68, side * 1.08, { waist: [0.222, 0.176], wide: 0.565, deep: 0.505, open: [0.26, -0.26] }), {
      rows: 10, columns: 10, tall: 0.9, wide: 0.2, high: 0.018, lift: gathers(2, { seed: 5 + side, tight: 0.7 }), paint: ofSide(0.98), light: [1, 0.74], hem: 0.01, border: SILVERED(0.035),
    })))
  })
}

export const ARCANE = {
  stance: APART,
  shape: slight(0.5),
  rough: 2.8,
  sculpt(s) {
    trunk(s, dye(0x40306a))
    longSleeves(s, violet, { wide: 0.055, end: 0.94, hem: SILVER, hemMatter: 'metal' })
    hands(s, dye(0x4a3868))
    trousers(s, dye(0x4c3c70))
    boots(s, dye(0x54405e))
    coat(s)
    sash(s, ofSide(0.85), { matter: 'team', low: 0.975, high: 1.075, off: 0.034 })
    s.follow(['hips'], () => gem(s, place([0, 1.025, 0.19], [0, 0, 1]), 0.036, LIGHT.arcane, { setting: SILVER }))
    s.loose(() => s.follow(BONES.tabard, () => {
      cloth(s, 'team', FRONT, {
        rows: 9, columns: 14, tall: 0.6, wide: 0.19, high: 0.015, lift: gathers(3, { seed: 2, tight: 1, loose: 0.8 }), paint: ofSide(0.95), light: [1, 0.7], border: SILVERED(0.04),
      })
      brand(s, (x, y, z) => z - 0.016 - FRONT(0.5, (1.0 - y) / 0.58)[2], place([0, 0.7, 0.26], [0, 0.2, 1]), 'arcane', 0.085, LIGHT.arcane, { wide: 0.026 })
    }))
    // The mantle is pulled by the clasp at the neck.
    s.spend(1300, () => s.follow(['chest', 'shoulder.L', 'shoulder.R', 'arm.L', 'arm.R'], () => cloth(s, 'team', onShoulders({ top: 1.545, low: 1.27, wide: 0.275, deep: 0.205, point: 0.05, lie: 3.6 }), {
      around: true, rows: 14, columns: 72, tall: 0.36, high: 0.026, paint: ofSide(0.98), light: [1, 0.76], hem: 0.01, border: SILVERED(0.026), torn: torn([[0.4, 0.02, 0.03], [0.57, 0.02, 0.035], [0.8, 0.02, 0.03]]),
      lift: over(gathers(13, { seed: 17, around: true, tight: 0.1, loose: 1 }), swags([0.12, 0.42].map((from, i) => ({ at: 0.5 + (i ? 0.012 : -0.01), half: 0.15 + i * 0.015, from, deep: 0.2, wide: 0.13 }))),
        swags([0, 1].flatMap((at) => [0.12, 0.42].map((from) => ({ at, half: 0.16, from, deep: 0.2, wide: 0.13 }))))),
    })))
    collar(s)
    shoulders(s)
    s.spend(3000, () => {
      head(s, { skin: 0xe0aa92, eyes: 0xb070ff, soft: 0.3, hair: { style: 'short', tones: PALE } })
      hair(s)
    })
    splinters(s)
  },
}
export const arcane = () => person(ARCANE)
