/**
 * The people of the dungeons: tall, and more cloth than body. Each has over its head what
 * nobody else has: the blind keeper of the lighthouse a hat for the rain, the snuffer the bell
 * that puts out candles, and who has no face a hat with three points and a feather.
 */
import {
  C, Statue, add, blend, carve, clamp, dice, egg, hex, melt, mix, mul, place, seg, smooth, sub, unit, within,
} from '../sculpt.js'
import {
  TONES, board, bordered, both, bump, cord, done, drape, flip, grip, hand, held, hypot, joints, lathe, line, marked, meet, mould, plating,
  pleats, polygon, ragged, ramp, room, rusty, shaded, shining, stain, twin, wash,
} from './kin.js'

export const KEEPER = { shoulders: 0.28, thighs: 0.14, low: 0 }
export const SNUFFER = { shoulders: 0.2, thighs: 0.1, low: 0 }
export const FACELESS = { shoulders: 0.225, thighs: 0.1, low: -0.12 }

const NIGHT = hex(0x140e14)

// ---------------------------------------------------------------- what they share

/**
 * Two sleeves, `[how far along the arm, how thick]`. The cloth is bunched at the elbow and
 * over the wrist: turns that go round slanted, `high`.
 */
function sleeves(statue, bones, { widths, paint, high = 0.014, end, name = 'cloth.sleeve', step = 0.0148 }) {
  const thick = line(...widths)
  const start = widths[0][0]
  const at = place(bones.shoulder, sub(bones.wrist, bones.shoulder), [0, 0, 1])
  const last = end ?? widths.at(-1)[0]
  const turns = (x, y, z) => {
    const a = Math.atan2(x, y)
    // They cross the arm slanted, each other way round, and are deeper on one side of it.
    const s = Math.sin(z * 36 + 2.1 * Math.sin(a + 0.6) + 0.9 * Math.sin(a * 2 + z * 21))
    const deep = 0.55 + 0.45 * Math.sin(a * 1 + z * 17 + 1)
    const where = 0.3 + bump(z - 0.25, 0.09) + 0.75 * bump(z - last + 0.05, 0.07)
    return high * 1.5 * where * deep * (0.75 - 1.75 * Math.sqrt(Math.max(1 - s * s, 0) + 0.02)) * smooth(-0.02, 0.08, z)
  }
  const tube = (x, y, z) => {
    const r = hypot(x, y)
    const wall = (r - thick(z) - turns(x, y, z)) * 0.8
    // Hollow at its mouth.
    const mouth = Math.max(wall, z > last - 0.05 ? -(r - thick(z) + 0.02) : -1)
    return -melt(-mouth, -Math.max(z - last, start - z), 0.012)
  }
  const field = twin(within(at, tube))
  const far = add(bones.on(last), [0.1, -0.1, 0])
  const from = add(bones.shoulder, [start - 0.03, 0.12, 0])
  mould(statue, name, field, [[-far[0], far[1] - 0.02, -0.15], [far[0], from[1], 0.14]], step, (p, n) => {
    const d = sub([Math.abs(p[0]), p[1], p[2]], at.o)
    const here = [d[0] * at.x[0] + d[1] * at.x[1] + d[2] * at.x[2], d[0] * at.y[0] + d[1] * at.y[1] + d[2] * at.y[2], d[0] * at.z[0] + d[1] * at.z[1] + d[2] * at.z[2]]
    return shaded(paint(p, n), turns(...here), 22)
  })
}

/** Something round a forearm on both sides, from `from` to `to` metres after the shoulder. */
function cuffs(statue, bones, name, from, to, radius, paint, step = 0.0125, thick = 0.02) {
  const at = place(bones.on(from), sub(bones.wrist, bones.shoulder), [0, 0, 1])
  const long = to - from
  const tube = (x, y, z) => meet(0.01, () => (Math.abs(hypot(x, y) - radius(z / long) + thick / 2) - thick / 2) * 0.85, () => Math.abs(z - long / 2) - long / 2)(x, y, z)
  for (const side of [1, -1]) {
    const here = side > 0 ? at : { o: flip(at.o), x: flip(at.x), y: flip(at.y), z: flip(at.z) }
    const wide = Math.max(radius(0), radius(1)) + 0.02
    mould(statue, name, tube, [[-wide, -wide, -0.015], [wide, wide, long + 0.015]], step, paint, here)
  }
}

/** The hands: the right one closed, the left one too if `isJoined`. */
function hands(statue, bones, { big, paint, name = 'skin.hand', isJoined = false, claws = 0, nail, thick = 1, step = 0.0125 }) {
  for (const side of [-1, 1]) {
    const { flesh, nails } = hand({ big, isOpen: side > 0 && !isJoined, claws, thick })
    const at = grip(bones, side)
    const arm = seg([-0.2, 0, 0], [-0.08 * big, 0, 0.004], 0.032 * big, 0.034 * big)
    mould(statue, name, blend(0.02, flesh, arm), [[-0.16 * big, -0.085 * big, -0.075 * big], [0.115 * big, 0.115 * big, 0.065 * big]], step, paint, at)
    if (claws) for (const [a, b, r] of nails) mould(statue, 'bone.hand', seg(a, b, r, 0.003), room(r + 0.008, a, b), 0.0085, nail, at)
  }
}

/** Boots up to `top`: `wide` is how much larger than a leg. */
function boots(statue, { ankle, knee }, { top, wide = 1, paint, sole = C.sole, long = 0.27, cuff }) {
  const [x, , z] = ankle
  const turned = [x + 0.012, 0, 0.2]
  const up = (y) => [knee[0] + (x - knee[0]) * clamp((knee[1] - y) / (knee[1] - ankle[1])), y, knee[2] + (z - knee[2]) * clamp((knee[1] - y) / (knee[1] - ankle[1]))]
  const shaft = blend(0.03,
    seg(up(top), up(mixed(top, 0.13, 0.45)), 0.078 * wide, 0.066 * wide), seg(up(mixed(top, 0.13, 0.45)), up(0.13), 0.068 * wide, 0.058 * wide),
    egg([x, 0.08, z - 0.02], [0.062 * wide, 0.085, 0.075]),
    seg([x, 0.125, z + 0.02], [turned[0], 0.07, long - 0.1], 0.06 * wide, 0.052 * wide),
    egg([turned[0], 0.066, long - 0.09], [0.072 * wide, 0.058, 0.1]))
  // The leather sinks around the ankle.
  const folded = (a, b, c) => {
    const d = shaft(a, b, c)
    if (d > 0.05 || d < -0.05) return d
    const wave = Math.sin(b * 64 + 2.2 * Math.sin(Math.atan2(a - x, c - z) + 1))
    return d - 0.0075 * (1 - 2 * Math.sqrt(1 - wave * wave + 0.02)) * bump(b - 0.19, 0.09) - 0.007 * smooth(0.006, -0.002, Math.abs(b - 0.036) - 0.022)
  }
  const boot = meet(0.008, folded, (a, b) => 0.002 - b, (a, b) => b - top)
  mould(statue, 'leather.legs', twin(boot), [[-x - 0.13, -0.012, z - 0.13], [x + 0.13, top + 0.02, long + 0.03]], 0.0152, (p, n) =>
    mix(paint(p, n), sole, 0.85 * smooth(0.062, 0.05, p[1])))
  if (cuff) {
    const o = up(top)
    const roll = twin((a, b, c) => {
      const r = hypot(a - o[0], c - o[2])
      return meet(0.012, () => (Math.abs(r - (0.09 + 0.14 * (b - top + 0.09)) * wide) - 0.014) * 0.85, () => Math.abs(b - top + 0.045) - 0.05)(a, b, c)
    })
    mould(statue, 'leather.legs', roll, [[-o[0] - 0.14 * wide, top - 0.11, o[2] - 0.14 * wide], [o[0] + 0.14 * wide, top + 0.02, o[2] + 0.14 * wide]], 0.0142, cuff)
  }
}
const mixed = (a, b, t) => a + (b - a) * t

const angle = (p) => Math.atan2(p[0], p[2])

// ---------------------------------------------------------------- the keeper

/** Oilskin from the hat to the knees, a bandage on his eyes, and the anchor of a ship. */
export function keeper() {
  const statue = new Statue()
  const bones = joints(KEEPER)
  const oil = ramp(0x241812, 0x5c4220, 0x9a702c, 0xcfa046, 0xe8c878)
  const oilskin = wash(oil, { rough: 0.6, up: 0.2, middle: 0.46 })
  /** Where it has dragged on wet stones, it is black. */
  const wet = (c, y, from, to) => mix(c, hex(0x2a2220), 0.62 * smooth(from, to, y))

  boots(statue, bones, { top: 0.36, wide: 1.2, long: 0.31, paint: wash(ramp(0x1c1618, 0x3a2e2c, 0x5e4a40, 0x84695a), { rough: 0.6, up: 0.2 }), cuff: wash(ramp(0x2a2020, 0x5a463c, 0x8a6f5c)) })

  // The coat: heavy folds that open in front, and its hem doubled.
  const fold = pleats(14, 11, { high: 0.042, from: 0.98, to: 0.5, wander: 0.3, wide: 0.95 })
  const coat = drape({
    wide: line([0.28, 0.37], [0.5, 0.325], [0.74, 0.272], [0.86, 0.262], [1.05, 0.282], [1.2, 0.29], [1.3, 0.2], [1.38, 0.13]),
    deep: line([0.28, 0.33], [0.5, 0.29], [0.74, 0.232], [0.86, 0.226], [1.05, 0.232], [1.2, 0.215], [1.3, 0.17], [1.38, 0.13]),
    lean: line([0.3, 0.0], [0.9, 0.01], [1.15, 0.0], [1.35, -0.01]),
    fold: (a, y) => fold(a, y) + 0.012 * smooth(0.36, 0.345, y),
    low: ragged(5, 9, 0.285, 0.014), high: 1.4, thick: 0.042, open: 0.66, gap: (y) => 0.02 + 0.42 * smooth(0.8, 0.3, y), round: 0.015,
  })
  mould(statue, 'cloth.coat', coat, [[-0.46, 0.24, -0.42], [0.46, 1.43, 0.42]], 0.016, (p, n) => {
    const c = mul(oilskin(p, n), 0.68 + 7.5 * fold(angle(p), p[1]))
    const seam = smooth(0.011, 0.004, Math.abs(p[1] - 0.39))
    return wet(mix(c, NIGHT, 0.45 * seam), p[1], 0.55, 0.28)
  })
  // Trousers show where it opens.
  mould(statue, 'cloth.legs', twin(seg([0.115, 0.7, 0.01], [0.165, 0.38, 0.012], 0.088, 0.088)), [[-0.28, 0.27, -0.13], [0.28, 0.89, 0.14]], 0.019, wash(ramp(0x17141c, 0x2e2a38, 0x4a4454)))
  sleeves(statue, bones, { widths: [[-0.04, 0.085], [0.04, 0.118], [0.22, 0.106], [0.36, 0.1], [0.47, 0.112]], paint: oilskin, high: 0.018 })
  // A short cape over the shoulders, for the storms, in three heavy scallops.
  const storm = pleats(23, 9, { high: 0.04, from: 1.36, to: 1.12, wide: 1 })
  const cape = drape({
    wide: line([0.96, 0.47], [1.12, 0.46], [1.25, 0.425], [1.33, 0.335], [1.385, 0.22], [1.42, 0.14]), deep: line([0.96, 0.31], [1.12, 0.295], [1.25, 0.255], [1.36, 0.19], [1.42, 0.14]),
    lean: line([1, -0.02], [1.4, 0]), fold: storm, low: (a) => 1.0 + 0.03 * Math.cos(a * 2) + 0.018 * Math.sin(a * 5 + 1), high: 1.43, thick: 0.03, open: 1.22, gap: (y) => 0.015 + 0.3 * smooth(1.3, 1.0, y), round: 0.014,
  })
  mould(statue, 'cloth.cowl', cape, [[-0.54, 0.92, -0.38], [0.54, 1.46, 0.36]], 0.0168, (p, n) => {
    const hem = smooth(0.012, 0.004, Math.abs(p[1] - 1.055 - 0.03 * Math.cos(angle(p) * 2)))
    return mix(mul(oilskin(p, n), 0.72 + 7 * storm(angle(p), p[1])), NIGHT, 0.4 * hem)
  })
  const collar = drape({ wide: line([1.34, 0.15], [1.46, 0.2]), deep: line([1.34, 0.15], [1.46, 0.195]), low: 1.34, high: 1.47, thick: 0.03, gap: () => 0.35, round: 0.014 })
  mould(statue, 'cloth.cowl', collar, [[-0.24, 1.31, -0.24], [0.24, 1.5, 0.24]], 0.0155, oilskin)

  // A belt as wide as a hand, its buckle, the keys of all the doors and a rope.
  const waist = { wide: line([0.77, 0.292], [0.88, 0.282]), deep: line([0.77, 0.254], [0.88, 0.244]) }
  mould(statue, 'leather.belt', drape({ ...waist, low: 0.785, high: 0.878, thick: 0.03, round: 0.012 }), [[-0.32, 0.76, -0.29], [0.32, 0.9, 0.29]], 0.0152, wash(TONES.dark, { up: 0.2 }))
  const buckle = place([0, 0.832, 0.262], [0, 0, 1])
  mould(statue, 'metal.belt', carve(0.005, meet(0.01, (x, y, z) => Math.max(Math.abs(x) - 0.066, Math.abs(y) - 0.058), (x, y, z) => Math.abs(z) - 0.016), (x, y) => Math.max(Math.abs(x) - 0.036, Math.abs(y) - 0.03)), [[-0.08, -0.07, -0.03], [0.08, 0.07, 0.03]], 0.0118, wash(TONES.bronze, { up: 0.3 }), buckle)
  const key = place([-0.24, 0.79, 0.17], [-0.5, 0.1, 0.85])
  const hoop = (x, y, z) => hypot(hypot(x, y + 0.06) - 0.058, z) - 0.0095
  const teeth = (a, long) => {
    const [s, c] = [Math.sin(a), -Math.cos(a)]
    const at = (t) => [s * t, -0.06 + c * t, 0.012]
    return blend(0.006, seg(at(0.07), at(0.07 + long), 0.0115), seg(at(0.05 + long), add(at(0.05 + long), [c * 0.034, -s * 0.034, 0]), 0.0105))
  }
  mould(statue, 'metal.belt', blend(0.004, hoop, teeth(-0.35, 0.13), teeth(0.1, 0.16), teeth(0.6, 0.12)), [[-0.13, -0.31, -0.02], [0.14, 0.02, 0.032]], 0.0112, rusty(0.3), key)

  // The last light he has, on the side where he does not see it.
  const lamp = place([0.405, 0.64, 0.13], [0.5, 0, 0.85], [-0.12, 1, 0])
  const cage = blend(0.006,
    lathe(line([-0.15, 0.102], [-0.118, 0.106], [-0.1, 0.086]), -0.15, -0.1), lathe(line([0.08, 0.108], [0.105, 0.112], [0.175, 0.036]), 0.08, 0.175),
    (x, y, z) => hypot(hypot(x, y - 0.2) - 0.038, z) - 0.0115,
    ...[0, 1, 2, 3].map((i) => { const a = (i + 0.5) * Math.PI / 2; return seg([Math.cos(a) * 0.09, -0.12, Math.sin(a) * 0.09], [Math.cos(a) * 0.092, 0.09, Math.sin(a) * 0.092], 0.0125) }))
  mould(statue, 'gilt.belt', cage, [[-0.13, -0.17, -0.13], [0.13, 0.265, 0.13]], 0.0132, wash(TONES.bronze, { middle: 0.4, up: 0.3 }), lamp)
  mould(statue, 'gilt.belt', cord([[0.26, 0.84, 0.09, 0.02], [0.34, 0.9, 0.115, 0.018], [0.405, 0.9, 0.13, 0.016], [0.425, 0.87, 0.13, 0.013]]), [[0.22, 0.79, 0.05], [0.46, 0.94, 0.17]], 0.0125, wash(TONES.bronze, { middle: 0.4, up: 0.3 }))
  mould(statue, 'glow.belt', lathe(line([-0.11, 0.076], [-0.02, 0.084], [0.085, 0.068]), -0.11, 0.085), [[-0.1, -0.13, -0.1], [0.1, 0.105, 0.1]], 0.0165, (p) => mix(hex(0xe8700c), hex(0xffe08a), smooth(0.09, 0.0, Math.abs(p[1] + 0.02))), lamp)

  hands(statue, bones, { big: 1.36, isJoined: true, name: 'leather.hand', step: 0.0142, paint: wash(ramp(0x2a1a16, 0x5a3a2a, 0x8e6446, 0xb58a62), { rough: 0.6, up: 0.22 }) })
  cuffs(statue, bones, 'leather.forearm', 0.415, 0.515, line([0, 0.118], [1, 0.1]), wash(TONES.leather, { up: 0.2 }), 0.0142, 0.024)

  // His head: bent, all nose and beard, and he turns an ear to who comes.
  const head = place([0, 1.545, 0.075], [0, -0.03, 1])
  const skin = ramp(0x4a2a24, 0x94593f, 0xc88a64, 0xe8b88c)
  const nose = cord([[0, 0.055, 0.125, 0.026], [0, 0.015, 0.172, 0.032], [0, -0.028, 0.196, 0.04], [0, -0.046, 0.178, 0.026]])
  const face = marked(blend(0.024, egg([0, 0.03, -0.02], [0.14, 0.17, 0.155]), twin(egg([0.082, -0.03, 0.085], [0.046, 0.034, 0.045])), nose, twin(egg([0.03, -0.036, 0.16], [0.022, 0.02, 0.026]))), [
    ...both((k) => [[k * 0.045, -0.01, 0.15], [k * 0.09, -0.012, 0.125]]).map((p) => [p, 0.014, -0.01]),
    ...both((k) => [[k * 0.05, -0.03, 0.15], [k * 0.085, -0.07, 0.11]]).map((p) => [p, 0.016, -0.012]),
  ])
  mould(statue, 'skin.head', face, [[-0.17, -0.12, -0.2], [0.17, 0.22, 0.25]], 0.0125, (p, n) => mix(shaded(skin(0.55 + 0.16 * n[1] + 0.35 * stain(p, 14)), face.relief(...p), 40), hex(0xa04a34), 0.6 * smooth(0.15, 0.2, p[2])), head)
  for (const k of [1, -1]) mould(statue, 'skin.head', carve(0.008, egg([k * 0.148, 0.0, -0.01], [0.022, 0.046, 0.034]), egg([k * 0.168, 0.004, 0.002], [0.014, 0.026, 0.017])), room(0.056, [k * 0.148, 0, -0.01]), 0.0125, wash(skin), head)
  // Turns of linen on the eyes, stained where they were, with a knot and two ends behind.
  const linen = wash(ramp(0x6e5e52, 0xb0a08c, 0xdcd0ba, 0xf4ecda), { rough: 0.5, up: 0.15, middle: 0.56 })
  const winds = (x, y, z) => {
    const h = y - 0.066 - 0.1 * x * (y > 0.07 ? 1 : -0.7)
    const turns = 0.007 * Math.abs(Math.sin(h * 62 + 0.8)) ** 0.6
    return meet(0.008, () => (egg([0, 0.05, -0.02], [0.158, 0.2, 0.176])(x, y, z) - turns) * 0.9, () => Math.abs(h) - 0.046)(x, y, z)
  }
  mould(statue, 'cloth.head', blend(0.01, winds, egg([0.02, 0.06, -0.2], [0.04, 0.032, 0.03])), [[-0.19, 0.0, -0.25], [0.19, 0.14, 0.18]], 0.0122, (p, n) => mix(linen(p, n), hex(0x7a2a1c), 0.72 * bump(hypot(Math.abs(p[0]) - 0.062, (p[1] - 0.056 + 0.4 * Math.max(0, 0.056 - p[1])) * 0.9), 0.026) * smooth(0.05, 0.1, p[2])), head)
  for (const [x, long, lean] of [[0.05, 0.27, 0.05], [-0.005, 0.2, -0.05]]) {
    mould(statue, 'cloth.head', within(place([x, 0.06, -0.21], [0.2, 0.25, -1]), (a, b, c) => board([[-0.022, 0.02], [0.022, 0.02], [0.04 + lean, -long], [lean, -long * 0.86], [-0.034 + lean, -long * 1.02]], 0.012, 0.008)(a, b, c + 0.018 * Math.sin(b * 26))), [[x - 0.14, -0.25, -0.34], [x + 0.14, 0.1, -0.12]], 0.0135, linen, head)
  }
  beard(statue, head)
  hat(statue, oilskin)
  anchor(statue, bones)
  return done(statue, 'keeper')
}

/** A flood of grey hair from the ears to the belt, in locks that lie one on the other. */
function beard(statue, at) {
  const mass = blend(0.05,
    cord([[0, -0.075, 0.09, 0.105], [0, -0.17, 0.14, 0.115], [0, -0.3, 0.165, 0.088], [0.02, -0.42, 0.15, 0.03]]),
    twin(seg([0.135, 0.0, 0.01], [0.085, -0.12, 0.08], 0.04, 0.075)),
    twin(cord([[0.012, -0.058, 0.2, 0.024], [0.07, -0.085, 0.185, 0.034], [0.125, -0.15, 0.15, 0.026], [0.15, -0.2, 0.15, 0.005]])))
  const random = dice(41)
  const locks = both((k) => [0, 1, 2, 3].map((i) => {
    const x = k * (0.022 + i * 0.036)
    return [[[x, -0.1 + i * 0.012, 0.21 - i * 0.022], [x * 1.25 + random(-0.012, 0.012), -0.2, 0.25 - i * 0.03], [x * 0.75, -0.3 - random(0, 0.05), 0.24 - i * 0.03]], 0.024, i % 2 ? -0.02 : 0.018]
  })).flat()
  const hair = marked(mass, [...locks, [[[0, -0.12, 0.23], [0.01, -0.25, 0.26], [0.02, -0.4, 0.19]], 0.02, -0.018]])
  const grey = ramp(0x4a4650, 0x8a8690, 0xc4bfc0, 0xf0eae0)
  mould(statue, 'hair.beard', hair, [[-0.2, -0.47, -0.06], [0.2, 0.06, 0.3]], 0.0128, (p, n) =>
    shaded(grey(0.5 + 0.18 * n[1] + 0.16 * n[2] + 0.4 * stain([p[0] * 3, p[1] * 0.6, p[2] * 3], 10)), hair.relief(...p), 24), at)
}

/** The hat of who goes in the rain: a dome of wedges, its brim long on the neck and turned up in front. */
function hat(statue, paint) {
  const o = place([0, 1.665, 0.02], [0.06, 0.34, 1], [0.04, 1, -0.32])
  const crown = (x, y, z) => {
    const a = Math.atan2(x, z)
    const seam = 0.012 * Math.abs(Math.cos(a * 3)) ** 0.5 - 0.012
    return egg([0, 0.0, -0.01], [0.188, 0.165, 0.2])(x, y, z) - seam
  }
  const brim = (x, y, z) => {
    const a = Math.atan2(x, z)
    const r = hypot(x, z)
    const reach = 0.285 + 0.085 * smooth(0.3, -1, Math.cos(a)) + 0.01 * Math.sin(a * 5)
    const t = clamp((r - 0.17) / (reach - 0.17), 0, 1.3)
    // Down at the sides and behind, up over the eyes.
    const sag = -0.02 - t * t * (0.075 - 0.13 * smooth(0.45, 1, Math.cos(a)) + 0.02 * Math.sin(a * 3 + 1))
    return meet(0.01, () => (Math.abs(y - sag) - 0.0135 - 0.007 * smooth(0.9, 0.98, t)) * 0.8, () => (r - reach) * 0.8, () => 0.12 - r)(x, y, z)
  }
  const field = blend(0.016, meet(0.01, crown, (x, y) => -0.03 - y), brim)
  mould(statue, 'cloth.head', field, [[-0.33, -0.16, -0.41], [0.33, 0.19, 0.34]], 0.0142, (p, n) => {
    const a = Math.atan2(p[0], p[2])
    const seam = smooth(0.12, 0.04, Math.abs(Math.cos(a * 3))) * smooth(-0.02, 0.02, p[1]) * smooth(0.19, 0.1, p[1])
    const c = mix(paint(p, n), NIGHT, 0.45 * seam)
    return n[1] < -0.2 ? mul(c, 0.45) : c
  }, o)
}

/** Taken from a wreck: rust, a stock of black oak, and a chain that went with it. */
function anchor(statue, bones) {
  const at = held(bones)
  const iron = rusty(0.42)
  const shank = blend(0.02, seg([0, -0.74, 0], [0, 1.2, 0], 0.036, 0.052), egg([0, -0.74, 0], [0.054, 0.046, 0.05]))
  // Its arms open to the two sides of who holds it, so that from the front one sees an anchor.
  const sides = (field) => (x, y, z) => field(x, y, Math.abs(z))
  const arms = sides(cord([[0, 1.32, 0, 0.088], [0, 1.27, 0.18, 0.08], [0, 1.14, 0.34, 0.064], [0, 0.98, 0.44, 0.048]]))
  // The flukes: the heads of two arrows, with a ridge in the middle.
  const fluke = sides(within(place([0, 0.96, 0.45], [1, 0, 0], [0, 0.84, -0.46]), (x, y, z) => {
    const flat = polygon([[0, -0.2], [0.135, 0.075], [0.05, 0.045], [0, 0.1], [-0.05, 0.045], [-0.135, 0.075]])(x, y)
    return meet(0.012, () => flat, () => Math.abs(z) - 0.042 + 0.2 * Math.abs(x))(x, y, z)
  }))
  const crown = blend(0.03, egg([0, 1.36, 0], [0.085, 0.07, 0.1]), seg([0, 1.36, 0], [0, 1.45, 0], 0.06, 0.012))
  mould(statue, 'gilt.weapon', blend(0.028, shank, arms, crown, fluke), [[-0.13, -0.81, -0.66], [0.13, 1.5, 0.66]], 0.0182, iron, at)
  const ring = (x, y, z) => hypot(hypot(x, y + 0.86) - 0.082, z) - 0.02
  mould(statue, 'metal.weapon', ring, [[-0.12, -0.98, -0.035], [0.12, -0.74, 0.035]], 0.0135, iron, at)
  const stock = blend(0.02, seg([-0.29, 0.52, -0.09], [0.29, 0.52, 0.09], 0.046, 0.046), egg([0, 0.52, 0], [0.1, 0.078, 0.08]))
  mould(statue, 'wood.weapon', stock, [[-0.36, 0.42, -0.16], [0.36, 0.62, 0.16]], 0.0155, wash(TONES.wood, { middle: 0.36, rough: 0.8 }), at)
  for (const k of [-1, 1]) {
    const o = [k * 0.21, 0.52, k * 0.065]
    const hoop = within(place(o, [0.95, 0, 0.3]), (x, y, z) => meet(0.008, () => hypot(x, y) - 0.059, () => Math.abs(z) - 0.026)(x, y, z))
    mould(statue, 'metal.weapon', hoop, room(0.076, o), 0.0142, iron, at)
  }
  // Links around the shank, and three that hang.
  const chain = Array.from({ length: 11 }, (_, i) => {
    const a = i * 1.25
    const y = 0.72 + i * 0.034
    const o = i < 9 ? [Math.cos(a) * 0.062, y, Math.sin(a) * 0.062] : [0.09, 0.7 - (i - 9) * 0.07, 0.05]
    return within(place(o, i < 9 ? [Math.cos(a), 0, Math.sin(a)] : [i % 2, 0, 1 - (i % 2)], [0, 1, 0]), (x, b, z) => hypot(hypot(x / 1.4, b) - 0.024, z) - 0.0115)
  })
  mould(statue, 'metal.weapon', (x, y, z) => chain.reduce((d, one) => Math.min(d, one(x, y, z)), 1), [[-0.12, 0.56, -0.12], [0.14, 1.12, 0.12]], 0.0135, wash(TONES.iron, { up: 0.3, middle: 0.4 }), at)
}

// ---------------------------------------------------------------- the snuffer

/** Thin, in rags, under a bell as large as itself: only two eyes come out of it. */
export function snuffer() {
  const statue = new Statue()
  const bones = joints(SNUFFER)
  const rag = ramp(0x120d1a, 0x2c2140, 0x4c3a66, 0x776090, 0xa08cae)
  const cloth = wash(rag, { rough: 0.6, up: 0.16 })
  const bronze = wash(TONES.bronze, { rough: 0.55, up: 0.28, middle: 0.44 })

  // Feet wrapped in the same rags: it makes no noise.
  boots(statue, bones, { top: 0.52, wide: 0.86, long: 0.27, paint: wash(ramp(0x1a141c, 0x3a2f3c, 0x625262, 0x8c7a80), { rough: 0.8, up: 0.2 }), sole: hex(0x241c22) })
  const fold = pleats(61, 13, { high: 0.05, from: 1.2, to: 0.6, wander: 0.45, wide: 0.95 })
  const robe = drape({
    wide: line([0.16, 0.29], [0.45, 0.24], [0.8, 0.172], [0.95, 0.163], [1.12, 0.19], [1.26, 0.17], [1.36, 0.09]),
    deep: line([0.16, 0.27], [0.45, 0.22], [0.8, 0.152], [0.95, 0.142], [1.12, 0.16], [1.26, 0.15], [1.36, 0.09]),
    lean: line([0.3, -0.01], [0.95, 0.0], [1.15, -0.025], [1.35, -0.01]), fold, low: ragged(17, 9, 0.29, 0.12), high: 1.38, thick: 0.03, open: 0.7,
  })
  mould(statue, 'cloth.robe', robe, [[-0.4, 0.13, -0.38], [0.4, 1.41, 0.36]], 0.0162, (p, n) => {
    const c = mul(cloth(p, n), 0.62 + 7.5 * fold(angle(p), p[1]))
    return mix(c, hex(0x6a5a50), 0.45 * smooth(0.45, 0.16, p[1]))
  })
  // Over it a shawl in long strips, that fly when it runs.
  const strips = pleats(77, 10, { high: 0.036, from: 1.34, to: 1.05, wide: 1 })
  const shawl = drape({
    wide: line([0.8, 0.31], [1.0, 0.3], [1.18, 0.27], [1.3, 0.175], [1.4, 0.13]), deep: line([0.8, 0.27], [1.0, 0.25], [1.18, 0.22], [1.3, 0.165], [1.4, 0.13]),
    lean: line([0.9, -0.03], [1.35, -0.01]), fold: strips, low: ragged(29, 10, 0.98, 0.1), high: 1.42, thick: 0.024, open: 1.18,
  })
  mould(statue, 'cloth.cowl', shawl, [[-0.37, 0.82, -0.34], [0.37, 1.45, 0.3]], 0.0152, (p, n) => mul(mix(cloth(p, n), rag(0.72), 0.2), 0.6 + 9 * strips(angle(p), p[1])))
  const scarf = (x, y, z) => hypot(hypot(x, z * 1.05) - 0.135, (y - 1.385) * 0.85) - 0.052 - 0.009 * Math.sin(Math.atan2(x, z) * 5 + y * 40)
  mould(statue, 'cloth.cowl', scarf, [[-0.22, 1.3, -0.21], [0.22, 1.47, 0.21]], 0.0148, (p, n) => mul(cloth(p, n), 0.8))
  // Its girdle is a rope, with wicks and stubs of candle hung on it.
  const rope = drape({ wide: () => 0.2, deep: () => 0.18, low: 0.88, high: 0.922, thick: 0.03, round: 0.018, fold: (a, y) => 0.007 * Math.sin(a * 17 + y * 60) })
  mould(statue, 'leather.belt', rope, [[-0.23, 0.865, -0.21], [0.23, 0.94, 0.21]], 0.0128, wash(ramp(0x3a2a1c, 0x7c6040, 0xb8986a), { up: 0.2 }))

  sleeves(statue, bones, { widths: [[-0.06, 0.07], [0.05, 0.075], [0.24, 0.06], [0.33, 0.062], [0.42, 0.088]], paint: cloth, high: 0.012, step: 0.0138 })
  // Bandages under the sleeves, then fingers too long.
  const grey = ramp(0x2e2832, 0x685e68, 0x9d929a, 0xcdc4c4)
  const wound = (x, y, z) => hypot(y, z) - 0.036 - 0.006 * Math.abs(Math.sin(x * 70 + Math.atan2(y, z))) ** 0.6
  for (const side of [1, -1]) {
    mould(statue, 'cloth.forearm', (x, y, z) => meet(0.008, wound, (a) => Math.abs(a + 0.16) - 0.085)(x, y, z), [[-0.26, -0.055, -0.055], [-0.065, 0.055, 0.055]], 0.0118, wash(ramp(0x4a4248, 0x8a7e7c, 0xbfb2a4), { up: 0.2, rough: 0.7 }), grip(bones, side))
  }
  hands(statue, bones, { big: 1.18, claws: 0.055, thick: 0.86, paint: wash(grey, { rough: 0.5, up: 0.24 }), nail: wash(ramp(0x1c1618, 0x4a4044)), step: 0.0122 })

  // Under the bell there is only dark, and who looks from it.
  const head = place([0, 1.53, 0.055], [0, -0.05, 1])
  const dark = blend(0.04, egg([0, 0.02, 0], [0.15, 0.17, 0.155]), egg([0, -0.1, 0.05], [0.09, 0.07, 0.08]))
  mould(statue, 'cloth.head', dark, [[-0.17, -0.19, -0.18], [0.17, 0.21, 0.18]], 0.0165, () => hex(0x0e0912), head)
  for (const k of [1, -1]) {
    const o = [k * 0.062, -0.012, 0.144]
    mould(statue, 'glow.head', within(place(o, [k * 0.36, -0.02, 1], [k * -0.42, 1, 0]), egg([0, 0, 0], [0.043, 0.029, 0.018])), room(0.054, o), 0.0098, (p) => mix(hex(0xe87a10), hex(0xfff2a8), smooth(0.03, 0.008, hypot(p[0] - o[0], p[1] - o[1]))), head)
  }
  bell(statue, bronze)
  // Two candles that it has put out, on its shoulders, in their own wax.
  for (const [x, z, tall, lean] of [[0.2, -0.05, 0.11, 0.05], [0.245, 0.03, 0.06, 0.02], [-0.215, -0.03, 0.085, -0.04]]) candle(statue, [x, 1.225, z], tall, lean)
  pole(statue, bones, bronze)
  return done(statue, 'snuffer')
}

/** The bell on its head: beaten bronze, dented, black with soot below, with a ring to lift it. */
function bell(statue, bronze) {
  // Pushed back on its nape, or nobody would see its eyes.
  const at = place([0, 1.655, 0.0], [0.05, 0.36, 1], [0.05, 1, -0.36])
  const profile = line([-0.1, 0.335], [-0.07, 0.325], [0.0, 0.262], [0.12, 0.205], [0.3, 0.142], [0.46, 0.085], [0.56, 0.06], [0.6, 0.058])
  const dents = [[0.6, 0.12, 0.08], [2.4, 0.26, 0.07], [4.3, 0.02, 0.1], [5.4, 0.36, 0.06]]
  const beaten = (a, y) => {
    let d = 0.004 * Math.sin(a * 9 + Math.sin(y * 24) * 2) * Math.sin(y * 46)
    for (const [turn, high, wide] of dents) {
      const off = Math.atan2(Math.sin(a - turn), Math.cos(a - turn)) * 0.2
      d -= 0.026 * bump(hypot(off, y - high), wide)
    }
    // Raised bands, and a lip.
    return d + 0.016 * smooth(0.02, 0.012, Math.abs(y + 0.082)) + 0.011 * smooth(0.019, 0.012, Math.abs(y - 0.1)) + 0.011 * smooth(0.016, 0.01, Math.abs(y - 0.41))
  }
  // Seven slits, as in a lantern: the flames it has taken are kept in there.
  const slits = Array.from({ length: 7 }, (_, i) => {
    const a = (i / 7) * Math.PI * 2 + 0.2
    return seg([Math.sin(a) * 0.168, 0.2, Math.cos(a) * 0.168], [Math.sin(a) * 0.128, 0.335, Math.cos(a) * 0.128], 0.038, 0.017)
  })
  const cone = carve(0.01, lathe(profile, -0.1, 0.6, { thick: 0.042, dent: beaten, round: 0.01 }), (x, y, z) => (y < 0.12 || y > 0.4 ? 1 : slits.reduce((d, slit) => Math.min(d, slit(x, y, z)), 1)))
  mould(statue, 'glow.head', lathe((y) => profile(y) - 0.018, 0.15, 0.37), [[-0.2, 0.13, -0.2], [0.2, 0.39, 0.2]], 0.02, (p) => mix(hex(0xffc04a), hex(0xe2560c), smooth(0.18, 0.34, p[1])), at)
  mould(statue, 'gilt.head', cone, [[-0.38, -0.13, -0.38], [0.38, 0.63, 0.38]], 0.0165, (p, n) => {
    const [x, y, z] = p
    const outward = x * n[0] + z * n[2] + 0.02 * n[1] > 0
    if (!outward) return hex(0x1a1212)
    const c = bronze(p, n)
    const green = smooth(0.08, 0.3, stain([z, y * 0.5, x], 12)) * smooth(0.5, 0.0, y)
    const soot = smooth(0.06, -0.1, y + 0.12 * stain(p, 13))
    return mix(mix(c, hex(0x4c7a6a), 0.45 * green), hex(0x241816), 0.62 * soot)
  }, at)
  const top = blend(0.012, lathe(line([0.57, 0.07], [0.6, 0.074], [0.64, 0.045], [0.67, 0.03]), 0.57, 0.67), (x, y, z) => hypot(hypot(x, y - 0.735) - 0.062, z) - 0.019)
  mould(statue, 'metal.head', top, [[-0.1, 0.55, -0.09], [0.1, 0.83, 0.09]], 0.0132, bronze, at)
  const random = dice(3)
  for (let i = 0; i < 6; i++) {
    const a = (i / 6) * Math.PI * 2 + random(-0.1, 0.1)
    const o = [Math.sin(a) * 0.225, 0.1, Math.cos(a) * 0.225]
    mould(statue, 'metal.head', egg(o, [0.019, 0.019, 0.019]), room(0.026, o), 0.0122, bronze, at)
  }
}

function candle(statue, [x, y, z], tall, lean) {
  const wax = ramp(0x8a7058, 0xcdb894, 0xf0e4c6)
  const stub = blend(0.02, seg([x, y, z], [x + lean, y + tall, z], 0.036, 0.029), egg([x, y - 0.005, z], [0.062, 0.02, 0.058]),
    seg([x + 0.03, y + tall * 0.6, z + 0.02], [x + 0.045, y - 0.03, z + 0.035], 0.01, 0.015), seg([x - 0.03, y + tall * 0.5, z + 0.02], [x - 0.04, y - 0.045, z + 0.03], 0.01, 0.014))
  mould(statue, 'bone.cowl', stub, [[x - 0.09, y - 0.08, z - 0.08], [x + 0.09, y + tall + 0.045, z + 0.08]], 0.0125, wash(wax, { up: 0.25, middle: 0.6 }))
  const tip = [x + lean, y + tall + 0.055, z]
  mould(statue, 'glow.cowl', seg(add(tip, [0, -0.034, 0]), tip, 0.009, 0.0105), room(0.03, add(tip, [0, -0.018, 0])), 0.0088, (p) => mix(NIGHT, hex(0xff6a1c), smooth(tip[1] - 0.012, tip[1], p[1])))
}

/** The pole: at its end a small bell that opens to the front, and comes down on the flames. */
function pole(statue, bones, bronze) {
  const at = held(bones)
  const stick = cord([[0.01, -0.92, 0, 0.026], [-0.012, -0.4, 0.008, 0.031], [0.01, 0.1, 0, 0.03], [-0.008, 0.6, -0.008, 0.032], [0.0, 1.08, 0, 0.034]], { steps: 22, rough: (u) => 0.004 * Math.sin(u * 70) * Math.sin(u * 13) })
  mould(statue, 'wood.weapon', stick, [[-0.06, -0.97, -0.06], [0.06, 1.13, 0.06]], 0.0142, wash(TONES.wood, { middle: 0.4, rough: 0.8 }), at)
  const neck = cord([[0, 1.02, 0, 0.044], [0.0, 1.2, 0, 0.036], [0.06, 1.37, 0, 0.032], [0.2, 1.42, 0, 0.032], [0.32, 1.38, 0, 0.034]])
  // A hook on its back, to bring down lamps.
  const hook = cord([[-0.01, 1.18, 0, 0.03], [-0.13, 1.26, 0, 0.026], [-0.2, 1.38, 0, 0.022], [-0.16, 1.5, 0, 0.006]])
  mould(statue, 'metal.weapon', blend(0.02, neck, hook, lathe(() => 0.045, 0.98, 1.05)), [[-0.25, 0.95, -0.065], [0.38, 1.54, 0.065]], 0.0145, bronze, at)
  const mouth = { o: outsideOf(at, [0.33, 1.38, 0]), x: at.z, y: along(at, [0.93, -0.36, 0]), z: along(at, [0.36, 0.93, 0]) }
  const horn = lathe(line([-0.03, 0.05], [0.08, 0.075], [0.22, 0.135], [0.34, 0.2], [0.37, 0.215]), -0.03, 0.37, { thick: 0.04, dent: (a, y) => 0.012 * smooth(0.018, 0.01, Math.abs(y - 0.35)) + 0.009 * smooth(0.014, 0.008, Math.abs(y - 0.1)) + 0.004 * Math.sin(a * 7 + y * 30) })
  mould(statue, 'gilt.weapon', horn,[[-0.25, -0.06, -0.25], [0.25, 0.4, 0.25]], 0.0158, (p, n) => (p[0] * n[0] + p[2] * n[2] < 0 ? hex(0x1c1214) : bronze(p, n)), mouth)
  // The last flame it took is still in there, and cannot come out.
  mould(statue, 'glow.weapon', blend(0.02, egg([0, 0.16, 0], [0.05, 0.055, 0.05]), seg([0, 0.18, 0], [0.01, 0.27, 0.01], 0.034, 0.006)), [[-0.07, 0.08, -0.07], [0.07, 0.3, 0.07]], 0.0138, (p) => mix(hex(0xe8520c), hex(0xffd878), smooth(0.24, 0.14, p[1])), mouth)
  mould(statue, 'leather.weapon', lathe((y) => 0.04 + 0.0045 * Math.sin(y * 130), -0.13, 0.13, { round: 0.01 }), [[-0.056, -0.15, -0.056], [0.056, 0.15, 0.056]], 0.0118, wash(TONES.dark), at)
}
const along = (at, [x, y, z]) => add(add(mul(at.x, x), at.y, y), at.z, z)
const outsideOf = (at, p) => add(at.o, along(at, p))

// ---------------------------------------------------------------- who has no face

const PORCELAIN = ramp(0x7a6a78, 0xc4b6bc, 0xeee6e2, 0xffffff)

/** For the ball: a cloak like a curtain, a hat with three points, and nothing under it. */
export function faceless() {
  const statue = new Statue()
  const bones = joints(FACELESS)
  const wine = wash(ramp(0x24080f, 0x561424, 0x8c2438, 0xbe4a52), { rough: 0.45, up: 0.16 })
  const velvet = wash(ramp(0x0e0b16, 0x211a30, 0x3a2f50, 0x64567c), { rough: 0.5, up: 0.18 })
  const gold = wash(TONES.bronze, { up: 0.3, middle: 0.56, rough: 0.4 })
  const lace = wash(ramp(0x8a7c80, 0xcfc4bc, 0xf6efe4), { up: 0.25, middle: 0.62, rough: 0.3 })
  const lining = ramp(0x2a060a, 0x6e1218, 0xb02425, 0xd84a36)

  boots(statue, bones, { top: 0.56, wide: 0.94, long: 0.27, paint: wash(ramp(0x120e16, 0x2c2434, 0x50455a, 0x80728a), { rough: 0.4, up: 0.26 }), cuff: wash(ramp(0x3a2016, 0x7a4a26, 0xb47e44), { up: 0.2 }) })
  mould(statue, 'cloth.legs', twin(blend(0.03, seg([0.09, 0.88, 0], [0.128, 0.5, 0.012], 0.09, 0.076), egg([0.132, 0.62, 0.025], [0.082, 0.066, 0.078]))), [[-0.27, 0.45, -0.13], [0.27, 0.98, 0.15]], 0.0168, wash(ramp(0x4a3c40, 0x8e7e78, 0xc8b8a4), { rough: 0.4 }))

  // A coat cut on the body, that opens at the waist in two wide tails edged with gold.
  const folded = pleats(19, 10, { high: 0.055, from: 0.98, to: 0.6, wander: 0.3, wide: 0.95 })
  // Behind it is flat, or it would come out of the cloak.
  const fold = (a, y) => folded(a, y) * smooth(-0.35, 0.5, Math.cos(a))
  const gap = line([0.4, 1.0], [0.75, 0.62], [0.98, 0.32], [1.15, 0.3], [1.36, 0.5], [1.44, 0.62])
  const shape = {
    wide: line([0.4, 0.33], [0.7, 0.265], [0.96, 0.172], [1.04, 0.158], [1.2, 0.19], [1.36, 0.215], [1.45, 0.15], [1.5, 0.09]),
    deep: line([0.4, 0.3], [0.7, 0.235], [0.96, 0.148], [1.04, 0.133], [1.2, 0.152], [1.36, 0.15], [1.45, 0.12], [1.5, 0.09]),
    lean: line([0.4, -0.05], [0.9, -0.01], [1.3, 0]),
  }
  const hem = (a) => 0.42 + 0.16 * Math.cos(a) ** 2 * (Math.cos(a) > 0 ? 1 : 0.3)
  const coat = drape({ ...shape, fold: (a, y) => fold(a, y) * smooth(1.02, 0.9, y), low: hem, high: 1.52, thick: 0.03, open: 0.86, gap: (y) => gap(y), round: 0.012 })
  const vest = drape({ wide: (y) => shape.wide(y) - 0.024, deep: (y) => shape.deep(y) - 0.016, low: (a) => 0.86 + 0.05 * Math.abs(a), high: 1.46, thick: 0.05 })
  const edge = (x, y, z) => {
    const a = Math.atan2(x / shape.wide(y), (z - shape.lean(y)) / shape.deep(y))
    return Math.min((Math.abs(a) - gap(y)) * shape.wide(y), (y - hem(a)) * 0.9)
  }
  bordered(statue, 'cloth.coat', 'gilt.coat', coat, edge, 0.034, [[-0.46, 0.38, -0.46], [0.46, 1.54, 0.38]], 0.0165, (p, n) => {
    const a = angle(sub(p, [0, 0, shape.lean(p[1])]))
    if (coat.isInside(...p)) return lining(0.4)
    return mul(wine(p, n), 0.7 + 6 * fold(a, p[1]) * smooth(1.02, 0.9, p[1]))
  }, gold)
  mould(statue, 'cloth.chest', vest, [[-0.22, 0.83, -0.17], [0.22, 1.48, 0.18]], 0.0165, (p, n) => {
    const sprig = Math.sin(p[0] * 90) * Math.sin(p[1] * 60 + p[0] * 40)
    return mix(wash(ramp(0x3a2614, 0x80581f, 0xb98a3a, 0xe4bf70), { rough: 0.3 })(p, n), hex(0x4a2c14), 0.5 * smooth(0.3, 0.7, sprig) + 0.8 * smooth(0.008, 0.003, Math.abs(p[0])))
  })
  for (let i = 0; i < 5; i++) {
    const y = 0.95 + i * 0.075
    const o = [0.014, y, shape.deep(y) + 0.004]
    mould(statue, 'metal.chest', egg(o, [0.014, 0.014, 0.011]), room(0.02, o), 0.009, gold)
  }
  // Lace at the throat, three falls of it, and a stone that has the light its eyes should have.
  const frill = (y, wide, z) => (a, b, c) => {
    const wave = 0.013 * Math.sin(a * 95 + y * 30) * smooth(y + 0.03, y - 0.05, b)
    return meet(0.008, () => Math.abs(c - z - wave - 0.35 * (y - b)) - 0.014, () => Math.abs(a) - wide * (0.62 + 4 * (y + 0.02 - b)), () => Math.abs(b - y + 0.03) - 0.05)(a, b, c)
  }
  for (const [y, wide, z] of [[1.27, 0.052, 0.17], [1.35, 0.064, 0.165], [1.43, 0.066, 0.145]]) {
    mould(statue, 'cloth.collar', frill(y, wide, z), [[-0.11, y - 0.09, z - 0.05], [0.11, y + 0.035, z + 0.07]], 0.0108, lace)
  }
  const gem = place([0, 1.45, 0.17], [0, 0.1, 1])
  mould(statue, 'metal.collar', egg([0, 0, 0], [0.044, 0.052, 0.018]), room(0.06, [0, 0, 0]), 0.0105, gold, gem)
  mould(statue, 'glow.collar', egg([0, 0, 0.014], [0.028, 0.035, 0.02]), room(0.042, [0, 0, 0.014]), 0.0098, shining(0xe8ffff, 0x2fb8f0), gem)

  sleeves(statue, bones, { widths: [[-0.05, 0.088], [0.03, 0.094], [0.2, 0.072], [0.34, 0.066], [0.4, 0.07]], paint: wine, high: 0.012, step: 0.014 })
  cuffs(statue, bones, 'cloth.forearm', 0.29, 0.42, line([0, 0.088], [1, 0.118]), wine, 0.0135, 0.03)
  for (const from of [0.284, 0.394]) cuffs(statue, bones, 'gilt.forearm', from, from + 0.032, () => 0.096 + (from - 0.284) * 0.25, gold, 0.0125, 0.03)
  cuffs(statue, bones, 'cloth.forearm', 0.4, 0.485, (t) => 0.06 + 0.032 * t, lace, 0.0128, 0.02)
  hands(statue, bones, { big: 1.12, thick: 0.92, name: 'cloth.hand', paint: lace, step: 0.012 })

  cloak(statue, velvet, lining, gold)
  mask(statue)
  tricorn(statue, velvet, gold, lining)
  rapier(statue, bones, gold)
  return done(statue, 'faceless')
}

/** From the shoulders to the heels, black outside and red inside, with a collar as high as the ears. */
function cloak(statue, velvet, lining, gold) {
  const fold = pleats(52, 11, { high: 0.075, from: 1.45, to: 0.7, wander: 0.2, wide: 1 })
  const middle = line([0.12, -0.13], [0.6, -0.12], [1.1, -0.07], [1.45, -0.02])
  const gap = line([0.12, 1.55], [0.8, 1.42], [1.2, 1.12], [1.42, 0.78], [1.5, 0.66])
  const hem = (a) => 0.15 + 0.012 * Math.sin(a * 13)
  const field = drape({
    wide: line([0.12, 0.5], [0.5, 0.46], [1.0, 0.36], [1.25, 0.31], [1.4, 0.235], [1.5, 0.15]), deep: line([0.12, 0.43], [0.5, 0.385], [1.0, 0.28], [1.25, 0.23], [1.4, 0.19], [1.5, 0.14]),
    lean: middle, fold, low: hem, high: 1.52, thick: 0.046, gap, round: 0.014,
  })
  bordered(statue, 'cloth.cape', 'gilt.cape', field, (x, y, z) => {
    const a = Math.atan2(x, z - middle(y))
    return Math.min(y - hem(a), (Math.abs(a) - gap(y)) * 0.42)
  }, 0.042, [[-0.65, 0.1, -0.71], [0.65, 1.55, 0.22]], 0.0165, (p, n) => {
    const a = angle(sub(p, [0, 0, middle(p[1])]))
    const high = fold(a, p[1])
    if (field.isInside(...p)) return lining(0.5 + 0.12 * n[1] + 0.3 * stain(p, 8) + 1.6 * high)
    return mul(velvet(p, n), 0.6 + 10 * high)
  }, gold)
  const collar = drape({
    wide: line([1.4, 0.13], [1.5, 0.165], [1.72, 0.27]), deep: line([1.4, 0.12], [1.5, 0.15], [1.72, 0.225]), lean: line([1.4, 0], [1.72, -0.04]),
    fold: (a) => 0.006 * Math.cos(a * 6), low: 1.4, high: 1.74, thick: 0.026, gap: line([1.4, 0.6], [1.72, 1.15]), round: 0.012,
  })
  // It rises to a point at each side.
  const cut = meet(0.012, collar, (x, y, z) => y - 1.6 - 0.42 * Math.abs(x) + 0.12 * Math.max(z, 0))
  mould(statue, 'cloth.collar', cut, [[-0.31, 1.37, -0.31], [0.31, 1.75, 0.22]], 0.0152, (p, n) => (p[0] * n[0] + p[2] * n[2] < 0 ? lining(0.55 + 0.3 * stain(p, 9)) : velvet(p, n)))
}

/** An egg of porcelain: who looks for eyes does not find them, only a crack with a light behind. */
function mask(statue) {
  const at = place([0, 1.685, 0.055], [0, -0.05, 1])
  const egged = blend(0.05, egg([0, 0.03, 0.01], [0.138, 0.165, 0.142]), egg([0, -0.08, 0.045], [0.084, 0.095, 0.088]))
  // Where a face should be there are only its hollows.
  const blank = carve(0.05, egged, twin(egg([0.058, 0.022, 0.19], [0.045, 0.034, 0.048])))
  const crack = [[0.05, 0.19, 0.08], [0.066, 0.12, 0.13], [0.04, 0.075, 0.142], [0.07, 0.02, 0.13], [0.05, -0.035, 0.135], [0.075, -0.085, 0.105]]
  const branch = [[0.07, 0.02, 0.13], [0.1, 0.0, 0.1], [0.125, 0.015, 0.06]]
  const cracked = marked(blank, [[crack, 0.011, -0.016], [branch, 0.009, -0.013]])
  mould(statue, 'bone.head', cracked, [[-0.16, -0.2, -0.16], [0.16, 0.22, 0.18]], 0.0112, (p, n) => {
    const deep = smooth(-0.002, -0.009, cracked.relief(...p))
    const c = PORCELAIN(0.74 + 0.2 * n[1] + 0.12 * n[2])
    // A shade where the eyes would be, and one tear of ink.
    const [x, y] = p
    const shade = 0.42 * bump(hypot((Math.abs(x) - 0.058) / 1.3, y - 0.024), 0.032) * smooth(0.05, 0.1, p[2])
    return mix(mix(c, hex(0x5a4a68), shade), hex(0x1c3a52), deep)
  }, at)
  for (const path of [crack, branch]) {
    const inner = path.map((p) => [...add(p, unit(p), -0.0065), 0.0066])
    mould(statue, 'glow.head', cord(inner), room(0.016, ...path), 0.0092, () => hex(0x74e4ff), at)
  }
  // A hood of black silk closes it behind.
  const hood = plating(blend(0.05, egged, egg([0, -0.12, -0.03], [0.09, 0.1, 0.09])), (x, y, z) => z - 0.012 + 0.25 * Math.abs(y - 0.02), 0.022, 0.04, 0.012)
  mould(statue, 'cloth.head', hood, [[-0.18, -0.25, -0.18], [0.18, 0.24, 0.04]], 0.0152, wash(ramp(0x100c16, 0x261f34, 0x40364e)), at)
}

/** Three sides turned up, one point on the forehead, edged with gold, and a feather. */
function tricorn(statue, velvet, gold, lining) {
  const at = place([0, 1.845, 0.03], [0.05, 0.22, 1], [0.06, 1, -0.22])
  /** 1 towards each of the three points, -1 in the middle of the sides. */
  const three = (a) => Math.cos(a * 3)
  const reach = (a) => 0.268 + 0.115 * (three(a) * 0.5 + 0.5) ** 2.2
  const lift = (a) => 0.07 + 0.11 * (0.5 - 0.5 * three(a))
  const brim = (x, y, z) => {
    const [a, r] = [Math.atan2(x, z), hypot(x, z)]
    if (r < 0.1) return 0.1 - r
    const [far, up] = [reach(a), lift(a)]
    const t = clamp((r - 0.14) / (far - 0.14), 0, 1.1)
    // It rises: what counts is the way across it, not the height.
    const steep = (2 * t * up) / (far - 0.14)
    return meet(0.01, () => Math.abs(y + 0.03 - t * t * up) / Math.sqrt(1 + steep * steep * 1.3) - 0.021, () => (r - far) * 0.8)(x, y, z)
  }
  const crown = meet(0.02, egg([0, 0.0, -0.01], [0.165, 0.17, 0.172]), (x, y) => -0.03 - y)
  const edge = (x, y, z) => {
    const [a, r] = [Math.atan2(x, z), hypot(x, z)]
    const long = reach(a) - 0.14
    return (reach(a) - r) * hypot(1, (1.8 * lift(a)) / long)
  }
  bordered(statue, 'cloth.head', 'gilt.head', blend(0.014, crown, brim), edge, 0.042, [[-0.42, -0.08, -0.42], [0.42, 0.22, 0.43]], 0.0152, (p, n) => velvet(p, n), gold, at)
  const ribbon = lathe(() => 0.174, 0.02, 0.06, { thick: 0.03 })
  mould(statue, 'gilt.head', ribbon, [[-0.2, 0.0, -0.2], [0.2, 0.08, 0.2]], 0.0142, gold, at)
  // The feather, flat and combed: from the left side, over the hat and down behind.
  const quill = [[0.17, 0.06, 0.06], [0.225, 0.25, 0.0], [0.24, 0.34, -0.2], [0.215, 0.27, -0.42], [0.17, 0.07, -0.56]]
  const plume = cord(quill.map(([x, y, z], i) => [x * 2.4, y, z, [0.022, 0.06, 0.092, 0.082, 0.02][i]]), { steps: 18, rough: (u) => 0.01 * Math.sin(u * 44) * smooth(0, 0.2, u) })
  const barbs = (y, z) => Math.sin(Math.atan2(z + 0.24, y - 0.02) * 26)
  const vane = (x, y, z) => plume(x * 2.4, y, z) * 0.55 + 0.0025 * barbs(y, z)
  mould(statue, 'hair.head', vane, [[0.1, 0.0, -0.64], [0.32, 0.47, 0.12]], 0.0142, (p, n) => lining(0.66 + 0.22 * n[1] - 0.16 * barbs(p[1], p[2]) + 0.35 * stain(p, 16)), at)
  const pin = [0.168, 0.075, 0.055]
  mould(statue, 'metal.head', egg(pin, [0.034, 0.036, 0.034]), room(0.045, pin), 0.0118, gold, at)
}

/** A blade of light, and a basket of gold around the hand. */
function rapier(statue, bones, gold) {
  const at = held(bones)
  mould(statue, 'metal.weapon', blend(0.012, egg([0, -0.185, 0], [0.042, 0.046, 0.042]), lathe((y) => 0.026 + 0.003 * Math.sin(y * 190), -0.15, 0.1)), [[-0.06, -0.245, -0.06], [0.06, 0.12, 0.06]], 0.0108, gold, at)
  // It opens to the hand.
  const cup = plating(egg([0, 0.0, 0], [0.135, 0.135, 0.135]), (x, y) => 0.06 - y, 0.006, 0.026, 0.01)
  const bow = blend(0.01, cord([[0.03, -0.165, 0, 0.016], [0.13, -0.09, 0, 0.0145], [0.14, 0.04, 0, 0.0145], [0.1, 0.1, 0, 0.0145]]),
    seg([0, 0.12, -0.24], [0, 0.12, 0.24], 0.0155), egg([0, 0.12, 0.24], [0.028, 0.028, 0.028]), egg([0, 0.12, -0.24], [0.028, 0.028, 0.028]))
  mould(statue, 'metal.weapon', cup, [[-0.16, 0.05, -0.16], [0.16, 0.18, 0.16]], 0.0118, gold, at)
  mould(statue, 'metal.weapon', bow, [[-0.05, -0.2, -0.285], [0.18, 0.165, 0.285]], 0.0128, gold, at)
  // Four sides, thick as a finger or it would not be seen.
  const blade = (x, y, z) => {
    const w = 0.036 * smooth(1.5, 0.9, y) + 0.003
    return Math.max((Math.abs(x) + Math.abs(z) * 1.6 - w) * 0.6, 0.12 - y, y - 1.46)
  }
  mould(statue, 'glow.weapon', blade, [[-0.05, 0.1, -0.035], [0.05, 1.48, 0.035]], 0.0125, (p) => mix(hex(0x48b8f4), hex(0xf0ffff), smooth(0.03, 0.004, Math.abs(p[0]) + 0.4 * Math.abs(p[2]))), at)
  mould(statue, 'metal.weapon', lathe(line([0.14, 0.04], [0.26, 0.022]), 0.14, 0.26), [[-0.05, 0.13, -0.05], [0.05, 0.28, 0.05]], 0.0112, gold, at)
}
