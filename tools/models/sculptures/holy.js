/**
 * Holy: tall and still. Two robes of ivory one over the other, a mantle and a stole of the
 * side, wings of gold on the shoulders, and behind the head a sun that sheds light.
 */
import { hypot } from '../hero-body.js'
import { HEAD } from '../hero-pose.js'
import { hex, melt, mix, mul, outside, place, smooth, uniform, unit, worked } from '../sculpt.js'
import { bell, cloth, down, gathers, onShoulders, over, strip, swags } from './drape.js'
import { LIGHT, METAL, brand, gem, piping, plumes, shine } from './forge.js'
import { BONES, STRAIGHT, boots, dye, hands, head, longSleeves, ofSide, person, sash, trunk, woman } from './person.js'

const IVORY = worked(hex(0xf0e2c6), hex(0xa58a70), hex(0xfffaec), 16)
const robe = (p) => mix(hex(0xf0e2c6), IVORY(p), 0.5)
const GOLDEN = [hex(0x9a6428), hex(0xe2ac50), hex(0xffe6a0)]
/** The robe under the other is of raw wool. */
const wool = dye(0xd2b488, 0.4)
const FRONT = strip({ top: 1.02, low: 0.17, wide: 0.105, out: 0.205, away: 0.28, point: 0.06, bell: 0.75, round: 0.02 })
const GOLD = (wide) => ({ matter: 'metal', paint: METAL.gold, wide })

function robes(s) {
  // The one below is in two halves, that part on the knees of who rides.
  s.sides((side, name) => s.follow(['hips', `thigh.${name}`, `calf.${name}`], () => {
    cloth(s, 'cloth', bell({ top: 1.0, low: 0.05, wide: 0.335, deep: 0.3, from: -side * 0.1, to: side * 1.25 }), {
      rows: 9, columns: 26, tall: 0.95, wide: 0.42, high: 0.03, lift: gathers(4, { seed: 3 + side, tight: 0.5 }), paint: wool, light: [0.85, 0.75, 0.3], hem: 0.01, border: GOLD(0.035),
    })
  }))
  s.follow(BONES.legs, () => cloth(s, 'cloth', bell({ top: 1.03, low: 0.09, wide: 0.41, deep: 0.35, waist: [0.194, 0.15], from: 0.42, to: Math.PI * 2 - 0.42, open: [0.16, 0.16] }), {
    rows: 14, columns: 84, tall: 0.94, wide: 1.9, high: 0.05, lift: gathers(16, { seed: 21, tight: 0.65, loose: 1 }), paint: robe, light: [1, 0.84, 0.2], hem: 0.012, border: GOLD(0.05),
  }))
}

/** The sun behind the head: a ring of gold with rays, and a thin circle of light in it. */
function sun(s) {
  s.follow(['head'], () => {
    const at = place(outside(HEAD, [0, 0.085, -0.17]), unit([0, 0.28, 1]))
    const disc = (x, y, z) => {
      const angle = Math.atan2(x, y)
      const r = hypot(x, y)
      // Twelve rays, one long and one short; none below, where the neck is.
      const ray = Math.max(0, Math.cos(angle * 6)) ** 2.5 * (Math.cos(angle * 3) > 0 ? 0.085 : 0.045) * smooth(2.7, 2.2, Math.abs(angle))
      return -melt(-Math.max(r - 0.176 - ray, 0.137 - r) * 0.75, -(Math.abs(z) - 0.015 + 0.007 * smooth(0.18, 0.25, r)), 0.008)
    }
    s.sculpt('metal', disc, uniform([-0.28, -0.28, -0.026], [0.28, 0.28, 0.026], 0.0064), METAL.gold, at)
    const ring = (x, y, z) => hypot(hypot(x, y) - 0.128, z) - 0.0125
    s.sculpt('glow', ring, uniform([-0.15, -0.15, -0.024], [0.15, 0.15, 0.024], 0.0062), () => shine(LIGHT.holy, 0.72), at)
    // Two arms hold it from the shoulders of the collar.
    for (const side of [1, -1]) piping(s, 'metal', [[side * 0.05, 1.6, -0.1], [side * 0.08, 1.64, -0.15], outside(at, [side * 0.1, -0.1, 0])], 0.012, METAL.gold, { sides: 5 })
  })
}

export const HOLY = {
  stance: STRAIGHT,
  shape: woman(1),
  rough: 2.6,
  sculpt(s) {
    trunk(s, robe)
    longSleeves(s, robe, { wide: 0.062, end: 0.94, hem: METAL.gold, hemMatter: 'metal' })
    hands(s, 0xf2bc98, 'skin')
    boots(s, dye(0x8a5a30))
    s.loose(() => robes(s))
    sash(s, ofSide(0.6), { matter: 'team', low: 0.985, high: 1.085, off: 0.022 })
    s.follow(['hips', 'spine'], () => {
      for (const y of [0.99, 1.082]) piping(s, 'metal', Array.from({ length: 19 }, (_, i) => [Math.sin((i / 18) * Math.PI * 2) * 0.205, y, Math.cos((i / 18) * Math.PI * 2) * 0.166]), 0.0095, METAL.gold, { sides: 5, rows: 24 })
      gem(s, place([0, 1.036, 0.176], [0, 0, 1]), 0.034, LIGHT.holy, { setting: METAL.gold })
    })
    // The stole goes down in front to the feet.
    s.follow(BONES.tabard, () => {
      cloth(s, 'team', FRONT, { rows: 12, columns: 16, tall: 0.86, wide: 0.22, high: 0.014, lift: gathers(4, { seed: 6, tight: 1, loose: 0.7 }), paint: ofSide(0.98), light: [1, 0.76], border: GOLD(0.05) })
      for (const u of [0.02, 0.98]) piping(s, 'metal', [0, 0.25, 0.5, 0.75, 0.96].map((v) => { const [x, y, z] = FRONT(u, v); return [x, y, z + 0.006] }), 0.0105, METAL.gold, { sides: 4, rows: 9 })
      brand(s, (x, y, z) => z - 0.018 - FRONT(0.5, (1.02 - y) / 0.85)[2], place([0, 0.5, 0.33], [0, 0.2, 1]), 'holy', 0.082, LIGHT.holy, { wide: 0.026 })
    })
    s.follow(BONES.cape, () => cloth(s, 'team', down({ low: 0.1, wide: [0.19, 0.42], out: 0.065 }), {
      rows: 16, columns: 60, tall: 1.37, wide: 0.7, high: 0.036, lift: gathers(8, { seed: 15, tight: 0.9 }), paint: ofSide(0.92), light: [0.92, 0.68], hem: 0.011, border: GOLD(0.04), out: () => [0, 0, -1],
    }))
    // The mantle is pulled by the clasp: its folds hang from the two shoulders.
    s.spend(1500, () => s.follow(['chest', 'shoulder.L', 'shoulder.R', 'arm.L', 'arm.R'], () => cloth(s, 'team', onShoulders({ top: 1.55, low: 1.23, wide: 0.295, deep: 0.205, neck: 0.088, point: 0.07, lie: 4 }), {
      around: true, rows: 16, columns: 72, tall: 0.42, high: 0.027, paint: ofSide(1), light: [1, 0.78], hem: 0.01, border: GOLD(0.03),
      lift: over(gathers(12, { seed: 9, around: true, tight: 0, loose: 0.9 }), swags([0.05, 0.27, 0.5].map((from, i) => ({ at: 0.5 + (i % 2 ? 0.01 : -0.01), half: 0.16 + i * 0.012, from, deep: 0.2, wide: 0.115 }))),
        // Behind, the cape is over it.
        swags([0, 1].map((at) => ({ at, half: 0.16, from: 0.1, deep: 0.18, wide: 0.12, high: 0.4 })))),
    })))
    s.sides((side, name) => s.follow([`shoulder.${name}`, `arm.${name}`], () => plumes(s, side, [
      { from: 0.95, to: 2.02, count: 5, wide: 0.04, lift: 0.0, paint: (p) => mul(METAL.gold(p, [0, 0.4, 0]), 0.85) },
      { from: 0.6, to: 1.62, count: 5, wide: 0.043, lift: 0.02 },
      { from: 0.12, to: 1.16, count: 4, wide: 0.05, lift: 0.038, paint: (p) => mix(METAL.gold(p, [0, 1, 0]), hex(0xfff2c0), 0.25) },
      // The smallest go up to the neck.
      { from: -0.55, to: 0.72, count: 3, wide: 0.05, lift: 0.052, spread: 0.8 },
    ], { middle: [0.222, 1.392, -0.012] })))
    s.follow(['chest'], () => gem(s, place([0, 1.4, 0.2], [0, 0.3, 1]), 0.036, LIGHT.holy, { setting: METAL.gold, tall: 1.25 }))
    s.spend(3200, () => head(s, { skin: 0xf6c4a0, eyes: 0x4a9ae0, soft: 0.4, kind: 0.8, young: 1, hair: { style: 'long', tones: GOLDEN } }))
    // A band of gold on the hair.
    s.follow(['head'], () => {
      const crown = Array.from({ length: 13 }, (_, i) => {
        const a = ((i / 12) * 2 - 1) * 2.1
        return outside(HEAD, [Math.sin(a) * 0.1, 0.092 + 0.012 * Math.cos(a), -0.012 + Math.cos(a) * 0.116])
      })
      piping(s, 'metal', crown, 0.0095, METAL.gold, { sides: 5, rows: 16 })
      gem(s, place(outside(HEAD, [0, 0.106, 0.106]), [0, 0.25, 1]), 0.017, LIGHT.holy, { setting: METAL.gold, tall: 1.5 })
    })
    sun(s)
  },
}
export const holy = () => person(HOLY)
