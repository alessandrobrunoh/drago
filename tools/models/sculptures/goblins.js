/**
 * The goblins of the camps: hunched, all nose and ears, with arms down to their knees. The
 * three have the same bones and the same ugly face; from above each is known by what it has on
 * its head and in its hand: a crest of hair and a club, a hood and a bow, a skull with horns
 * and a staff.
 */
import {
  Statue, add, blend, carve, clamp, dice, egg, hex, lock, melt, mix, mul, place, seg, smooth, unit, within, worn,
} from '../sculpt.js'
import {
  TONES, board, both, bump, cord, done, drape, flip, grip, hand, held, hypot, joints, lathe, line, marked, meet, mould, nearby, plating,
  pleats, ragged, ramp, room, rusty, shaded, shining, stain, twin, under, wash,
} from './kin.js'

/** Metres on their own skeleton: the game makes them smaller. */
export const CLUBBER = { shoulders: 0.225, thighs: 0.11, low: 0.2 }
export const ARCHER = { shoulders: 0.195, thighs: 0.1, low: 0.2 }
export const SHAMAN = { shoulders: 0.195, thighs: 0.1, low: 0.2 }

/** The head hangs forward from a bent neck. Its middle is between the eyes and the ears. */
const HEAD = place([0, 1.355, 0.075], [0, -0.04, 1])
/** Where the ears start and end: their bones are there too. */
export const EAR = [[0.15, 1.375, 0.03], [0.53, 1.52, -0.11]]

const NIGHT = hex(0x1c1013)
const RUDDY = hex(0xb0563a)

// ---------------------------------------------------------------- the body

/** `burly` is how thick, `skin` a ramp from the shade to the light. */
function flesh(statue, bones, { burly = 1, skin, claws = 0.035 }) {
  const b = burly
  const { shoulder: s, elbow: e, wrist: w, hip, knee, ankle } = bones
  const trunk = blend(0.05,
    egg([0, 0.93, -0.02], [0.162 * b, 0.17, 0.125]),
    egg([0, 0.72, 0.03], [0.124 * b, 0.12, 0.112]),
    egg([0, 0.575, -0.01], [0.128, 0.085, 0.102]),
    // The hump: the highest thing of its back.
    egg([0, 1.035, -0.085], [0.165 * b, 0.105, 0.1]),
    twin(seg([0.05, 1.07, -0.055], [s[0], s[1] + 0.005, -0.02], 0.07 * b, 0.062 * b)),
    seg([0, 1.03, -0.03], [0, 1.27, 0.05], 0.085, 0.068))
  const muscles = blend(0.022, trunk, twin(egg([0.078, 0.955, 0.082], [0.082 * b, 0.056, 0.042])), twin(egg([0.1, 1.05, -0.115], [0.07, 0.085, 0.045])))
  const along = (t, out = 0, up = 0) => add(add(bones.on(t), [Math.SQRT1_2, Math.SQRT1_2, 0], up), [0, 0, 1], out)
  const arm = blend(0.02,
    egg(along(0.02, 0, 0.012), [0.075 * b, 0.072 * b, 0.075 * b]),
    seg(along(0.03, 0.012), along(0.2, 0.016), 0.05 * b, 0.041 * b),
    seg(along(0.05, -0.016), along(0.24, -0.018), 0.044 * b, 0.034 * b),
    egg(along(0.255, -0.03, -0.004), [0.034, 0.034, 0.034]),
    // More forearm than arm: they have always climbed.
    seg(along(0.25, 0), along(0.37, 0.012, 0.01), 0.043 * b, 0.058 * b), seg(along(0.37, 0.012, 0.01), along(0.52, 0), 0.058 * b, 0.034 * b),
    seg(along(0.33, -0.024), along(0.5, -0.008), 0.032 * b, 0.022))
  const leg = blend(0.024,
    seg(add(hip, [0, 0.02, 0.005]), add(knee, [0, 0.02, 0.012]), 0.086, 0.056),
    egg(add(knee, [0.002, 0.005, 0.03]), [0.046, 0.05, 0.042]),
    seg(add(knee, [0, -0.01, -0.004]), add(ankle, [0, 0.02, 0]), 0.05, 0.037),
    egg(add(knee, [0.004, -0.075, -0.034]), [0.042, 0.075, 0.04]))
  // Big flat feet, three toes that hold the ground.
  const foot = blend(0.022,
    seg([ankle[0], 0.06, ankle[2] - 0.03], [ankle[0] + 0.012, 0.055, 0.1], 0.05, 0.05),
    seg(ankle, [ankle[0] + 0.005, 0.075, 0.05], 0.042, 0.045))
  const toes = [[-0.05, 0.19], [0.008, 0.225], [0.062, 0.19]].map(([x, z]) => {
    const from = [ankle[0] + 0.01 + x * 0.55, 0.05, 0.09]
    return [from, [ankle[0] + 0.01 + x, 0.036, z]]
  })
  const toe = toes.map(([a, c]) => seg(a, c, 0.034, 0.028))
  const feet = (x, y, z) => Math.max(melt(foot(x, y, z), Math.min(toe[0](x, y, z), toe[1](x, y, z), toe[2](x, y, z)), 0.012), 0.004 - y)
  const [upper, lower] = [
    nearby(arm, [[s[0] - 0.08, w[1] - 0.06, -0.1], [w[0] + 0.06, s[1] + 0.09, 0.08]]),
    nearby((x, y, z) => melt(leg(x, y, z), feet(x, y, z), 0.02), [[0, 0, -0.1], [0.25, 0.65, 0.27]]),
  ]
  const limbs = twin((x, y, z) => Math.min(upper(x, y, z), lower(x, y, z)))

  const lined = marked(muscles, [
    // Ribs, the two arcs under the breast, and a backbone that can be counted.
    ...both((k) => [0, 1, 2].map((i) => [[[k * 0.045, 0.865 - i * 0.036, 0.13], [k * 0.105, 0.88 - i * 0.04, 0.1], [k * 0.15, 0.905 - i * 0.04, 0.02]], 0.016, -0.009])).flat(),
    ...both((k) => [[k * 0.01, 0.92, 0.13], [k * 0.08, 0.905, 0.12], [k * 0.15, 0.935, 0.07]]).map((p) => [p, 0.018, -0.011]),
    [[[0, 1.0, 0.13], [0, 0.9, 0.13], [0, 0.82, 0.13]], 0.016, -0.009],
    ...both((k) => [[k * 0.035, 1.11, -0.16], [k * 0.04, 0.95, -0.17], [k * 0.03, 0.74, -0.11]]).map((p) => [p, 0.03, -0.012]),
    ...both((k) => [[k * 0.05, 1.1, -0.17], [k * 0.12, 1.01, -0.17], [k * 0.13, 0.92, -0.13]]).map((p) => [p, 0.022, 0.012]),
    [[[-0.02, 0.655, 0.14], [0, 0.65, 0.14], [0.02, 0.655, 0.14]], 0.012, -0.012],
  ])
  const spine = Array.from({ length: 6 }, (_, i) => {
    const y = 1.12 - i * 0.075
    return egg([0, y, line([0.72, -0.082], [0.95, -0.148], [1.04, -0.186], [1.13, -0.16])(y)], [0.021, 0.024, 0.02])
  })
  const back = nearby(blend(0.014, lined, ...spine), [[-0.3, 0.45, -0.25], [0.3, 1.32, 0.18]])
  const body = (x, y, z) => melt(back(x, y, z), limbs(x, y, z), 0.035)

  const paws = [{ side: -1, ...hand({ big: 1.22, fingers: 3, claws }) }, { side: 1, ...hand({ big: 1.22, fingers: 3, isOpen: true, claws }) }]
    .map(({ side, flesh: shape, nails }) => ({ at: grip(bones, side), shape, nails }))
  const [right, left] = paws.map(({ at, shape }) => within(at, shape))
  const field = (x, y, z) => {
    const d = body(x, y, z)
    if (Math.abs(x) < 0.45) return d
    return melt(d, (x < 0 ? right : left)(x, y, z), 0.03)
  }
  const paint = (p, n) => {
    const [x, y, z] = p
    // Lighter on the belly, darker on the back, ruddy where the bone is under the skin.
    let c = skin(0.46 + 0.14 * n[1] + 0.24 * smooth(-0.1, 0.12, z) * smooth(0.25, 0.1, Math.abs(x)) - 0.16 * smooth(0.3, -0.7, n[2]) + 0.42 * stain(p, 8))
    const sore = Math.max(smooth(0.07, 0.02, Math.abs(hypot(Math.abs(x) - e[0], y - e[1]))), smooth(w[0] - 0.01, w[0] + 0.12, Math.abs(x)), 0.8 * smooth(0.09, 0.02, hypot(y - knee[1], z - 0.06)), 0.8 * smooth(0.12, 0.24, z) * smooth(0.12, 0.05, y))
    c = mix(c, RUDDY, 0.42 * sore)
    // Muscles are painted as well as cut: a light on each belly, a shade between them.
    if (Math.abs(x) < 0.24) c = shaded(c, lined.relief(x, y, z), 38)
    return mul(c, 1 - 0.35 * smooth(0.12, 0, y))
  }
  mould(statue, 'skin.body', field, [[-0.76, 0, -0.24], [0.8, 1.3, 0.27]], 0.0155, paint)
  const horn = wash(ramp(0x3a2a24, 0x7a6450, 0xc8b48c), { up: 0.3 })
  for (const { at, nails } of paws) for (const [a, c, r] of nails) mould(statue, 'bone.hand', seg(a, c, r, 0.003), room(r + 0.008, a, c), 0.008, horn, at)
  for (const side of [1, -1]) for (const [, [x, y, z]] of toes) {
    const [a, c] = [[side * x, y + 0.012, z + 0.01], [side * x, 0.014, z + 0.06]]
    mould(statue, 'bone.foot', seg(a, c, 0.018, 0.004), room(0.026, a, c), 0.009, horn)
  }
  return trunk
}

// ---------------------------------------------------------------- the head

const smile = (x) => -0.086 + 2.4 * x * x
const NOSE = [[0, 0.055, 0.15, 0.026], [0, 0.018, 0.205, 0.033], [0, -0.04, 0.262, 0.037], [0, -0.084, 0.25, 0.02]]

/** The face of all of them. `warts` is where they are; `glint` the colour of its eyes. */
function head(statue, { skin, glint = [0xfff2a0, 0xffb01c], warts = [], old = 0 }) {
  const skull = blend(0.045,
    egg([0, 0.052, -0.045], [0.158, 0.122, 0.165]),
    egg([0, 0.0, 0.02], [0.15, 0.1, 0.13]),
    twin(egg([0.112, -0.022, 0.085], [0.052, 0.036, 0.062])),
    egg([0, -0.075, 0.095], [0.105, 0.06, 0.085]))
  // The jaw comes further than the teeth above it.
  const jaw = blend(0.03, twin(seg([0.12, -0.05, 0.0], [0.055, -0.135, 0.115], 0.046, 0.043)), egg([0, -0.148, 0.128], [0.05, 0.038, 0.042]))
  const mass = blend(0.03, skull, jaw)
  const sockets = carve(0.022, mass, twin(egg([0.066, 0.016, 0.152], [0.042, 0.028, 0.034])))
  const nose = cord(NOSE)
  const brow = twin(blend(0.012, seg([0.012, 0.034, 0.168], [0.075, 0.062, 0.146], 0.024, 0.03), seg([0.075, 0.062, 0.146], [0.142, 0.075, 0.075], 0.03, 0.02)))
  const features = blend(0.014, sockets, nose, brow,
    twin(egg([0.034, -0.042, 0.218], [0.024, 0.02, 0.03])),
    // Bags under the eyes.
    twin(seg([0.035, -0.012, 0.172], [0.1, -0.004, 0.142], 0.012, 0.014)))
  const mouth = (x, y, z) => Math.max(Math.abs(y - smile(x)) - 0.021 * Math.sqrt(Math.max(1 - (x / 0.118) ** 2, 0)) + 0.0005, Math.abs(x) - 0.116, 0.06 - z) * 0.85
  const face = marked(carve(0.008, features, mouth, twin(egg([0.028, -0.062, 0.236], [0.011, 0.01, 0.02]))), [
    // From the nose to the corners of the mouth, on the brow, on the cheeks.
    ...both((k) => [[k * 0.05, -0.025, 0.2], [k * 0.098, -0.04, 0.165], [k * 0.13, -0.075, 0.11]]).map((p) => [p, 0.013, -0.011]),
    ...both((k) => [[k * 0.13, -0.02, 0.12], [k * 0.14, -0.055, 0.09], [k * 0.12, -0.1, 0.07]]).map((p) => [p, 0.014, -0.009 - 0.005 * old]),
    [[[-0.07, 0.115, 0.12], [0, 0.1, 0.15], [0.07, 0.115, 0.12]], 0.013, -0.008],
    [[[-0.055, 0.145, 0.09], [0, 0.135, 0.11], [0.055, 0.145, 0.09]], 0.013, -0.007],
    [[[0, 0.03, 0.19], [0, 0.07, 0.17]], 0.012, -0.01],
    [[[-0.05, -0.128, 0.165], [0, -0.123, 0.175], [0.05, -0.128, 0.165]], 0.012, -0.007],
  ])
  const bumps = warts.map(([x, y, z, r]) => egg([x, y, z], [r, r, r]))
  const field = bumps.length ? blend(0.008, face, ...bumps) : face
  mould(statue, 'skin.head', field, [[-0.19, -0.2, -0.23], [0.19, 0.19, 0.31]], 0.0105, (p, n) => {
    const [x, y, z] = p
    const inside = mouth(...p) < 0.004 && z > 0.06
    if (inside) return mix(NIGHT, hex(0x5a1a1c), smooth(-0.004, -0.02, y - smile(x)) * 0.6)
    let c = shaded(skin(0.52 + 0.16 * n[1] + 0.12 * smooth(0, 0.15, z) - 0.2 * smooth(0.0, -0.2, z) + 0.36 * stain(p, 12)), face.relief(x, y, z), 45)
    c = mix(c, RUDDY, 0.62 * smooth(0.205, 0.27, z) + 0.3 * bump(hypot(Math.abs(x) - 0.115, y + 0.02), 0.045) * smooth(0.02, 0.1, z))
    // Dark around the eyes, so that they burn.
    return mix(c, NIGHT, 0.75 * bump(hypot((Math.abs(x) - 0.066) / 1.5, y - 0.016), 0.022) * smooth(0.08, 0.13, z))
  }, HEAD)

  const fire = shining(...glint)
  for (const k of [1, -1]) {
    const at = [k * 0.066, 0.016, 0.128]
    const eye = carve(0.002, egg(at, [0.031, 0.02, 0.026]), (x, y) => Math.max(Math.abs(x - at[0] + k * 0.006) - 0.0045, Math.abs(y - at[1]) - 0.03))
    mould(statue, 'glow.head', eye, room(0.036, at), 0.0065, (p, n) => (Math.abs(p[0] - at[0] + k * 0.006) < 0.006 ? NIGHT : fire(p, n)), HEAD)
  }
  // Two fangs from below that never fit in the mouth, and few others.
  const tooth = (x, y, tall, r, lean = 0) => {
    const [a, b] = [[x, y, 0.158 - 4.2 * x * x], [x + lean, y + tall, 0.18 - 4.2 * x * x]]
    mould(statue, 'bone.head', seg(a, b, r, 0.003), room(r + 0.006, a, b), 0.0068, wash(TONES.bone, { middle: 0.7, up: 0.2 }), HEAD)
  }
  for (const k of [1, -1]) {
    tooth(k * 0.076, -0.098, 0.066, 0.0145, k * 0.012)
    tooth(k * 0.036, -0.112, 0.036, 0.011)
    tooth(k * 0.054, -0.055, -0.036, 0.0105)
    tooth(k * 0.017, -0.064, -0.03, 0.01)
  }
  return field
}

/** Long leaves that turn their hollow to the front and to the sky. `torn` is a bite in the right one, `rings` on the left. */
function ears(statue, { skin, torn = true, rings = 0, tone = TONES.bronze }) {
  for (const side of [1, -1]) {
    const [from, to] = side > 0 ? EAR : EAR.map(flip)
    const long = 0.44
    const at = place(from, [side * 0.1, 0.55, 0.85], unit([to[0] - from[0], to[1] - from[1], to[2] - from[2]]))
    // y goes to the tip; the lower edge is at the side of `out`.
    const out = at.x[1] > 0 ? -1 : 1
    const wide = line([-0.05, 0.042], [0.04, 0.062], [0.13, 0.083], [0.24, 0.064], [0.34, 0.034], [0.42, 0.012], [0.46, 0.001])
    const bow = line([-0.05, 0], [0.12, 0.022], [0.28, 0.01], [0.46, -0.035])
    const leaf = (x, y, z) => {
      const [w, m] = [wide(y), (x * out - bow(y))]
      const v = clamp(m / w, -1.2, 1.2)
      const cup = 0.03 * v * v * smooth(0.5, 0.1, y) - 0.012
      const rim = 0.007 * smooth(0.62, 0.92, Math.abs(v))
      return meet(0.009, () => (Math.abs(m) - w) * 0.9, () => (Math.abs(z - cup) - 0.0105 - rim) * 0.85, () => y - long - 0.01, () => -0.06 - y)(x, y, z)
    }
    const bites = side < 0 && torn ? [egg([out * 0.1, 0.23, 0], [0.032, 0.028, 0.05]), egg([-out * 0.05, 0.33, 0], [0.018, 0.024, 0.05])] : [egg([out * 0.062, 0.31, 0], [0.018, 0.022, 0.05])]
    const root = blend(0.02, leaf, seg([0, -0.05, -0.02], [0, 0.03, -0.012], 0.04, 0.018), seg([0, 0, -0.012], [out * 0.012, 0.26, -0.008], 0.013, 0.006))
    const field = carve(0.006, root, ...bites)
    mould(statue, 'skin.ear', field, [[-0.13, -0.09, -0.06], [0.13, 0.46, 0.05]], 0.0098, (p, n) => {
      const [x, y] = p
      const v = Math.abs((x * out - bow(y)) / wide(y))
      const c = skin(0.5 + 0.2 * n[2] + 0.4 * stain(p, 11))
      const raw = smooth(0.82, 0.45, v) * smooth(-0.1, 0.5, n[2]) * smooth(0.43, 0.3, y)
      return mix(mix(c, RUDDY, 0.3 * smooth(0.2, 0.44, y)), mix(hex(0x9a4634), hex(0x5a2424), bump(v, 0.3) * 0.6), 0.85 * raw)
    }, at)
    for (let i = 0; i < (side > 0 ? rings : 0); i++) {
      const y = 0.12 + i * 0.07
      const o = [out * (bow(y) + wide(y) - 0.004), y, 0.012]
      const hoop = (x, a, z) => hypot(hypot(x - o[0], z - o[2]) - 0.022, a - o[1]) - 0.0072
      mould(statue, 'metal.ear', hoop, room(0.034, o), 0.0085, wash(tone, { up: 0.3 }), at)
    }
  }
}

// ---------------------------------------------------------------- what they wear

/** Wide enough for the thighs, that go up when it runs. */
const belly = line([0.3, 0.226], [0.5, 0.214], [0.58, 0.202], [0.64, 0.166], [0.7, 0.15])

/** Rags on a belt: a long tongue in front and one behind, short at the sides. */
function rags(statue, { colors, seed, front = 0.27, sides = 0.45, belt = TONES.leather }) {
  const tongue = (a) => {
    const c = Math.cos(a)
    return (front - sides) * smooth(0.62, 0.9, c) + (front - sides + 0.05) * smooth(0.55, 0.9, -c)
  }
  const fold = pleats(seed, 9, { high: 0.03, from: 0.66, to: 0.45 })
  const skirt = drape({
    wide: (y) => belly(y) + 0.012, deep: (y) => belly(y) * 0.94 + 0.014, fold, low: ragged(seed + 1, 11, sides, 0.035, tongue), high: 0.668, thick: 0.02, open: 0.52,
  })
  const color = wash(colors, { rough: 0.55, up: 0.1 })
  mould(statue, 'cloth.skirt', skirt, [[-0.3, 0.18, -0.29], [0.3, 0.69, 0.29]], 0.0125, (p, n) => {
    const a = Math.atan2(p[0], p[2])
    const c = mul(color(p, n), 0.72 + 9 * fold(a, p[1]))
    return mix(c, NIGHT, 0.5 * smooth(0.42, 0.2, p[1]))
  })
  const girdle = drape({ wide: (y) => 0.168 + 0.008 * Math.cos((y - 0.65) * 60), deep: (y) => 0.156 + 0.008 * Math.cos((y - 0.65) * 60), low: 0.618, high: 0.682, thick: 0.03, round: 0.014 })
  mould(statue, 'leather.belt', girdle, [[-0.2, 0.6, -0.19], [0.2, 0.7, 0.19]], 0.0125, wash(belt, { up: 0.2 }))
}

/** A bandage of leather around a forearm. */
function wraps(statue, bones, side, colors, from = 0.33, to = 0.5, thick = 0.056) {
  const [a, b] = [bones.on(from), bones.on(to)].map((p) => (side < 0 ? flip(p) : p))
  const at = place(a, unit(add(b, a, -1)), [0, 0, 1])
  const long = to - from
  const field = (x, y, z) => {
    const turn = Math.atan2(x, y) / (Math.PI * 2)
    const step = ((z / long) * 4 + turn + 8) % 1
    const r = thick + (0.036 - thick) * clamp(z / long) + 0.013 * (1 - step) * smooth(0, 0.12, step)
    return meet(0.008, () => (hypot(x, y) - r - 0.006) * 0.8, () => Math.abs(z - long / 2) - long / 2)(x, y, z)
  }
  mould(statue, `leather.forearm`, field, [[-0.09, -0.09, -0.015], [0.09, 0.09, long + 0.015]], 0.0108, wash(colors, { rough: 0.7, up: 0.2 }), at)
}

const strapOn = (statue, body, o, axis, half, colors, box) => {
  const n = unit(axis)
  const region = (x, y, z) => Math.abs((x - o[0]) * n[0] + (y - o[1]) * n[1] + (z - o[2]) * n[2]) - half
  mould(statue, 'leather.chest', worn(body, region, 0.02, 0.012, 0.005), box, 0.0118, wash(colors, { up: 0.2, rough: 0.6 }))
}

// ---------------------------------------------------------------- the three

const GREEN = ramp(0x232d1a, 0x46552a, 0x74843a, 0xa8ab54, 0xcfc67a)
const OCHRE = ramp(0x33301a, 0x5f5c2c, 0x908641, 0xbcaa5c, 0xdcca86)
const MOSS = ramp(0x1c2a24, 0x37503f, 0x5c7a56, 0x8b9f6c, 0xb9bc8a)

/** The one that hits: a crest of red hair, one shoulder of iron, half a tree in its hand. */
export function goblin() {
  const statue = new Statue()
  const bones = joints(CLUBBER)
  const body = flesh(statue, bones, { burly: 1.16, skin: GREEN })
  head(statue, { skin: GREEN, warts: [[0.09, 0.105, 0.11, 0.017], [-0.125, 0.015, 0.115, 0.014], [-0.014, -0.02, 0.29, 0.012]] })
  ears(statue, { skin: GREEN, rings: 2 })
  rags(statue, { colors: ramp(0x2a1614, 0x5a2a20, 0x8a4630, 0xa8683e), seed: 5 })
  strapOn(statue, body, [0.02, 0.9, 0], [0.75, 0.66, 0], 0.033, TONES.leather, [[-0.26, 0.6, -0.24], [0.28, 1.2, 0.2]])
  wraps(statue, bones, -1, TONES.leather, 0.32, 0.5, 0.068)
  wraps(statue, bones, 1, TONES.dark, 0.36, 0.5, 0.062)

  // The knot of its belt is the skull of something that was smaller than it.
  const small = place([0, 0.645, 0.185], [0, 0.12, 1])
  const trophy = carve(0.008, blend(0.016, egg([0, 0.014, 0], [0.05, 0.044, 0.04]), egg([0, -0.03, 0.012], [0.028, 0.034, 0.028])),
    twin(egg([0.021, 0.006, 0.036], [0.014, 0.014, 0.018])), egg([0, -0.018, 0.045], [0.006, 0.01, 0.012]))
  mould(statue, 'bone.belt', trophy, [[-0.06, -0.075, -0.05], [0.06, 0.07, 0.055]], 0.0082, wash(TONES.bone, { up: 0.25 }), small)

  // Three plates of a cauldron, one on the other.
  const s = bones.shoulder
  const guard = place([s[0] + 0.012, s[1] + 0.006, s[2]], [0, 0, 1], [0.55, 1, 0])
  const plate = (grow, low, turn) => {
    const at = place(guard.o, [0, 0, 1], [0.55 + turn, 1, 0])
    const dome = egg([0, 0, 0], [0.13 * grow, 0.115 * grow, 0.135 * grow])
    const cut = (x, y, z) => low - y + 0.25 * z * z
    const rim = (x, y, z) => dome(x, y, z) - 0.008 * smooth(0.026, 0.014, -cut(x, y, z))
    mould(statue, 'gilt.arm', plating(rim, cut, 0.012, 0.024, 0.008), [[-0.17, -0.05, -0.17], [0.17, 0.15, 0.17]], 0.0118, rusty(0.3), at)
  }
  plate(0.98, 0.0, 0.75)
  plate(1.05, 0.03, 0.35)
  plate(1.12, 0.05, 0)
  const spike = [[0, 0.12, 0, 0.034], [0.014, 0.19, 0, 0.022], [0.04, 0.25, 0, 0.003]]
  mould(statue, 'bone.arm', cord(spike), [[-0.045, 0.08, -0.045], [0.06, 0.265, 0.045]], 0.0105, wash(TONES.bone, { up: 0.3 }), guard)
  for (const z of [-0.085, 0.085]) mould(statue, 'metal.arm', egg([0, 0.115, z], [0.017, 0.014, 0.017]), room(0.026, [0, 0.115, z]), 0.009, wash(TONES.bronze, { up: 0.3 }), guard)

  crest(statue)

  const club = held(bones)
  const gnarled = cord([[0, -0.27, 0, 0.034], [0, -0.1, 0, 0.03], [0.004, 0.16, 0, 0.034], [0.02, 0.44, 0.012, 0.078], [0.016, 0.72, 0.012, 0.125], [-0.012, 0.98, 0, 0.115], [-0.02, 1.05, 0, 0.07]], { steps: 26 })
  const knots = blend(0.03, gnarled, egg([0, -0.28, 0], [0.047, 0.035, 0.047]), egg([0.09, 0.5, 0.03], [0.05, 0.055, 0.045]), egg([-0.075, 0.66, -0.07], [0.065, 0.06, 0.05]), seg([-0.03, 0.36, -0.03], [-0.1, 0.42, -0.07], 0.034, 0.026))
  const grain = (x, y, z) => Math.sin(Math.atan2(x, z) * 7 + 5 * Math.sin(y * 5) + y * 6)
  const wood = (x, y, z) => {
    const d = knots(x, y, z)
    return d < 0.04 ? d - 0.0055 * grain(x, y, z) * smooth(0.2, 0.42, y) : d
  }
  mould(statue, 'wood.weapon', wood, [[-0.19, -0.33, -0.19], [0.19, 1.15, 0.19]], 0.0145, (p, n) => TONES.wood(0.48 + 0.2 * grain(...p) * smooth(0.2, 0.4, p[1]) + 0.15 * n[1] + 0.5 * stain(p, 9)), club)
  const band = (y, r, half) => {
    const hoop = plating(gnarled, (_, b) => Math.abs(b - y) - half, 0.017, 0.03, 0.008)
    mould(statue, 'metal.weapon', hoop, [[-r, y - half - 0.02, -r], [r, y + half + 0.02, r]], 0.0135, rusty(0.45), club)
  }
  band(0.6, 0.18, 0.034)
  band(0.88, 0.18, 0.034)
  const random = dice(9)
  for (let i = 0; i < 8; i++) {
    const a = (i / 4) * Math.PI * 2 + (i > 3 ? 0.8 : 0) + random(-0.15, 0.15)
    const y = i > 3 ? 0.88 : 0.6
    const [from, to] = [0.09, 0.225 + random(0, 0.03)].map((r) => [Math.cos(a) * r + 0.012, y + (r - 0.09) * 0.2, Math.sin(a) * r])
    mould(statue, i % 3 ? 'metal.weapon' : 'bone.weapon', seg(from, to, 0.034, 0.003), room(0.042, from, to), 0.0115, i % 3 ? rusty(0.25) : wash(TONES.bone), club)
  }
  return done(statue, 'goblin')
}

/** Hair kept up with grease and a ring: from the brow to the nape, highest in the middle. */
function crest(statue) {
  const random = dice(4)
  const color = (u, v, p) => mix(mix(hex(0x4a1512), hex(0xa8321e), clamp(0.2 + u * 0.8 + 0.7 * stain(p, 20))), hex(0xe07038), 0.5 * smooth(0.55, 1, u))
  for (let i = 0; i < 9; i++) for (const k of i % 2 ? [0] : [-0.5, 0.5]) {
    const t = i / 8
    const a = 0.9 - t * 2.55
    const root = [k * 0.036, 1.41 + 0.13 * Math.cos(a - 0.1), 0.03 + 0.175 * Math.sin(a)]
    const tall = 0.13 + 0.12 * Math.sin(Math.PI * Math.min(1, t * 1.15 + 0.12)) + random(-0.015, 0.02)
    const way = unit([k * 0.35 + random(-0.1, 0.1), Math.cos(a), Math.sin(a) - 0.35])
    const middle = add(root, way, tall * 0.55)
    lock(statue, 'hair.head', [add(root, way, -0.03), middle, add(add(middle, way, tall * 0.5), [k * 0.03, 0.0, -0.055])], [1, 0.1, 0.1], 0.062, color, { rows: 5, flat: 0.62, root: 0.8 })
  }
}

/** The one far away: a hood with a long point, arrows on its back, a bow as tall as itself. */
export function archer() {
  const statue = new Statue()
  const bones = joints(ARCHER)
  const body = flesh(statue, bones, { burly: 0.9, skin: OCHRE })
  head(statue, { skin: OCHRE, warts: [[-0.09, -0.06, 0.15, 0.013]] })
  ears(statue, { skin: OCHRE, rings: 1 })
  const cloth = ramp(0x2a1a14, 0x623a1e, 0x9c6428, 0xc48c3e)
  rags(statue, { colors: ramp(0x241a16, 0x4c3524, 0x74553a, 0x957350), seed: 12, front: 0.33 })
  wraps(statue, bones, -1, TONES.dark, 0.3, 0.5, 0.054)
  strapOn(statue, body, [0, 0.9, 0], [-0.7, 0.7, 0], 0.026, TONES.dark, [[-0.24, 0.6, -0.24], [0.24, 1.18, 0.2]])

  // The hood: open in front, over the brow, with a tail that falls behind. The ears come out of it.
  const cap = blend(0.05, egg([0, 0.05, -0.04], [0.186, 0.15, 0.2]), egg([0, -0.06, -0.055], [0.168, 0.14, 0.155]),
    cord([[0, 0.12, -0.12, 0.1], [0, 0.155, -0.25, 0.072], [0.02, 0.1, -0.38, 0.045], [0.05, 0.0, -0.45, 0.028], [0.06, -0.06, -0.455, 0.012]]))
  const opening = egg([0, -0.045, 0.19], [0.148, 0.128, 0.2])
  const creases = marked(cap, [
    ...both((k) => [[k * 0.14, 0.12, 0.05], [k * 0.12, 0.15, -0.1], [k * 0.04, 0.14, -0.26]]).map((p) => [p, 0.042, 0.03]),
    ...both((k) => [[k * 0.18, 0.02, -0.02], [k * 0.14, 0.02, -0.16], [k * 0.05, 0.07, -0.3]]).map((p) => [p, 0.042, 0.028]),
    ...both((k) => [[k * 0.16, -0.11, 0.02], [k * 0.13, -0.08, -0.13], [k * 0.03, -0.03, -0.24]]).map((p) => [p, 0.042, 0.026]),
    [[[0, 0.2, 0.08], [0, 0.22, -0.04], [0, 0.23, -0.18]], 0.018, -0.012],
  ])
  const hood = (x, y, z) => {
    const hole = opening(x, y, z)
    const d = creases(x, y, z) - 0.012 * smooth(0.034, 0.02, hole)
    return -melt(-Math.max(d, -d - 0.05), hole, 0.012)
  }
  const hoodPaint = wash(cloth, { rough: 0.6, up: 0.16 })
  mould(statue, 'cloth.head', hood, [[-0.23, -0.24, -0.5], [0.23, 0.26, 0.2]], 0.0122, (p, n) => {
    const hem = smooth(0.036, 0.028, opening(...p))
    return mix(shaded(mul(hoodPaint(p, n), 0.86), creases.relief(...p), 16), hex(0x3a2016), 0.7 * hem)
  }, HEAD)
  // It goes on over the shoulders, cut in points.
  const cowlFold = pleats(31, 9, { high: 0.032, from: 1.2, to: 1.0 })
  const cowl = drape({
    wide: line([0.9, 0.32], [1.04, 0.316], [1.1, 0.29], [1.155, 0.22], [1.2, 0.14], [1.26, 0.115]), deep: line([0.9, 0.225], [1.04, 0.205], [1.12, 0.175], [1.2, 0.12], [1.26, 0.115]),
    lean: line([0.9, -0.03], [1.1, -0.035], [1.25, 0.02]), fold: cowlFold, low: ragged(8, 9, 0.955, 0.045), high: 1.27, thick: 0.024, open: 1.08,
  })
  mould(statue, 'cloth.cowl', cowl, [[-0.37, 0.86, -0.3], [0.37, 1.3, 0.28]], 0.0128, (p, n) => mul(hoodPaint(p, n), 0.76 + 7 * cowlFold(Math.atan2(p[0], p[2]), p[1])))

  // The quiver: a tube of hide laced on one side, with fur at its mouth.
  const quiver = place([-0.06, 0.9, -0.255], [0, 0.1, -1], [-0.52, 1, 0.05])
  const tube = lathe(line([-0.27, 0.05], [-0.1, 0.062], [0.16, 0.078], [0.22, 0.09]), -0.27, 0.22, { round: 0.014, dent: (a, y) => 0.005 * Math.sin(y * 40) * Math.cos(a) })
  mould(statue, 'leather.quiver', tube, [[-0.11, -0.3, -0.11], [0.11, 0.24, 0.11]], 0.0128, wash(TONES.leather, { up: 0.2, rough: 0.7 }), quiver)
  for (const y of [-0.17, 0.05]) mould(statue, 'leather.quiver', lathe(() => line([-0.27, 0.05], [0.22, 0.09])(y) + 0.013, y - 0.018, y + 0.018), [[-0.11, y - 0.03, -0.11], [0.11, y + 0.03, 0.11]], 0.0118, wash(TONES.dark), quiver)
  const fur = lathe(() => 0.092, 0.19, 0.25, { round: 0.028, dent: (a, y) => 0.012 * Math.sin(a * 9 + y * 30) })
  mould(statue, 'hair.quiver', fur, [[-0.13, 0.16, -0.13], [0.13, 0.28, 0.13]], 0.0128, wash(ramp(0x4a3426, 0x8d7052, 0xc4a87c)), quiver)
  for (const [x, z, tall, turn] of [[-0.035, 0.03, 0.42, 0.3], [0.045, 0.02, 0.47, 1.2], [0.0, -0.045, 0.39, 2.2]]) {
    const o = [x * 1.4, tall, z * 1.4]
    mould(statue, 'wood.quiver', seg([x, 0.15, z], o, 0.01), room(0.018, [x, 0.15, z], o), 0.0085, wash(TONES.wood), quiver)
    for (const spin of [turn, turn + Math.PI / 2]) {
      const vane = within(place(o, [Math.cos(spin), 0, Math.sin(spin)]), board([[0, 0.025], [0.042, 0.045], [0.044, -0.045], [0.0, -0.09], [-0.044, -0.045], [-0.042, 0.045]], 0.0075, 0.005))
      mould(statue, 'hair.quiver', vane, room(0.07, o, add(o, [0, -0.04, 0])), 0.0098, (p, n) => mix(hex(0x8a2018), hex(0xd8543a), clamp(0.45 + stain(p, 30) + 0.3 * n[1])), quiver)
    }
  }

  // The bow: its front, where the arrow goes, is at +x.
  const bow = held(bones)
  const limb = twinY(cord([[0.004, 0, 0, 0.03], [0.02, 0.12, 0, 0.032], [0.045, 0.34, 0, 0.037], [-0.04, 0.62, 0, 0.032], [-0.2, 0.83, 0, 0.024], [-0.225, 0.95, 0, 0.018], [-0.18, 1.0, 0, 0.012]], { steps: 24 }))
  // Flat, as a plank bent by fire.
  const flat = (x, y, z) => limb(x, y, z * (1 - 0.32 * smooth(0.1, 0.35, Math.abs(y)))) + 0.004 * Math.sin(y * 34) * smooth(0.12, 0.3, Math.abs(y)) * 0.6
  mould(statue, 'wood.weapon', flat, [[-0.28, -1.04, -0.07], [0.11, 1.04, 0.07]], 0.0135, (p, n) => TONES.wood(0.42 + 0.35 * smooth(0, 0.08, p[0] + 0.02) + 0.5 * stain(p, 12) + 0.1 * n[1]), bow)
  for (const k of [1, -1]) {
    // Tips of horn, and turns of gut where wood and horn meet.
    mould(statue, 'bone.weapon', cord([[-0.19, k * 0.82, 0, 0.034], [-0.232, k * 0.94, 0, 0.03], [-0.19, k * 1.04, 0, 0.006]]), [[-0.28, Math.min(k * 0.75, k * 1.07), -0.045], [-0.13, Math.max(k * 0.75, k * 1.07), 0.045]], 0.0118, wash(TONES.bone, { up: 0.2 }), bow)
    for (const [x, y] of [[0.038, 0.24], [0.045, 0.4]]) mould(statue, 'leather.weapon', egg([x, k * y, 0], [0.05, 0.03, 0.044]), room(0.058, [x, k * y, 0]), 0.0128, (p, n) => wash(ramp(0x3a1614, 0x8a2f22, 0xb85a36))(p, n), bow)
  }
  mould(statue, 'leather.weapon', lathe((y) => 0.036 + 0.004 * Math.sin(y * 170), -0.105, 0.105, { round: 0.01 }), [[-0.05, -0.12, -0.05], [0.055, 0.12, 0.05]], 0.0098, wash(TONES.leather), bow)
  const string = seg([-0.226, -0.95, 0], [-0.226, 0.95, 0], 0.0085)
  mould(statue, 'hair.weapon', string, [[-0.245, -0.97, -0.02], [-0.207, 0.97, 0.02]], 0.0095, () => hex(0xc4b08a), bow)
  return done(statue, 'goblin-archer')
}
const twinY = (field) => (x, y, z) => field(x, Math.abs(y), z)

/** The one to hit first: old, in a robe, with the skull of a ram for a hat and a light that is not of this world. */
export function shaman() {
  const statue = new Statue()
  const bones = joints(SHAMAN)
  flesh(statue, bones, { burly: 0.86, skin: MOSS, claws: 0.05 })
  head(statue, { skin: MOSS, glint: [0xf4dcff, 0xb45cff], old: 1, warts: [[0.1, -0.07, 0.14, 0.015], [0.02, -0.03, 0.292, 0.013]] })
  ears(statue, { skin: MOSS, torn: false, rings: 3 })
  const purple = ramp(0x1c1226, 0x3a2550, 0x5e3f78, 0x8a689c)

  // A robe with deep folds, wide at the ground, and sleeves torn off.
  const fold = pleats(21, 11, { high: 0.042, from: 0.86, to: 0.45, wander: 0.35 })
  const robe = drape({
    wide: line([0.1, 0.27], [0.3, 0.235], [0.55, 0.19], [0.68, 0.168], [0.85, 0.184], [1.0, 0.196], [1.12, 0.125]),
    deep: line([0.1, 0.25], [0.3, 0.215], [0.55, 0.175], [0.68, 0.158], [0.85, 0.167], [1.0, 0.18], [1.12, 0.13]),
    lean: line([0.1, 0], [0.8, 0], [1.0, -0.028], [1.12, -0.02]), fold, low: ragged(3, 13, 0.155, 0.05), high: 1.14, open: 0.5, thick: 0.024,
  })
  const robePaint = wash(purple, { rough: 0.55, up: 0.14 })
  mould(statue, 'cloth.robe', robe, [[-0.37, 0.07, -0.35], [0.37, 1.17, 0.35]], 0.0145, (p, n) => {
    const c = mul(robePaint(p, n), 0.7 + 6.5 * fold(Math.atan2(p[0], p[2]), p[1]))
    // Dust of the road, and a hem that was embroidered once.
    const hem = smooth(0.012, 0.004, Math.abs(p[1] - 0.265 - 0.02 * Math.sin(Math.atan2(p[0], p[2]) * 9)))
    return mix(mix(c, hex(0xb98a48), 0.7 * hem), hex(0x4a3428), 0.55 * smooth(0.28, 0.12, p[1]))
  })
  const girdle = drape({ wide: () => 0.204, deep: () => 0.194, low: 0.625, high: 0.675, thick: 0.03, round: 0.016, fold: (a) => 0.006 * Math.sin(a * 16) })
  mould(statue, 'leather.belt', girdle, [[-0.23, 0.6, -0.22], [0.23, 0.7, 0.22]], 0.0128, wash(ramp(0x4a3018, 0x8f6432, 0xc89a54), { up: 0.2 }))
  // What hangs from it: a tongue of hide with signs, and gourds.
  const apron = within(place([0, 0.47, 0.232], [0, 0.18, 1]), board([[-0.075, 0.17], [0.075, 0.17], [0.09, -0.12], [0.045, -0.19], [0.0, -0.14], [-0.05, -0.2], [-0.088, -0.11]], 0.014, 0.01))
  mould(statue, 'leather.front', apron, [[-0.11, 0.24, 0.14], [0.11, 0.67, 0.31]], 0.0125, (p, n) => {
    const y = p[1] - 0.47
    const sign = Math.min(Math.abs(hypot(p[0], y - 0.02) - 0.042) - 0.007, Math.max(Math.abs(p[0]) - 0.006, Math.abs(y + 0.05) - 0.05))
    return mix(wash(TONES.leather, { up: 0.1 })(p, n), hex(0xe8d2a0), 0.8 * smooth(0.004, -0.002, sign))
  })
  for (const [x, y, z, r] of [[0.185, 0.555, 0.08, 0.05], [-0.16, 0.56, 0.12, 0.036]]) {
    mould(statue, 'leather.belt', blend(0.02, egg([x, y, z], [r, r * 1.1, r]), seg([x, y, z], [x * 0.95, y + r * 1.9, z], r * 0.34, r * 0.24)), room(r * 1.3, [x, y, z], [x, y + r * 1.6, z]), 0.0118, wash(ramp(0x3c2114, 0x8a4a22, 0xc07c3a), { up: 0.35 }))
  }

  // Feathers and bones around its neck: from above, the widest thing it wears.
  const random = dice(77)
  const feather = (a, r, y, long, tilt, colors) => {
    const out = [Math.sin(a), 0, Math.cos(a)]
    const o = [out[0] * r, y, out[2] * r * 0.9 - 0.02]
    const at = place(o, unit(add([0, 1, 0], out, tilt)), unit(add(out, [0, -1, 0], tilt)))
    const shape = board([[-0.02, -0.03], [0.02, -0.03], [0.046, long * 0.45], [0.036, long * 0.8], [0.0, long], [-0.036, long * 0.8], [-0.046, long * 0.45]], 0.011, 0.009)
    const bent = (x, y, z) => blended(shape, x, y, z + 0.9 * y * y - 0.25 * Math.abs(x)) * 0.85
    mould(statue, 'hair.collar', bent, [[-0.06, -0.05, -0.09], [0.06, long + 0.02, 0.05]], 0.0135, (p, n) => mix(mul(colors(0.5 + 0.8 * stain(p, 24) + 0.2 * n[2]), 1), NIGHT, 0.75 * smooth(long * 0.68, long * 0.82, p[1]) + 0.4 * smooth(0.009, 0.004, Math.abs(p[0]))), at)
  }
  const blended = (shape, x, y, z) => Math.min(shape(x, y, z), seg([0, -0.02, 0.008], [0, 0.17, 0.008], 0.009, 0.005)(x, y, z))
  const [red, tawny] = [ramp(0x4a1414, 0x9a2c20, 0xd05c34), ramp(0x5a3a1c, 0xae7a34, 0xe2b45e)]
  for (let i = 0; i < 13; i++) feather((i / 13) * Math.PI * 2 + 0.24, 0.17, 1.07, 0.2 + random(-0.02, 0.03), 0.55, i % 2 ? red : tawny)
  mould(statue, 'hair.collar', (x, y, z) => blend(0.02, (a, b, c) => hypot(hypot(a / 1.1, (c + 0.02) / 1.02) - 0.122, b - 1.115) - 0.042 - 0.008 * Math.sin(Math.atan2(a, c) * 11))(x, y, z), [[-0.21, 1.05, -0.21], [0.21, 1.18, 0.18]], 0.0135, wash(ramp(0x3a2a22, 0x7c6450, 0xb59c7c), { up: 0.25 }))

  // The skull: its snout is over the brow of who wears it.
  const bone = blend(0.035,
    egg([0, 0.158, -0.045], [0.138, 0.085, 0.155]),
    cord([[0, 0.17, 0.05, 0.085], [0, 0.158, 0.15, 0.062], [0, 0.128, 0.245, 0.044], [0, 0.1, 0.285, 0.032]]),
    twin(seg([0.075, 0.17, 0.085], [0.13, 0.175, 0.0], 0.034, 0.04)), twin(egg([0.12, 0.205, -0.05], [0.05, 0.045, 0.055])))
  const hollows = carve(0.012, bone, twin(egg([0.088, 0.178, 0.1], [0.034, 0.027, 0.036])), twin(seg([0.016, 0.12, 0.3], [0.02, 0.155, 0.24], 0.011, 0.007)), egg([0, 0.05, -0.05], [0.15, 0.12, 0.17]))
  const cracked = marked(hollows, [[[[0.0, 0.245, 0.03], [0.02, 0.25, -0.04], [-0.01, 0.245, -0.11]], 0.01, -0.008], [[[-0.05, 0.235, -0.01], [-0.085, 0.225, -0.07]], 0.01, -0.007], [[[0, 0.22, 0.12], [0, 0.19, 0.2]], 0.012, -0.007]])
  mould(statue, 'bone.head', cracked, [[-0.19, 0.04, -0.24], [0.19, 0.27, 0.34]], 0.0112, (p, n) => TONES.bone(0.62 + 0.2 * n[1] + 0.45 * stain(p, 11) - 0.3 * smooth(0.1, 0.28, Math.abs(p[2] + 0.05))), HEAD)
  for (const k of [1, -1]) {
    mould(statue, 'glow.head', egg([k * 0.086, 0.176, 0.09], [0.02, 0.017, 0.022]), room(0.03, [k * 0.086, 0.176, 0.09]), 0.009, shining(0xf6e4ff, 0xa148ff), HEAD)
    // Horns that go back, out, and come forward again, all in rings.
    const horn = cord([[k * 0.12, 0.205, -0.055, 0.06], [k * 0.2, 0.275, -0.125, 0.058], [k * 0.305, 0.27, -0.15, 0.052], [k * 0.365, 0.19, -0.08, 0.042], [k * 0.36, 0.13, 0.02, 0.03], [k * 0.315, 0.12, 0.1, 0.006]],
      { steps: 22, rough: (u) => 0.0065 * Math.sin(u * 82) * smooth(1, 0.8, u) })
    mould(statue, 'horn.head', horn, room(0.07, [k * 0.1, 0.09, -0.18], [k * 0.38, 0.29, 0.11]), 0.0122, (p, n) => ramp(0x2a1c1a, 0x5f4636, 0x937353, 0xc0a37c)(0.42 + 0.22 * n[1] + 0.6 * stain(p, 14) + 0.3 * smooth(0, 0.1, p[2])), HEAD)
  }
  // A beard of four hairs.
  const hoar = (u) => mix(hex(0x6d6358), hex(0xd8d0bc), clamp(0.3 + u * 0.7))
  for (const [x, long, wide] of [[0, 0.21, 0.03], [0.036, 0.14, 0.024], [-0.036, 0.155, 0.024]]) {
    lock(statue, 'hair.beard', [[x, 1.225, 0.185], [x * 1.4, 1.225 - long * 0.5, 0.235], [x * 0.7, 1.225 - long, 0.215]], [0, 0.1, 1], wide, hoar, { rows: 5, flat: 0.7, root: 0.8 })
  }

  // A staff that was a root, and still holds what it found under the ground.
  const staff = held(bones)
  const root = cord([[0.02, -0.82, 0, 0.026], [-0.02, -0.5, 0.012, 0.034], [0.012, -0.12, 0, 0.031], [0, 0.12, 0, 0.032], [-0.03, 0.42, -0.012, 0.038], [0.0, 0.72, 0, 0.056]], { steps: 24, rough: (u) => 0.004 * Math.sin(u * 60) })
  const claws = [0, 1, 2, 3].map((i) => {
    const a = (i / 4) * Math.PI * 2 + 0.4
    const [c, s] = [Math.cos(a), Math.sin(a)]
    const tall = [1.17, 1.08, 1.2, 1.05][i]
    return cord([[0, 0.66, 0, 0.044], [c * 0.13, 0.78, s * 0.13, 0.042], [c * 0.165, 0.94, s * 0.165, 0.036], [c * 0.06, tall, s * 0.06, 0.014]], { rough: (u) => 0.003 * Math.sin(u * 40) })
  })
  mould(statue, 'wood.weapon', blend(0.03, root, ...claws), [[-0.22, -0.86, -0.22], [0.22, 1.23, 0.22]], 0.015, (p, n) => mix(TONES.wood(0.42 + 0.14 * n[1] + 0.7 * stain(p, 13)), hex(0x8a4cd0), 0.45 * smooth(0.22, 0.08, Math.hypot(p[0], p[1] - 0.92, p[2]))), staff)
  const crystal = meet(0.004, ...[0, 1, 2, 3, 4, 5].map((i) => {
    const a = (i / 6) * Math.PI * 2
    return under([Math.cos(a) * 0.082, 0.9, Math.sin(a) * 0.082], [Math.cos(a), i % 2 ? 0.3 : -0.22, Math.sin(a)])
  }), ...[0, 1, 2].flatMap((i) => {
    const a = (i / 3) * Math.PI * 2 + 0.5
    return [under([Math.cos(a) * 0.05, 1.03, Math.sin(a) * 0.05], [Math.cos(a), 0.55, Math.sin(a)]), under([Math.cos(a) * 0.05, 0.78, Math.sin(a) * 0.05], [Math.cos(a), -0.7, Math.sin(a)])]
  }))
  mould(statue, 'glow.weapon', crystal, [[-0.12, 0.66, -0.12], [0.12, 1.16, 0.12]], 0.0135, (_, n) => mix(hex(0x6a22d8), hex(0xf0d0ff), smooth(-0.5, 0.9, n[0] * 0.5 + n[1] * 0.5 + n[2] * 0.4)), staff)
  for (const [y, a, long] of [[0.5, 0.6, 0.18], [0.46, 2.6, 0.15]]) {
    const o = [Math.cos(a) * 0.026, y, Math.sin(a) * 0.026]
    mould(statue, 'hair.weapon', cord([[...o, 0.022], [o[0] * 2.4, y - long * 0.45, o[2] * 2.4, 0.034], [o[0] * 2.2, y - long, o[2] * 2.2, 0.008]]), room(0.07, o, [o[0] * 1.7, y - long, o[2] * 1.7]), 0.0118, wash(red), staff)
  }
  mould(statue, 'leather.weapon', lathe((y) => 0.04 + 0.004 * Math.sin(y * 150), -0.12, 0.12, { round: 0.01 }), [[-0.055, -0.14, -0.055], [0.055, 0.14, 0.055]], 0.0105, wash(TONES.dark), staff)
  return done(statue, 'goblin-shaman')
}
