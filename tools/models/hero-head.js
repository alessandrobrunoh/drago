/**
 * The head of the hero of `docs/designs/reference-hero.png`: face, hair and scarf.
 *
 * The face is an outline (how wide, how far forward at each height) on which nose, lids
 * and mouth are set. The hair is a few big locks, those of the front drawn one by one.
 * The scarf is a section that changes while it goes round the neck.
 */
import { HEAD, NECK } from './hero-pose.js'
import {
  C, add, across, blend, carve, clamp, cross, dot, egg, hex, melt, mix, mul, noise, onto, outside,
  place, seg, size, smooth, sub, turned, uniform, unit, way, WORLD,
} from './sculpt.js'

export const both = (make) => [make(-1), make(1)]
/** Like `Math.max`, with a rounded edge `k` wide. */
export const meet = (a, b, k) => -melt(-a, -b, k)
export const bump = (v, wide) => Math.exp(-((v / wide) ** 2))

/**
 * A smooth line through `[where, value]` pairs that never swings past them.
 * With `sharp` it reaches its ends still sloping, so that its mirror makes a V.
 */
export function line(keys, sharp = false) {
  const last = keys.length - 1
  const rise = (i) => (keys[i + 1][1] - keys[i][1]) / (keys[i + 1][0] - keys[i][0])
  const slant = keys.map((_, i) => {
    if (i === 0 || i === last) return sharp ? rise(Math.min(i, last - 1)) : 0
    const [a, b] = [rise(i - 1), rise(i)]
    return a * b <= 0 ? 0 : (2 * a * b) / (a + b)
  })
  return (v) => {
    if (v <= keys[0][0]) return keys[0][1]
    for (let i = 1; i <= last; i++) {
      const [[a, from], [b, to]] = [keys[i - 1], keys[i]]
      if (v > b) continue
      const [w, t] = [b - a, (v - a) / (b - a)]
      return from + (to - from) * t * t * (3 - 2 * t) + w * t * (1 - t) * ((1 - t) * slant[i - 1] - t * slant[i])
    }
    return keys[last][1]
  }
}

// ---------------------------------------------------------------- the face

/** The features sit a little higher than the middle of the head. */
const HIGHER = 0.005
export const FACE = { ...HEAD, o: add(HEAD.o, HEAD.y, HIGHER) }

/** Half as wide as the face is, and how far forward, at each height. */
const WIDE = line([[-0.106, 0.026], [-0.098, 0.038], [-0.086, 0.051], [-0.07, 0.062], [-0.045, 0.0705], [-0.01, 0.0765],
  [0.03, 0.079], [0.065, 0.078], [0.1, 0.073], [0.14, 0.05]])
const FRONT = line([[-0.106, 0.077], [-0.094, 0.088], [-0.078, 0.0925], [-0.058, 0.0885], [-0.036, 0.093], [-0.01, 0.09],
  [0.03, 0.084], [0.05, 0.088], [0.07, 0.087], [0.1, 0.078], [0.14, 0.045]])
const MIDDLE = 0.008
export const SKULL = egg([0, 0.045, -0.022], [0.081, 0.098, 0.102])
export const EYE = [0.0385, 0.0345, 0.0545]
export const BALL = 0.0205

/** Boxy sections, so that the cheek turns to the side in one clear edge. */
export const mask = (x, y, z) => {
  const [w, d] = [WIDE(y), z > MIDDLE ? FRONT(y) - MIDDLE : 0.05]
  const [a, b] = [Math.abs(x) / w, Math.abs(z - MIDDLE) / d]
  const k = (a ** 2.5 + b ** 2.5) ** 0.4
  if (k < 0.05) return -0.03
  const steep = Math.hypot((a / k) ** 1.5 / w, (b / k) ** 1.5 / d)
  return meet(((k - 1) / steep) * 0.86, Math.max(y - 0.14, (y + 0.1) * -0.92 + (z - 0.076) * -0.39), 0.014)
}

const RIDGE = line([[-0.018, 0.094], [-0.0115, 0.106], [-0.004, 0.112], [0.004, 0.11], [0.03, 0.0965], [0.045, 0.0905], [0.062, 0.084]])
const BRIDGE = line([[-0.016, 0.009], [-0.004, 0.008], [0.012, 0.006], [0.035, 0.0058], [0.055, 0.009]])
/** A straight nose: a narrow plane in front, two flat sides, cut under the tip. */
const nose = (x, y, z) => {
  const front = z - RIDGE(y)
  const side = (Math.abs(x) - BRIDGE(y) + front * 0.4) * 0.92
  return meet(meet(front, side, 0.005), Math.max((-0.0125 - y) * 0.9 + (z - 0.1) * 0.25, y - 0.064, 0.05 - z), 0.004)
}

/** The gap between the lids: straight above, round below, higher at its outer end. */
const gap = (s) => (x, y, z) => {
  const t = (x * s - 0.0175) / 0.043
  const bow = Math.max(t * (1 - t) * 4, -0.6)
  const base = 0.0315 + 0.005 * t
  return Math.max(y - base - 0.0032 * bow, base - 0.0072 * bow - y, 0.05 - z) * 0.9
}

/** How high the line of the mouth is: firm, a little down at its corners. */
const lipLine = (x) => -0.0385 - 0.0034 * (x / 0.03) ** 2
/** What the mouth adds to the skin: a dark line, two flat lips, the hollow under them. */
const lips = (x, y) => {
  const [side, v] = [Math.abs(x), y - lipLine(x)]
  return 0.0036 * bump(v, 0.0024) * smooth(0.038, 0.018, side)
    - 0.0014 * bump(v - 0.0055, 0.004) * smooth(0.03, 0.006, side)
    - 0.0008 * bump(v + 0.007, 0.0045) * smooth(0.028, 0.006, side)
    + 0.0026 * bump(v + 0.0175, 0.007) * smooth(0.032, 0.006, side)
}

export function face(statue, paint = skin) {
  const mass = blend(0.022, blend(0.03, SKULL, mask), egg([0, -0.083, 0.071], [0.029, 0.018, 0.0205]))
  const hollow = carve(0.014, mass, ...both((s) => egg([s * 0.04, 0.033, 0.094], [0.027, 0.0135, 0.02])))
  const browed = blend(0.009, hollow, nose,
    // The brow hangs over the eye like a roof and goes down to the nose.
    ...both((s) => {
      const [low, high] = [seg([s * 0.011, 0.0455, 0.0865], [s * 0.035, 0.0515, 0.084], 0.0076, 0.0088), seg([s * 0.035, 0.0515, 0.084], [s * 0.0615, 0.0605, 0.061], 0.0088, 0.0074)]
      return (x, y, z) => Math.min(low(x, y, z), high(x, y, z))
    }),
    egg([0, -0.0035, 0.1025], [0.0112, 0.0088, 0.0098]),
    ...both((s) => egg([s * 0.0138, -0.0055, 0.0935], [0.0078, 0.008, 0.0115])))
  const lids = blend(0.004, browed, ...both((s) => egg([s * EYE[0], EYE[1], EYE[2]], [BALL + 0.005, BALL + 0.0036, BALL + 0.004])))
  const open = carve(0.003, lids, ...both(gap))
  const mouth = (x, y, z) => {
    const d = open(x, y, z)
    return z > 0.05 && y < -0.02 && y > -0.08 && d < 0.02 ? d + lips(x, y) : d
  }
  // Two strong cords come down from the ears, with a hollow between them.
  const neck = blend(0.009,
    carve(0.02, seg([0, -0.06, -0.03], [0, -0.28, -0.037], 0.0595, 0.064), seg([0, -0.13, 0.047], [0, -0.22, 0.05], 0.022, 0.012)),
    ...both((s) => seg([s * 0.055, -0.05, -0.02], [s * 0.017, -0.215, 0.036], 0.0165, 0.0135)),
    ...both((s) => seg([s * 0.03, -0.12, -0.055], [s * 0.13, -0.235, -0.055], 0.042, 0.04)))
  const field = blend(0.01, mouth, neck)

  statue.sculpt('skin', field, [
    [-0.165, 0.0125, -0.09, 0.003, 0.09, 0.0125, 0.165],
    [-0.25, 0.013, -0.114, 0.005, -0.058, 0.0023, -0.028, 0.0032, 0.016, 0.0023, 0.06, 0.008, 0.13],
    [-0.13, 0.0125, -0.03, 0.0065, 0.03, 0.0035, 0.118],
  ], paint, FACE)
  return field
}

export function skin([x, y, z], n) {
  const side = Math.abs(x)
  const spot = (cx, cy, cz, r) => 1 - smooth(r * 0.25, r, Math.hypot(side - cx, y - cy, z - cz))
  let c = mix(C.skin, C.skinLight, 0.55 * smooth(0.1, 0.9, n[1] * 0.5 + n[2] * 0.55))
  c = mix(c, C.skinRed, 0.45 * spot(0.05, -0.008, 0.07, 0.036) + 0.5 * spot(0, -0.012, 0.115, 0.022))
  c = mix(c, C.skinDark, 0.6 * spot(0.0385, 0.036, 0.078, 0.026))
  // The shadow of a beard, and that of the jaw on the neck.
  c = mix(c, mix(C.skinDark, C.steelDark, 0.4), 0.22 * smooth(-0.02, -0.06, y) * smooth(-0.02, 0.03, z))
  c = mix(c, C.skinDark, 0.7 * smooth(-0.104, -0.13, y))
  if (z > 0.06) {
    const v = y - lipLine(x)
    c = mix(c, C.lip, 0.6 * smooth(0.0105, 0.006, Math.abs(v + 0.0005)) * smooth(0.03, 0.02, side))
    c = mix(c, C.hairDark, 0.75 * bump(v, 0.0017) * smooth(0.034, 0.026, side))
  }
  return c
}

/** The ball in rings: white, a dark border sunk in it, the iris, the hole of the pupil. */
export function eye(statue, s, [inner, outer] = [hex(0x5a2c12), hex(0xb0702e)]) {
  const at = place(outside(FACE, [s * EYE[0], EYE[1], EYE[2]]), turned(HEAD, [s * -0.03, -0.05, 1]), HEAD.y)
  const iris = 0.4
  const rings = [
    [0.001, -0.0024, C.black], [0.15, -0.0022, C.black], [0.17, -0.0002, C.black], [0.2, 0.0002, inner],
    [0.34, 0.0001, outer], [iris - 0.03, -0.0004, hex(0x2a140d)], [iris, -0.0013, hex(0x1a0c0a)],
    [iris + 0.05, 0, C.white], [0.6, 0, C.white], [0.85, 0, C.white], [1.15, 0, C.skinDark], [1.35, 0, C.skinDark],
  ]
  const sides = statue.rough ? 12 : 26
  const [points, normals, colors, faces] = [[], [], [], []]
  rings.forEach(([r, lift, color], i) => {
    const [before, after] = [rings[Math.max(i - 1, 0)], rings[Math.min(i + 1, rings.length - 1)]]
    const lean = (after[1] - before[1]) / ((after[0] - before[0]) * BALL)
    for (let j = 0; j < sides; j++) {
      const turn = (j / sides) * Math.PI * 2
      const [a, b] = [Math.cos(turn), Math.sin(turn)]
      const out = [Math.sin(r) * a, Math.sin(r) * b, Math.cos(r)]
      const along = [Math.cos(r) * a, Math.cos(r) * b, -Math.sin(r)]
      points.push(outside(at, mul(out, BALL + lift)))
      normals.push(turned(at, unit(add(out, along, -lean))))
      // The upper lid throws its shadow on the eye; the iris is lighter below.
      const shade = r < iris ? 1 - 0.45 * smooth(-0.4, 0.8, b) : 1 - 0.55 * smooth(0, 0.3, r * b)
      colors.push(mul(color, shade))
      if (i + 1 < rings.length) {
        const [p, q] = [i * sides + j, i * sides + ((j + 1) % sides)]
        faces.push([p, q, q + sides], [p, q + sides, p + sides])
      }
    }
  })
  statue.put('eye', points, normals, colors, faces)
}

/** Brow and lashes: hair that lies on the skin. */
export function brow(statue, field, s, tones = HAIR) {
  const lay = (points, off) => points.map(([x, y, z]) => onto(field, [s * x, y, z], [0, 1, 0], off).o)
  tress(statue, lay([[0.0095, 0.0445, 0.1], [0.025, 0.0478, 0.1], [0.044, 0.0545, 0.092], [0.066, 0.063, 0.066]], 0.0003),
    0.0078, { out: [s * 0.3, 0.2, 1], thick: 0.26, root: 0.62, peak: 0.3, ridge: 0.2 * s, groove: 0, rows: 9, dark: 0.5, solid: false, at: FACE, tones })
  const lash = Array.from({ length: 6 }, (_, i) => {
    const t = i / 5
    const [x, y] = [0.0175 + 0.0445 * t, 0.0328 + 0.0055 * t + 0.0128 * t * (1 - t)]
    const deep = Math.sqrt(Math.max((BALL + 0.0032) ** 2 - (x - EYE[0]) ** 2 - (y - EYE[1]) ** 2, 1e-5))
    return [s * x, y, EYE[2] + deep]
  })
  tress(statue, lash, 0.0018, { out: [0, 0, 1], thick: 0.8, root: 0.7, groove: 0, rows: 8, dark: 1, solid: false, at: FACE })
}

export function ear(statue, s, tint = (color) => color) {
  const at = place(outside(HEAD, [s * 0.0875, -0.003, -0.014]), turned(HEAD, [s * 0.72, -0.05, 0.7]), turned(HEAD, [s * 0.45, 1, -0.16]))
  // Its inner border is on the side of the face.
  const f = -s
  const shell = blend(0.006, egg([0, 0.006, -0.004], [0.0205, 0.033, 0.0085]), egg([f * 0.004, -0.028, -0.002], [0.0105, 0.0145, 0.0075]),
    seg([f * 0.012, -0.012, -0.01], [f * 0.012, 0.014, -0.01], 0.012))
  const rim = (x, y, z) => {
    const r = Math.hypot(x / 0.0175, (y - 0.0075) / 0.0295)
    const gone = smooth(0.2, 0.9, f * x / 0.0175 - y * 6) * 0.006
    return Math.hypot((r - 1) * 0.0205, z - 0.0035) - 0.0042 + gone
  }
  const field = blend(0.003, carve(0.004, shell, egg([f * 0.002, 0.002, 0.0065], [0.0112, 0.021, 0.0085])), rim,
    seg([-f * 0.006, 0.013, 0.001], [-f * 0.0055, -0.012, 0.001], 0.0036), egg([f * 0.0125, -0.007, 0.002], [0.004, 0.0062, 0.0055]))
  statue.sculpt('skin', field, uniform([-0.028, -0.047, -0.016], [0.028, 0.044, 0.012], 0.0034), ([x, y, z], n) => {
    const c = mix(C.skin, C.skinRed, 0.5 + 0.2 * smooth(0.01, 0.04, Math.abs(y)))
    return tint(mix(c, C.skinDark, 0.6 * smooth(0.002, -0.004, z) * smooth(0.2, 0.8, n[2])))
  }, at)
}

// ---------------------------------------------------------------- the hair

/** The colour of hair at the root, of most of it, and on the ridge of a lock. */
export const HAIR = [C.hairDark, C.hair, C.hairLight]
/** The volume of the hair, on which the locks lie. */
export const TUFT = [0, 0.075, -0.033]
export const TUFTED = [0.101, 0.124, 0.112]
/** A point over that volume, in millimetres: `turn` from the front, `rise` from the side. */
export function over(turn, rise, lift) {
  const [a, e] = [(turn * Math.PI) / 180, (rise * Math.PI) / 180]
  const n = [Math.sin(a) * Math.cos(e), Math.sin(e), Math.cos(a) * Math.cos(e)]
  return n.map((v, i) => TUFT[i] * 1000 + v * (TUFTED[i] * 1000 + lift))
}

/**
 * A thick lock with a clear ridge and two grooves, pointed at its end. `points` are in
 * the head. `wide` is half its width where it is widest, at `peak`; `thick` its height
 * for each metre of width.
 */
export function tress(statue, points, wide, { out, thick = 0.58, root = 0.7, peak = 0.4, ridge = 0.2, groove = 0.2, rows = 13, dark = 0, solid = true, at = HEAD, tones = HAIR } = {}) {
  const { rough } = statue
  const [top, under] = rough ? [5, 1] : [groove ? 13 : 7, 4]
  const spine = way(points, rough ? Math.max(4, Math.round(rows / rough / 1.2)) : rows).map(({ u, p, t }) => {
    const up = across(out ?? sub(p, TUFT), t)
    const w = wide * (u < peak ? root + (1 - root) * smooth(root < 0.3 ? 0 : -0.3 * peak, peak, u) : Math.max(1 - ((u - peak) / (1 - peak)) ** 1.8, 0.02))
    return { u, p, up, side: cross(t, up), w, h: w * thick }
  })
  const section = (u) => {
    const deep = groove * smooth(0.02, 0.25, u) * smooth(1, 0.7, u)
    const above = Array.from({ length: top }, (_, i) => {
      const a = -Math.cos((Math.PI * i) / (top - 1))
      const rise = (a < ridge ? (a + 1) / (ridge + 1) : (1 - a) / (1 - ridge)) ** 0.6
      return [a, rise - deep * bump(a - ridge + 0.55, 0.2) - deep * 0.7 * bump(a - ridge - 0.42, 0.16)]
    })
    const below = Array.from({ length: under }, (_, i) => {
      const a = Math.cos((Math.PI * (i + 1)) / (under + 1))
      return [a, -0.5 * Math.sqrt(1 - a * a)]
    })
    return [...above, ...below]
  }
  const rings = spine.map(({ u, p, up, side, w, h }) =>
    section(u).map(([a, b]) => outside(at, add(add(p, side, a * w), up, b * h))))
  statue.loft('hair', rings, (u, v) => {
    const a = (v * (top + under)) / (top - 1)
    const high = a < 1 ? Math.sin(Math.PI * a) : 0
    const c = mix(tones[0], tones[1], clamp(0.35 + 0.5 * high + 0.35 * u))
    return mix(mix(c, tones[2], 0.4 * high * smooth(0.15, 0.8, u)), tones[0], dark)
  })
  if (solid) statue.solids.push(leaf(spine))
}

/** The field of a lock, a little thinner than it is: only to know what it shades and hides. */
function leaf(spine) {
  const some = spine.filter((_, i) => i % 2 === 0 || i === spine.length - 1)
  const [low, high] = [Math.min, Math.max].map((pick, k) => [0, 1, 2].map((e) => pick(...some.map(({ p, w }) => p[e] + (k ? w : -w)))))
  const field = (x, y, z) => {
    let best = 1
    for (let i = 1; i < some.length; i++) {
      const [a, b] = [some[i - 1], some[i]]
      const [d, l] = [sub(b.p, a.p), sub([x, y, z], a.p)]
      const t = clamp(dot(l, d) / dot(d, d))
      const from = add(l, d, -t)
      const [w, h] = [(a.w + (b.w - a.w) * t) * 0.85, (a.h + (b.h - a.h) * t) * 0.6]
      const k = Math.hypot(dot(from, a.side) / w, dot(from, a.up) / h, dot(from, d) / size(d) / h)
      best = Math.min(best, k > 1 ? Math.hypot(...from) * (1 - 1 / k) : (k - 1) * h)
    }
    return best
  }
  return { at: HEAD, field, low, high }
}

/** The locks one can count in the picture, in millimetres, from the root to the tip. */
export const FRONT_LOCKS = [
  // Behind the others: the crown, up and back.
  [{ wide: 27, root: 0.8, peak: 0.5, ridge: 0.35 }, [-46, 138, 50], [-50, 174, 28], [-46, 193, -4], [-30, 184, -62]],
  [{ wide: 28, root: 0.8, peak: 0.5, ridge: 0.35 }, [32, 146, 52], [40, 186, 28], [46, 199, -6], [46, 184, -66]],
  [{ wide: 29, root: 0.8, peak: 0.5, ridge: 0.35 }, [-18, 142, 58], [-10, 188, 34], [0, 207, -4], [8, 194, -66]],
  [{ wide: 27, root: 0.8, peak: 0.5 }, [58, 150, 34], [74, 174, 10], [83, 174, -30], [78, 150, -80]],
  [{ wide: 27, root: 0.8, peak: 0.5 }, [-56, 142, 32], [-76, 162, 0], [-84, 156, -46], [-76, 130, -92]],
  // Left of the picture: two that fly out, and in front of them the great one that falls on the temple.
  [{ wide: 28, root: 0.7, ridge: 0.35 }, [-20, 126, 54], [-64, 150, 44], [-102, 147, 23], [-128, 138, 10], [-150, 142, 0]],
  [{ wide: 26, root: 0.45, peak: 0.45, ridge: -0.1 }, [-6, 108, 74], [-18, 146, 70], [-40, 170, 52], [-68, 179, 36], [-93, 195, 24]],
  [{ wide: 23, root: 0.4, peak: 0.6, ridge: -0.35, groove: 0.08 }, [-4, 106, 75], [-42, 135, 77], [-80, 126, 61], [-96, 97, 45], [-97, 61, 37]],
  // Right: those that fall and fly out, then the great one that rises.
  [{ wide: 18 }, [58, 130, 54], [98, 119, 38], [124, 118, 26], [147, 131, 16]],
  [{ wide: 23, ridge: 0.35 }, [72, 114, 26], [112, 96, 16], [138, 87, 8], [161, 93, 0]],
  [{ wide: 21, peak: 0.45, ridge: 0.35, groove: 0.08 }, [36, 122, 68], [80, 115, 61], [101, 85, 46], [100, 40, 35]],
  [{ wide: 28, root: 0.2, peak: 0.52, ridge: -0.3, groove: 0.1 }, [5, 93, 77], [38, 135, 80], [78, 163, 56], [104, 168, 18], [106, 148, -22]],
  // The middle.
  [{ wide: 26, root: 0.2, peak: 0.5, ridge: -0.4, groove: 0.1 }, [0, 95, 77], [5, 139, 82], [23, 171, 62], [46, 190, 22], [54, 184, -40]],
  // What shows behind the ears.
  [{ wide: 21 }, [82, 86, -10], [106, 70, -14], [122, 50, -18], [132, 29, -20]],
  [{ wide: 20 }, [-84, 122, 8], [-106, 106, 0], [-118, 82, -6], [-127, 54, -10]],
  [{ wide: 18 }, [-88, 72, -10], [-106, 58, -14], [-116, 44, -17], [-125, 29, -18]],
]
/** Over the volume of the hair: width, then turn and rise at the root and at the tip, and how far the tip stands out. */
export const SIDE_LOCKS = [
  [14, 112, -36, 142, -68, 5], [16, 116, -14, 150, -58, 9], [13, 60, 4, 82, -17, 3], [15, 104, -8, 140, -44, 8], [16, 74, 2, 122, -18, 9], [17, 60, 20, 116, 2, 10], [20, 58, 44, 116, 20, 14],
]
export const BACK_LOCKS = [
  // From the nape up, so that each row covers the roots of the one below.
  [16, 146, -20, 160, -62, 9], [18, 174, -16, 182, -68, 8], [15, 208, -20, 204, -60, 10],
  [22, 132, 10, 150, -30, 18], [25, 158, 8, 172, -48, 14], [21, 190, 4, 200, -34, 19], [23, 222, 10, 224, -42, 13],
  [26, 116, 40, 136, 0, 22], [31, 146, 42, 160, -22, 18], [27, 184, 36, 198, -6, 24], [30, 214, 44, 226, -18, 17], [24, 244, 36, 244, -2, 18],
  [31, 122, 74, 146, 26, 26], [34, 176, 78, 184, 4, 22], [30, 236, 70, 228, 22, 26],
]

/** The hair that lies on the skull, without its locks. */
export function cap(statue, tones = HAIR) {
  // Where the forehead, the temples and the nape begin.
  const edge = (y) => (y > 0.07 ? 0.05 + (y - 0.07) * 0.6 : y > -0.004 ? 0.03 + (y + 0.004) * 0.27 : -0.045 + (y + 0.07) * 0.9)
  const region = (x, y, z) => Math.max((z - edge(y)) * 0.8, -0.07 - y,
    0.024 - Math.hypot((y + 0.004) * 0.8, z + 0.014) - Math.max(0, 0.06 - Math.abs(x)))
  const scalp = blend(0.03, SKULL, egg([0, -0.02, -0.048], [0.066, 0.06, 0.056]), mask)
  const tuft = egg(TUFT, TUFTED)
  const lying = (x, y, z) => {
    const r = region(x, y, z)
    if (r > 0.05) return r
    const d = scalp(x, y - HIGHER, z)
    return Math.max(meet(melt(d - 0.006, tuft(x, y, z) + 0.004, 0.02), r, 0.012), -d - 0.012)
  }
  statue.sculpt('hair', lying, uniform([-0.106, -0.08, -0.15], [0.106, 0.2, 0.1], 0.0062), ([x, y, z]) =>
    mix(tones[0], tones[1], 0.35 + 0.3 * noise(x * 90, y * 25, z * 40) + 0.2 * smooth(0, 0.12, y)), HEAD)
}

export function hair(statue, tones = HAIR) {
  cap(statue, tones)
  const lay = ({ wide, ...options }, points) => tress(statue, points.map((p) => mul(p, 0.001)), wide * 0.001, { tones, ...options })
  const lie = ([wide, turn, rise, toTurn, toRise, lift], s, options) => lay({ wide, ...options }, [0, 0.35, 0.7, 1].map((t) =>
    over(s * (turn + (toTurn - turn) * t), rise + (toRise - rise) * t, [-7, 6, 10, lift][Math.round(t * 3)])))
  BACK_LOCKS.forEach((lock, i) => lie(lock, 1, { rows: 9, thick: 0.5, root: 0.85, ridge: i % 2 ? 0.2 : -0.2 }))
  for (const s of [-1, 1]) SIDE_LOCKS.forEach((lock) => lie(lock, s, { rows: 9, thick: 0.45, root: 0.8, ridge: s * -0.2 }))
  FRONT_LOCKS.forEach(([options, ...points]) => lay(options, points))
}

// ---------------------------------------------------------------- the scarf

export const DEGREE = Math.PI / 180

/**
 * Cloth around the neck: a closed section `[far from the neck, height]` for some angles
 * from 0, the front, to 180, the nape. Its corners are the ridges and the valleys of the
 * folds, so a fold goes where its corner goes. For each corner `soft` says how round it
 * is (0 to 0.5), `shift` how many degrees aside its lowest point is, to break the
 * symmetry, `vee` if it comes to the front in a V. `sway` lifts one side of the back.
 */
export function wrap(statue, keys, { soft, shift = [], vee = [], tears = [], torn = [], sway = 0, color }) {
  const count = keys[0][1].length
  const lines = Array.from({ length: count }, (_, i) => [0, 1].map((e) => line(keys.map(([a, s]) => [a, s[i][e]]), e === 1 && vee.includes(i))))
  const corners = (angle) => {
    const tear = tears.reduce((sum, [at, wide, deep]) => sum + deep * Math.max(0, 1 - Math.abs(angle - at) / wide), 0)
    return lines.map(([r, y], i) => {
      const from = Math.abs(((angle + (shift[i] ?? 0) * bump(angle, 45) + 540) % 360) - 180)
      return [r(from), y(from) + sway * Math.sin((angle + i * 9) * DEGREE) * smooth(40, 110, from) + (torn.includes(i) ? tear : 0)]
    })
  }
  const step = statue.rough ? 9 : 4
  const angles = Array.from({ length: 360 / step }, (_, i) => i * step - 180)
  for (const [at, wide] of tears) angles.push(at - wide, at, at + wide)
  angles.sort((a, b) => a - b)
  const turns = angles.filter((a, i) => i === 0 || a - angles[i - 1] > 0.6)

  // Each corner becomes three points, so that it can be round or crisp.
  const rounded = (section) => section.flatMap((p, i) => {
    const [before, after] = [section[(i + count - 1) % count], section[(i + 1) % count]]
    const toward = (q) => [0, 1].map((e) => p[e] + (q[e] - p[e]) * soft[i])
    const [a, b] = [toward(before), toward(after)]
    return [1 / 6, 1 / 2, 5 / 6].map((t) => [0, 1].map((e) => (1 - t) ** 2 * a[e] + 2 * t * (1 - t) * p[e] + t * t * b[e]))
  })
  const m = count * 3
  const points = turns.flatMap((angle) => rounded(corners(angle)).map(([r, y]) =>
    [Math.sin(angle * DEGREE) * r, y, Math.cos(angle * DEGREE) * r + NECK[2]]))
  const faces = []
  for (let i = 0; i < turns.length; i++) for (let j = 0; j < m; j++) {
    const [a, b, next] = [i * m + j, i * m + ((j + 1) % m), (i + 1) % turns.length]
    faces.push([a, b, next * m + ((j + 1) % m)], [a, next * m + ((j + 1) % m), next * m + j])
  }
  const normals = points.map(() => [0, 0, 0])
  let volume = 0
  for (const face of faces) {
    const [a, b, c] = face.map((i) => points[i])
    const n = cross(sub(b, a), sub(c, a))
    volume += dot(a, n)
    for (const i of face) normals[i] = add(normals[i], n)
  }
  const out = normals.map((n) => mul(unit(n), Math.sign(volume)))
  statue.put('cloth', points, out, points.map((p, i) => color(p, out[i])), faces)

  // Its field is only for what it shades and hides.
  const slices = Array.from({ length: 73 }, (_, i) => corners(i * 5 - 180).flat())
  const now = new Float64Array(count * 2)
  const field = (x, y, z) => {
    z -= NECK[2]
    const turn = (Math.atan2(x, z) / DEGREE + 180) / 5
    const [i, r] = [Math.min(Math.floor(turn), 71), Math.hypot(x, z)]
    const t = turn - i
    for (let k = 0; k < now.length; k++) now[k] = slices[i][k] * (1 - t) + slices[i + 1][k] * t
    let [best, within] = [Infinity, false]
    for (let k = 0, j = count - 1; k < count; j = k++) {
      const [ax, ay, bx, by] = [now[j * 2], now[j * 2 + 1], now[k * 2], now[k * 2 + 1]]
      const [ux, uy, vx, vy] = [bx - ax, by - ay, r - ax, y - ay]
      const s = clamp((vx * ux + vy * uy) / (ux * ux + uy * uy || 1))
      best = Math.min(best, (vx - ux * s) ** 2 + (vy - uy * s) ** 2)
      if (ay > y !== by > y && r < ((bx - ax) * (y - ay)) / (by - ay) + ax) within = !within
    }
    return (within ? -1 : 1) * Math.sqrt(best) * 0.88
  }
  const ends = [0, 1, 2].map((e) => points.map((p) => p[e]).sort((a, b) => a - b))
  statue.solids.push({ at: WORLD, field, low: ends.map((l) => l[0]), high: ends.map((l) => l.at(-1)) })
}

/** The loose collar: a rolled rim, two folds that cross in front, a heavy roll below. */
export const COWL = [
  [0, [[0.078, 1.44], [0.082, 1.488], [0.1, 1.505], [0.13, 1.492], [0.132, 1.474], [0.161, 1.466], [0.156, 1.444], [0.18, 1.436], [0.174, 1.419], [0.194, 1.41], [0.184, 1.378], [0.12, 1.385]]],
  [22, [[0.082, 1.45], [0.088, 1.498], [0.107, 1.513], [0.138, 1.503], [0.145, 1.488], [0.168, 1.485], [0.166, 1.465], [0.183, 1.459], [0.179, 1.441], [0.194, 1.43], [0.185, 1.397], [0.125, 1.4]]],
  // Here the folds have run into the rim, and the cloth is smooth.
  [48, [[0.096, 1.483], [0.106, 1.536], [0.129, 1.556], [0.158, 1.549], [0.169, 1.538], [0.176, 1.528], [0.181, 1.517], [0.186, 1.507], [0.188, 1.496], [0.189, 1.484], [0.18, 1.46], [0.13, 1.465]]],
  [70, [[0.11, 1.5], [0.12, 1.565], [0.142, 1.588], [0.167, 1.582], [0.175, 1.573], [0.179, 1.564], [0.181, 1.556], [0.183, 1.548], [0.183, 1.541], [0.182, 1.533], [0.17, 1.515], [0.135, 1.51]]],
  [95, [[0.12, 1.53], [0.132, 1.59], [0.152, 1.61], [0.171, 1.602], [0.176, 1.593], [0.178, 1.585], [0.179, 1.578], [0.179, 1.571], [0.178, 1.564], [0.176, 1.556], [0.164, 1.54], [0.14, 1.53]]],
  [135, [[0.115, 1.53], [0.124, 1.59], [0.143, 1.61], [0.163, 1.6], [0.165, 1.587], [0.168, 1.577], [0.164, 1.565], [0.171, 1.555], [0.168, 1.544], [0.17, 1.532], [0.158, 1.508], [0.13, 1.51]]],
  [180, [[0.11, 1.53], [0.116, 1.59], [0.134, 1.611], [0.154, 1.598], [0.147, 1.579], [0.163, 1.568], [0.153, 1.552], [0.166, 1.542], [0.156, 1.528], [0.164, 1.515], [0.148, 1.492], [0.12, 1.5]]],
]
/** The second turn, seen at the sides under the collar. */
export const ROLL = [
  [0, [[0.12, 1.41], [0.15, 1.43], [0.17, 1.415], [0.165, 1.385], [0.12, 1.385]]],
  [45, [[0.14, 1.47], [0.176, 1.49], [0.2, 1.462], [0.19, 1.415], [0.14, 1.415]]],
  [75, [[0.14, 1.53], [0.178, 1.565], [0.206, 1.54], [0.194, 1.48], [0.14, 1.47]]],
  [100, [[0.14, 1.53], [0.173, 1.57], [0.2, 1.545], [0.188, 1.485], [0.14, 1.48]]],
  [180, [[0.12, 1.52], [0.15, 1.54], [0.172, 1.512], [0.16, 1.465], [0.12, 1.46]]],
]
/** The bandana whose tip lies on the chest, folded once along its hem. */
export const BANDANA = [
  [0, [[0.12, 1.41], [0.156, 1.4], [0.178, 1.322], [0.158, 1.286], [0.146, 1.286], [0.12, 1.35]]],
  [20, [[0.12, 1.42], [0.162, 1.41], [0.184, 1.346], [0.168, 1.314], [0.154, 1.314], [0.12, 1.36]]],
  [40, [[0.13, 1.45], [0.176, 1.44], [0.198, 1.382], [0.185, 1.35], [0.17, 1.35], [0.13, 1.39]]],
  [60, [[0.13, 1.48], [0.188, 1.48], [0.208, 1.42], [0.203, 1.388], [0.188, 1.388], [0.13, 1.43]]],
  [80, [[0.13, 1.5], [0.186, 1.505], [0.208, 1.47], [0.207, 1.445], [0.192, 1.44], [0.13, 1.45]]],
  [110, [[0.13, 1.5], [0.175, 1.505], [0.195, 1.48], [0.194, 1.455], [0.18, 1.45], [0.13, 1.46]]],
  [180, [[0.11, 1.49], [0.152, 1.49], [0.163, 1.46], [0.159, 1.43], [0.146, 1.43], [0.11, 1.44]]],
]
/** Its torn hem: where, how wide, how deep. */
export const TEARS = [[-50, 3, -0.012], [-45, 2, 0.014], [15, 3, 0.012], [19, 2, -0.004], [66, 4, 0.01], [-100, 5, 0.012], [150, 6, 0.014], [-155, 6, 0.012]]

export function scarf(statue, tones = [C.redDark, C.red, C.redLight]) {
  const red = (light) => ([x, y, z], n) => mix(mix(tones[0], tones[1], light), tones[2], 0.22 * smooth(0.2, 0.9, n[1]) + 0.1 * noise(x * 40, y * 30, z * 40))
  wrap(statue, COWL, { soft: [0.5, 0.5, 0.5, 0.5, 0.3, 0.2, 0.3, 0.2, 0.3, 0.45, 0.5, 0.5], shift: [0, 0, 0, 0, 8, 9, 0, -9, -6], vee: [4, 5, 6, 7, 8], sway: 0.005, color: red(1) })
  wrap(statue, ROLL, { soft: [0.5, 0.5, 0.5, 0.5, 0.5], sway: -0.008, color: red(0.85) })
  wrap(statue, BANDANA, { soft: [0.4, 0.4, 0.1, 0.12, 0.12, 0.4], vee: [2, 3, 4], tears: TEARS, torn: [3, 4], color: red(0.7) })
}

export function head(statue) {
  const field = face(statue)
  for (const s of [-1, 1]) {
    eye(statue, s)
    ear(statue, s)
    brow(statue, field, s)
  }
  hair(statue)
  scarf(statue)
}
