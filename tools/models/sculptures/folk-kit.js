/**
 * What the people of the town wear and hold, on the bodies of `person.js`: aprons, straps,
 * hats, beards, tools. Shapes are fields, as in `../sculpt.js`; clothes are pieces of a `Sketch`.
 */
import { chest, hypot, model, polygon, sheet, FINE } from '../hero-body.js'
import { tress } from '../hero-head.js'
import { HEAD } from '../hero-pose.js'
import {
  C, across, add, blend, box, clamp, cross, hex, lock, melt, mix, mul, noise, outside, place, seg, smooth, sub, turned, uniform, unit, way,
} from '../sculpt.js'
import { BONES, dye, waist } from './person.js'

const { PI, abs, atan2, cos, exp, max, min, sin } = Math

// ---------------------------------------------------------------- in the hands

/**
 * What a fist holds. `make` is given the place of the fist with the axes of the world, as they
 * are when who holds it stands in his posture: there y is up and z is forward. The second
 * one has z along the stick that the fist closes on, to the thumb.
 * `s.grasp` comes from `src/folk.ts`, that knows the posture.
 */
export function held(s, side, make) {
  const { fist: o, axes, stick } = s.grasp[side]
  s.loose(() => s.follow([`hand.${side}`], () => make({ o, ...axes }, { o, ...stick })), { isRigid: true })
}

/** From the right fist to the left one, in the world. */
export const span = (s) => sub(s.grasp.L.world, s.grasp.R.world)

/** Another place, `o` away from this one and looking along `z` in its axes. */
export function on(at, o, z = [0, 0, 1], up = [0, 1, 0]) {
  const own = place([0, 0, 0], z, up)
  return { o: outside(at, o), x: turned(at, own.x), y: turned(at, own.y), z: turned(at, own.z) }
}

/** The same, for what stands and leans: its y goes along `up`, and it looks forward as it can. */
export function stood(at, o, up) {
  const y = unit(up)
  return on(at, o, across([0, 0, 1], y), y)
}

// ---------------------------------------------------------------- fields

/** Turned on the lathe around y: `[radius, height]` from the foot to the top. */
export const turnedOn = (profile) => {
  const flat = polygon([[0, profile[0][1]], ...profile, [0, profile.at(-1)[1]]])
  return (x, y, z) => flat(hypot(x, z), y)
}
/** Cut out of a board `thick` on each side of its middle; the drawing is on x and y. */
export const cut = (points, thick, round = 0.006) => {
  const flat = polygon(points)
  return (x, y, z) => -melt(-flat(x, y), thick - abs(z), round)
}
/** A bent rod through some points. */
export const rod = (points, radius, end = radius, steps = points.length * 2) => {
  const line = way(points, steps)
  return blend(0.004, ...line.slice(1).map(({ p, u }, i) => seg(line[i].p, p, radius + (end - radius) * line[i].u, radius + (end - radius) * u)))
}
/** A room around zero, or from `low` to `high`. */
export const room = (low, high, step = 0.0066) => uniform(low.map((v) => (high ? v : -v)), high ?? low, step)
/** A sculpture asked for in one line, in the leather, metal or wood of a tool. */
export const cast = (s, matter, field, low, high, step, paint, at) => model(s, FINE, matter, field, room(low, high, step), paint, at)

// ---------------------------------------------------------------- paints

const WOOD = hex(0x7a4c2c)
/** Long veins, along the axis `along` of what is painted. */
export const wooden = (color = WOOD, along = 1) => {
  const base = Array.isArray(color) ? color : hex(color)
  const [dark, light] = [mul(base, 0.45), mix(mul(base, 1.7), C.brassLight, 0.12)]
  return (p) => {
    const q = p.map((v, i) => v * (i === along ? 7 : 70))
    const v = noise(q[0], q[1], q[2])
    return v < 0.5 ? mix(dark, base, smooth(0.15, 0.5, v)) : mix(base, light, smooth(0.5, 0.95, v) * 0.7)
  }
}
/** Straw, or the hair of an animal: thin lines around y. */
export const straw = (color = hex(0xc99a48), lines = 34) => ([x, y, z]) => {
  const a = atan2(x, z)
  const v = 0.5 + 0.5 * sin(hypot(x, z) * 190 + 0.8 * sin(a * lines) + y * 90)
  return mix(mul(color, 0.62), mix(color, C.hot, 0.18), clamp(0.25 + 0.6 * v * noise(x * 40, y * 40, z * 40) + 0.25 * noise(a * 9, 2, 1)))
}
export const glowing = (color) => {
  const c = Array.isArray(color) ? color : hex(color)
  return (_, n) => mix(c, C.white, 0.35 * smooth(0, 1, n?.[1] ?? 0))
}
/** One paint above, another where `field` is negative. */
export const inlaid = (paint, other, field) => (p, n) => (field(...p) < 0 ? other(p, n) : paint(p, n))
export const IRON = dye(0x6d7183, 0.6)
export const DARK_IRON = dye(0x3b3d4e, 0.6)
export const BRONZE = dye(0xb67a36, 0.7)
export const ROPE = dye(0xb08a58, 0.8)

// ---------------------------------------------------------------- the body

/** The breast of a woman: goes in the `shape` of a look, so that the clothes follow it. */
export const bosom = (by) => ([x, y, z]) => {
  const round = exp(-(((abs(x) - 0.078) / 0.068) ** 2) - ((y - 1.315) / 0.075) ** 2)
  return [x, y, z + by * 0.055 * round * smooth(0.03, 0.1, z) * smooth(0.32, 0.22, z)]
}
/** Brows without a frown, and the corners of a smile: more than the `kind` of `head`. */
export const mild = (by) => ([x, y, z]) => {
  const side = abs(x)
  const front = smooth(0.06, 0.085, z) * smooth(0.2, 0.17, z)
  const high = smooth(1.71, 1.722, y) * smooth(1.775, 1.75, y)
  const brow = 0.017 * smooth(0.06, 0.012, side) - 0.007 * smooth(0.05, 0.08, side)
  const lips = smooth(0.008, 0.03, side) * smooth(0.055, 0.035, side) * smooth(1.665, 1.652, y) * smooth(1.61, 1.625, y)
  return [x, y + by * front * (high * brow + 0.009 * lips), z]
}

// ---------------------------------------------------------------- clothes

/** The border of a shirt around the neck: `wide` and `deep` are half its size. */
export function neckline(s, paint, { wide = 0.102, deep = 0.098, y = 1.502, thick = 0.02, lean = 0.32, matter = 'cloth' } = {}) {
  s.follow(BONES.collar, () => model(s, FINE, matter, (x, h, z) => {
    const r = (hypot(x / wide, (z + 0.012) / deep) - 1) * deep
    // Lower in front, higher behind.
    return hypot(r, (h - y + lean * z) * 0.62) - thick
  }, uniform([-wide - 0.03, y - 0.09, -deep - 0.045], [wide + 0.03, y + 0.09, deep + 0.03], 0.0062), paint))
}

/** The breast with its shoulders: straps lie on it. */
const torso = blend(0.03, chest, (x, y, z) => (hypot(x / 0.196, z / 0.148) - 1) * 0.16 + max(0, abs(y - 1.09) - 0.06))

/** A piece of leather or cloth on the breast, drawn from the front. It covers the folds of the shirt. */
export function bib(s, paint, points, { off = 0.03, thick = 0.032, matter = 'leather', back = false } = {}) {
  const flat = polygon(points)
  const region = back ? (x, y, z) => max(flat(x, y), z) : (x, y, z) => max(flat(x, y), -z)
  const [xs, ys] = [0, 1].map((i) => points.map((p) => p[i]))
  s.follow(['hips', 'spine', 'chest'], () => model(s, FINE, matter, sheet(torso, region, off, thick, 0.01),
    uniform([min(...xs) - 0.02, min(...ys) - 0.02, back ? -0.22 : 0], [max(...xs) + 0.02, max(...ys) + 0.02, back ? 0 : 0.22], 0.0066), paint))
}

/** Two straps that go over the shoulders: `x` from the middle, down to the heights `front` and `back`. */
export function straps(s, paint, { x = 0.115, wide = 0.026, front = 1.3, back = 1.05, off = 0.03, thick = 0.03, matter = 'leather', lean = 0 } = {}) {
  s.follow(['spine', 'chest'], () => {
    for (const side of [-1, 1]) {
      const region = (a, y, z) => max(abs(a * side - x - lean * (y - 1.4)) - wide, (z > -0.02 ? front : back) - y)
      const edge = side * x
      model(s, FINE, matter, sheet(torso, region, off, thick, 0.01),
        uniform([edge - 0.075, min(front, back) - 0.02, -0.21], [edge + 0.075, 1.54, 0.21], 0.0066), paint)
    }
  })
}

/**
 * An apron from the belt to `low`: a stiff curved sheet over both thighs, `half` radians on each
 * side. If it lies `over` a gown, that is told how `low`, `wide` and `deep` the gown is.
 */
export function apron(s, paint, { top = 1.05, low = 0.5, wide = 0.37, deep = 0.25, half = 1.12, off = 0, thick = 0.034, folds = 0.012, matter = 'leather', hem, hemHigh = 0.04, split = 0, torn = 0, over } = {}) {
  const field = (from, to, more) => (x, y, z) => {
    const ragged = torn * (noise(x * 22, 3, 5) - 0.5)
    const above = max(y - to, from + 0.05 * (abs(x) / wide) ** 2 + ragged - y)
    if (above > 0.06 || z < -0.08) return max(above, 0.03)
    // Flat under the belt, then it opens.
    const t = clamp((0.985 - y) / (0.985 - low))
    const fall = over ? clamp((1.02 - y) / (1.02 - over.low)) ** 1.25 : t ** 0.6
    const [w, l] = over ? [over.wide, over.deep] : [wide, deep]
    const [a, b] = [0.186 + (w - 0.186) * fall, 0.14 + (l - 0.14) * fall]
    // Boxy, if there are two legs under it.
    const far = over ? hypot(x / a, z / b) : (abs(x / a) ** 2.8 + abs(z / b) ** 2.8) ** (1 / 2.8)
    if (far < 0.2) return 0.1
    const angle = atan2(x, z)
    const r = hypot(x, z)
    const wave = folds * smooth(0.1, 0.7, t) * (sin(angle * 5 + 1.4 * sin(y * 5)) + 0.5 * sin(angle * 11 + 2))
    // At the waist it goes under the belt.
    const outer = (r - r / far) * 0.75 - wave - off * smooth(1.01, 0.93, y) - more
    let d = max(outer, -outer - thick - more)
    d = -melt(-d, -(abs(angle) - half) * r, 0.012)
    if (split) d = -melt(-d, -(split * t - abs(x)), 0.012)
    return -melt(-d, -above, 0.01) * 0.85
  }
  const [aside, front] = over ? [over.wide * sin(min(half, 1.5)) + 0.03, over.deep] : [wide, deep]
  const grid = (from, to) => uniform([-aside - 0.03, from - 0.02, over ? 0.05 : -0.06], [aside + 0.03, to + 0.02, front + 0.05 + off], 0.0072)
  // With the legs it would be crushed between them: it sways in one piece.
  s.follow(over ? [...BONES.skirt, 'calf.L', 'calf.R'] : BONES.tabard, () => {
    model(s, FINE, matter, field(low, top, 0), grid(low, top), paint)
    if (hem) model(s, FINE, matter, field(low - 0.006, low + hemHigh, 0.007), grid(low - 0.006, low + hemHigh + 0.05), hem)
  })
}

/** A long band of cloth in front of a gown, with a border on both sides. */
export function stole(s, paint, trim, { over, low = 0.2, half = 0.26, matter = 'cloth' }) {
  apron(s, trim, { over, low: low - 0.012, half: half + 0.075, off: 0.022, folds: 0.006, matter })
  apron(s, paint, { over, low: low + 0.012, half, off: 0.036, folds: 0.006, matter: 'cloth' })
}

/** Something that hangs from the belt, `turn` radians from the front. x goes along the belt, z away from him. */
export function hung(s, turn, make, { y = 1.0, out = 0.03 } = {}) {
  const [a, b] = [0.182, 0.135]
  const n = unit([sin(turn) / a, 0, cos(turn) / b])
  const far = 1 / hypot(sin(turn) / a, cos(turn) / b)
  const o = [sin(turn) * far + n[0] * out, y, cos(turn) * far + n[2] * out]
  s.loose(() => s.follow(['hips'], () => make(place(s.shape ? s.shape(o) : o, n))), { isRigid: true })
}

/** The body inside a belt, where a robe ends and the breast begins: they part when he bends. */
export function full(s, paint) {
  s.follow(['hips', 'spine'], () => model(s, FINE * 1.2, 'cloth', (x, y, z) => max(waist(x, y, z) - 0.014 + 0.4 * max(0, y - 1.05), 0.96 - y) * 0.9,
    uniform([-0.22, 0.94, -0.17], [0.22, 1.2, 0.17], 0.008), paint))
}

/** A small leather bag with its flap. */
export function bag(s, turn, paint, { wide = 0.055, tall = 0.065, deep = 0.034, y = 0.95, flap = paint } = {}) {
  hung(s, turn, (at) => {
    cast(s, 'leather', box([0, 0, 0], [wide, tall, deep], 0.026), [wide + 0.01, tall + 0.01, deep + 0.01], undefined, 0.0066, paint, at)
    const lid = (x, yy, z) => max(abs(box([0, 0, 0], [wide, tall, deep], 0.026)(x, yy, z) - 0.006) - 0.007, tall * 0.1 + 6 * x * x - yy) * 0.9
    cast(s, 'leather', lid, [-wide - 0.022, -0.01, -deep - 0.02], [wide + 0.022, tall + 0.022, deep + 0.022], 0.0055, flap, at)
    stud(s, on(at, [0, tall * 0.25, deep + 0.01]), 0.013)
  }, { y, out: deep + 0.012 })
}

/** A nail with a round head. */
export function stud(s, at, wide = 0.012, paint = BRONZE, matter = 'metal') {
  s.dome(matter, at, wide, wide * 0.75, (r, a) => mul(paint([wide * a, r, 0], [0, 0, 1]), 1.15 - 0.4 * r), { sides: 7, rows: 2 })
}
/** A ball: an apple, a bead. */
export function pearl(s, matter, at, size, paint, { sides = 9, rows = 6, tall = 1 } = {}) {
  s.dome(matter, at, size, size * tall, (r, a) => mul(paint([cos(a) * r * size, sin(a) * r * size, r * size], [0, 0, 1 - 2 * r]), 1.12 - 0.35 * r), { sides, rows, bend: PI })
}
/** Coins, lying as they fell. */
export function coins(s, at, list, wide = 0.03) {
  for (const [x, y, z, lean = 0, turn = 0] of list) {
    const here = on(at, [x, y, z], [sin(turn) * sin(lean), cos(lean), cos(turn) * sin(lean)], [0, 0, 1])
    s.dome('metal', here, wide, 0.011, (r) => mix(hex(0xffd873), hex(0xc98a2a), smooth(0.35, 0.8, r)), { sides: 9, rows: 2 })
  }
}

// ---------------------------------------------------------------- on the head

/**
 * A hat with a brim. `lean` tips it, `droop` lowers the brim at its end, `wave` bends it; the
 * crown is `[wide below, wide above, tall]`, and may end in a `tip`: `[x, y, z, wide]`, from the
 * crown to its end. It covers the hair.
 */
export function hat(s, paint, { brim = 0.3, crown = [0.128, 0.108, 0.13], droop = 0.03, wave = 0.02, thick = 0.013, dent = 0.03, lean = [0, 1, -0.12], y = 0.085, z = -0.02, band, torn = 0, tip } = {}) {
  const [low, high, tall] = crown
  const at = stood(HEAD, [0, y, z], lean)
  const point = tip && blend(0.02, ...tip.slice(1).map((b, i) => seg(tip[i], b, tip[i][3], b[3])))
  const side = (h) => low + (high - low) * smooth(0, tall, h)
  const rise = (x, w, r) => {
    const t = clamp((r - low) / (brim - low))
    return -droop * t * t + wave * t * (sin(atan2(x, w) * 2 + 0.7) + 0.4 * sin(atan2(x, w) * 3 + 2))
  }
  const shape = (x, h, w) => {
    const r = hypot(x, w)
    const edge = brim * (1 + torn * (noise(atan2(x, w) * 5, 3, 1) - 0.5))
    const flat = -melt(-(abs(h - rise(x, w, r)) - thick - 0.003 * smooth(edge - 0.03, edge - 0.01, r)), -(r - edge), 0.012)
    const top = tall - dent * exp(-((x / 0.035) ** 2)) - 0.012 * (w / high) ** 2
    let cone = -melt(-(r - side(h)) * 0.95, -max(h - top, -0.012 - h), 0.03)
    // Soft, and tired of standing up.
    if (point && h > 0) cone = melt(cone, point(x, h, w) - 0.006 * sin(h * 74 + w * 30 + 2 * sin(x * 18)) * smooth(0.05, 0.12, h), 0.03)
    return melt(flat, cone, 0.03) * 0.8
  }
  const roof = tip ? max(...tip.map(([, h, , r]) => h + r)) : tall
  s.follow(['head'], () => {
    cast(s, 'cloth', shape, [-brim - 0.03, -droop - wave * 1.5 - 0.03, -brim - 0.03], [brim + 0.03, roof + 0.02, brim + 0.03], 0.0072, paint, at)
    if (band) cast(s, 'cloth', (x, h, w) => max(abs(hypot(x, w) - side(h) - 0.004) - 0.009, abs(h - 0.036) - 0.021),
      [-low - 0.02, 0.005, -low - 0.02], [low + 0.02, 0.066, low + 0.02], 0.0062, band, at)
  })
  return at
}

/** A long beard that lies on the breast: a mass, and locks on it. `line` goes down from the chin: `[x, y, z, wide]`. */
export function longBeard(s, tones, line, locks = 9) {
  s.follow(['head', 'neck', 'chest'], () => {
    const mass = blend(0.03, ...line.slice(1).map((b, i) => {
      const a = line[i]
      const field = seg([a[0], a[1], a[2] * 1.6], [b[0], b[1], b[2] * 1.6], a[3] * 0.8, b[3] * 0.8)
      return (x, y, z) => field(x, y, z * 1.6) * 0.75
    }))
    const xs = max(...line.map(([x, , , w]) => abs(x) + w))
    const zs = line.map((p) => p[2])
    model(s, FINE, 'hair', (x, y, z) => mass(x, y, z) - 0.005 * sin(x * 130 + 2.5 * sin(y * 22)),
      uniform([-xs, line.at(-1)[1] - 0.05, min(...zs) - 0.06], [xs, line[0][1] + 0.06, max(...zs) + 0.07], 0.0072),
      ([x, y, z]) => mix(tones[0], tones[1], 0.35 + 0.6 * noise(x * 90, y * 14, z * 50)))
    const curve = way(line.map(([x, y, z]) => [x, y, z]), 6).map(({ p }) => p)
    const wide = (y) => {
      const i = max(1, line.findIndex((b) => b[1] <= y))
      const [a, b] = [line[i - 1], line[i]]
      return a[3] + (b[3] - a[3]) * clamp((a[1] - y) / (a[1] - b[1]))
    }
    for (let i = 0; i < locks; i++) {
      const u = (i / (locks - 1)) * 2 - 1
      // The outer ones end higher, and none like the next.
      const last = 1 - 0.42 * abs(u) ** 1.4 - 0.13 * ((i * 7) % 3) / 2
      const points = [0, 0.35, 0.7, 1].map((t) => {
        const k = t * last * 6
        const j = min(5, Math.floor(k))
        const p = mix(curve[j], curve[j + 1], k - j)
        const w = wide(p[1]) * (t === 1 ? 0.75 : 0.86)
        return [p[0] + u * w + 0.012 * sin(t * 5 + i * 2), p[1], p[2] + 0.62 * w * Math.sqrt(1 - u * u * 0.8) - (t === 0 ? 0.012 : 0)]
      })
      tress(s, points, 0.03 + 0.012 * (1 - abs(u)), { tones, out: [u * 0.8, 0.1, 1], thick: 0.6, root: 0.75, peak: 0.45, rows: 18, at: { o: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] } })
    }
  })
}

/** Hay: `count` straws that lie in all directions on a heap of this `size`, and stick out of it with one end. */
export function hay(s, at, size, count, long, color, { wide = 0.03, random } = {}) {
  for (let i = 0; i < count; i++) {
    const [y, turn] = [1 - (2 * (i + 0.5)) / count, i * 2.4]
    const n = [sin(turn) * Math.sqrt(1 - y * y), y, cos(turn) * Math.sqrt(1 - y * y)]
    const middle = n.map((v, k) => v * size[k])
    const go = unit(add(cross(n, [random(-1, 1), random(-1, 1), random(-1, 1)]), n, 0.12))
    const l = long * random(0.7, 1.2)
    const points = [add(middle, go, -l * 0.4), add(middle, n, 0.012), add(add(middle, go, l * 0.6), [0, -1, 0], l * 0.12)]
    const c = mul(color, random(0.7, 1.25))
    lock(s, 'cloth', points.map((p) => outside(at, p)), turned(at, n), wide * random(0.8, 1.2), (u) => mix(mul(c, 0.7), c, smooth(0, 0.4, u)), { rows: 3, flat: 0.5, root: 0.7 })
  }
}

/** A cuff of leather around each forearm, between two shares of its length. */
export function bracers(s, paint, { from = 0.42, to = 0.92 } = {}) {
  s.stance.limbs.forEach(({ side, elbow, wrist }) => {
    const at = place(mix(elbow, wrist, (from + to) / 2), sub(wrist, elbow), [0, 0, 1])
    const half = (size3(sub(wrist, elbow)) * (to - from)) / 2
    const tube = (x, y, z) => max(abs(hypot(x, y) - 0.061 + 0.09 * z - 0.004 * smooth(half - 0.02, half - 0.012, abs(z))) - 0.014, abs(z) - half) * 0.9
    s.follow(side > 0 ? ['forearm.L'] : ['forearm.R'], () => cast(s, 'leather', tube, [0.1, 0.1, half + 0.012], undefined, 0.0062, paint, at))
  })
}
const size3 = ([x, y, z]) => Math.sqrt(x * x + y * y + z * z)

/** Signs of the runes, drawn with straight strokes in a square that goes from -1 to 1. */
const GLYPHS = [
  [[-0.5, -1, -0.5, 1], [-0.5, 0.9, 0.6, 0.35], [-0.5, 0.2, 0.6, -0.35]],
  [[0, -1, 0, 1], [0, 1, 0.7, 0.4], [0, 1, -0.7, 0.4]],
  [[-0.6, -0.9, 0.6, 0.9], [-0.6, 0.9, 0.6, -0.9]],
  [[-0.5, -1, -0.5, 1], [0.5, -1, 0.5, 1], [-0.5, 0.45, 0.5, -0.25]],
  [[0, -1, 0, 0.1], [0, 0.1, 0.6, 0.55], [0.6, 0.55, 0, 1], [0, 1, -0.6, 0.55], [-0.6, 0.55, 0, 0.1]],
]
/** One of them on a flat place, `size` metres from its middle to its top. */
export function glyph(s, at, kind, size, paint, matter = 'glow', { wide = size * 0.13, deep = 0.008 } = {}) {
  for (const [a, b, c, d] of GLYPHS[kind % GLYPHS.length]) {
    const go = unit([c - a, d - b, 0])
    const ring = ([x, y], end) => [[1, 0], [0.7, 1], [-0.7, 1], [-1, 0]].map(([u, v]) =>
      outside(at, [(x * size) + go[0] * end * wide * 0.6 - go[1] * u * wide, (y * size) + go[1] * end * wide * 0.6 + go[0] * u * wide, v * deep]))
    s.loft(matter, [ring([a, b], -1), ring([c, d], 1)], (_, v, p) => paint(p, [0, 0, v > 0.2 && v < 0.7 ? 1 : 0]))
  }
}

/**
 * A band that goes around y, `wide` and `deep` from its middle `[y, z]`, dark at its borders;
 * `side` and `back` are how much it leans. `lump` bends it `lumps` times.
 */
export function band(s, matter, at, [y, z], [wide, deep], [tall, thick], paint, { side = 0, back = 0, lump = 0.14, lumps = 3, steps = 22, turn = 0 } = {}) {
  s.loft(matter, Array.from({ length: steps + 1 }, (_, i) => {
    const a = (i / steps) * 2 * PI
    const [x, w] = [sin(a), cos(a)]
    const h = y + side * x * wide + back * w * deep
    const fat = 1 + lump * sin(a * lumps + turn)
    return Array.from({ length: 8 }, (_, j) => {
      const b = (j / 8) * 2 * PI
      const r = thick * cos(b) * fat
      return outside(at, [x * (wide + r), h + sin(b) * tall * fat, z + w * (deep + r)])
    })
  }), (_, v, p) => mul(paint(p, [0, 0, 1]), 0.5 + 0.7 * max(0, cos(v * 2 * PI)) + 0.18 * max(0, sin(v * 2 * PI))))
}

/** A rope in a ring, with its strands. */
export const coil = (radius, thick, turns = 26) => (x, y, z) => {
  const r = hypot(x, y) - radius
  const a = atan2(y, x)
  return hypot(r, z) - thick - 0.16 * thick * sin(a * turns + atan2(z, r) * 2)
}

export { sheet, torso, HEAD, tress, polygon, hypot }
