/**
 * What the enemies on two legs have in common: joints, hands, cloth, cords, and the way a
 * sculpture becomes a group that `../src/sculpted.ts` can hang on a skeleton.
 *
 * They are sculpted as their skeleton stands at rest (`../src/human.ts`): arms half open, in
 * metres, +Z forward. So nothing is turned or stretched when they get their bones.
 *
 * Each mesh is called `matter.where`: `skin.head`, `metal.weapon`. The matter says how it is
 * painted, the place says which bones it can follow.
 */
import {
  C, Statue, WORLD, add, cast, clamp, dice, dot, egg, finish, hex, melt, mix, mul, noise, onto, outside, seg, slope, smooth, sub, turned,
  uniform, unit, way,
} from '../sculpt.js'

/** `Math.hypot` is ten times slower, and the fields ask it all the time. */
export const hypot = (a, b) => Math.sqrt(a * a + b * b)
export const twin = (field) => (x, y, z) => field(Math.abs(x), y, z)
export const flip = ([x, y, z]) => [-x, y, z]
export const both = (make) => [make(1), make(-1)]
/** Where all the fields are, with edges `k` round. */
export const meet = (k, ...fields) => (x, y, z) => {
  let d = fields[0](x, y, z)
  for (let i = 1; i < fields.length; i++) d = -melt(-d, -fields[i](x, y, z), k)
  return d
}
/** Under a plane through `o` that looks along `n`. */
export const under = (o, n) => {
  const [a, b, c] = unit(n)
  const k = dot(o, [a, b, c])
  return (x, y, z) => x * a + y * b + z * c - k
}
export const bump = (v, wide) => Math.exp(-((v / wide) ** 2))

/** A smooth line through `[where, value]` pairs, that never swings past them. */
export function line(...keys) {
  const last = keys.length - 1
  const rise = (i) => (keys[i + 1][1] - keys[i][1]) / (keys[i + 1][0] - keys[i][0])
  const slant = keys.map((_, i) => {
    if (i === 0) return rise(0)
    if (i === last) return rise(last - 1)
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

// ---------------------------------------------------------------- the skeleton

const H = Math.SQRT1_2
/** From the wrist to the middle of the fist. */
export const PALM = 0.115

/** Where `Human` puts the joints of a body, on its left side. The right one is the mirror. */
export function joints({ shoulders, thighs, low = 0 }) {
  const shoulder = [shoulders, 1.27 - low, -0.01]
  const on = (far) => [shoulder[0] + far * H, shoulder[1] - far * H, shoulder[2]]
  return {
    hips: [0, 0.78 - low, 0], spine: [0, 0.89 - low, 0], chest: [0, 1.05 - low, 0], neck: [0, 1.31 - low, -0.01], head: [0, 1.38 - low, 0],
    shoulder, elbow: on(0.25), wrist: on(0.51), fist: on(0.51 + PALM), on,
    hip: [thighs, 0.74 - low, 0], knee: [thighs + 0.025, 0.43 - low / 2, 0.012], ankle: [thighs + 0.04, 0.115, -0.02],
    toes: [thighs + 0.05, 0.04, 0.15],
  }
}

/** A closed hand: x goes on from the forearm, y along what it holds, to the side of the thumb, z out of its back. */
export function grip({ fist }, side) {
  return { o: [side * fist[0], fist[1], fist[2]], x: [side * H, -H, 0], y: [0, 0, 1], z: [side * H, H, 0] }
}

/**
 * What the right hand holds: y along it, x to its front. At rest it lies along +z. The
 * bone `weapon` is here, so what is sculpted here is held well in all the movements.
 */
export const held = (body) => grip(body, -1)

/** A hand in its own place, `big` times that of a man. Closed on a stick, or half open. */
export function hand({ big = 1, isOpen = false, fingers = 4, thick = 1, claws = 0 } = {}) {
  const gap = 0.108 / fingers
  const tips = []
  const chains = Array.from({ length: fingers }, (_, i) => {
    const y = (fingers / 2 - 0.5 - i) * gap
    const r = (0.62 * gap - (i === fingers - 1 ? 0.0015 : 0)) * thick
    const long = [0.95, 1.04, 1, 0.86][Math.min(i, 3)]
    const fan = y * (isOpen ? 0.55 : 0)
    const chain = isOpen
      ? [[0.03, y, 0.022], [0.03 + 0.052 * long, y + fan * 0.6, 0.018 + 0.004 * i], [0.03 + 0.086 * long, y + fan, -0.012], [0.03 + 0.088 * long, y + fan * 1.1, -0.045]]
      : [[0.018, y, 0.03], [0.054 * long, y, 0.022], [0.052 * long, y, -0.028], [0.008, y, -0.043]]
    tips.push([chain[2], chain[3], r])
    return [seg(chain[0], chain[1], r * 1.1, r * 1.12), seg(chain[1], chain[2], r * 1.06, r * 0.98), seg(chain[2], chain[3], r * 0.98, r * 0.8)]
  })
  const thumb = isOpen
    ? [[-0.07, 0.034, 0.004], [-0.014, 0.078, -0.022], [0.022, 0.082, -0.052]]
    : [[-0.066, 0.032, 0.002], [-0.018, 0.064, -0.026], [0.026, 0.052, -0.05]]
  tips.push([thumb[1], thumb[2], 0.019 * thick])
  const palm = [egg([-0.036, 0, 0.016], [0.066, 0.054, 0.03]), egg([-0.075, 0, 0.006], [0.05, 0.036, 0.032]), egg([-0.05, 0.03, -0.006], [0.036, 0.028, 0.028])]
  const flesh = (x, y, z) => {
    x /= big; y /= big; z /= big
    const far = Math.sqrt(x * x + y * y + z * z) - 0.17
    if (far > 0.06) return far * big
    let d = palm[0](x, y, z)
    d = melt(melt(d, palm[1](x, y, z), 0.02), palm[2](x, y, z), 0.02)
    let f = Infinity
    for (const [a, b, c] of chains) f = melt(f === Infinity ? 1 : f, melt(melt(a(x, y, z), b(x, y, z), 0.005), c(x, y, z), 0.005), 0.0035)
    d = melt(d, f, 0.012)
    return melt(d, thumbs(x, y, z), 0.008) * big
  }
  const [one, two] = [seg(thumb[0], thumb[1], 0.025 * thick, 0.021 * thick), seg(thumb[1], thumb[2], 0.021 * thick, 0.016 * thick)]
  const thumbs = (x, y, z) => melt(one(x, y, z), two(x, y, z), 0.006)
  /** Where a nail of `long` metres grows from each finger: from, to, thickness. */
  const nails = tips.map(([a, b, r]) => {
    const t = unit(sub(b, a))
    return [add(b, t, r * 0.2).map((v) => v * big), add(b, t, r + claws).map((v) => v * big), r * 0.62 * big]
  })
  return { flesh, nails }
}

// ---------------------------------------------------------------- shapes

/** Along a smooth way through `[x, y, z, thickness]`. `rough(u)` thickens it, u from 0 to 1. */
export function cord(points, { steps = points.length * 3, rough } = {}) {
  const line = way(points, steps)
  const thick = (u) => {
    const at = u * (points.length - 1)
    const i = Math.min(Math.floor(at), points.length - 2)
    return points[i][3] + (points[i + 1][3] - points[i][3]) * smooth(0, 1, at - i)
  }
  // `way` goes by length: each point asks for the thickness of the nearest of those given.
  const spots = points.map(([x, y, z]) => line.reduce((best, { u, p }) => {
    const d = (p[0] - x) ** 2 + (p[1] - y) ** 2 + (p[2] - z) ** 2
    return d < best[0] ? [d, u] : best
  }, [Infinity, 0])[1])
  const share = (u) => {
    let i = 1
    while (i < spots.length - 1 && u > spots[i]) i++
    return (i - 1 + clamp((u - spots[i - 1]) / (spots[i] - spots[i - 1] || 1))) / (spots.length - 1)
  }
  const pieces = line.slice(1).map((b, i) => {
    const a = line[i]
    const e = sub(b.p, a.p)
    return { p: a.p, e, long: dot(e, e) || 1, u: a.u, v: b.u - a.u, r: thick(share(a.u)), s: thick(share(b.u)) }
  })
  return (x, y, z) => {
    let [best, where] = [Infinity, 0]
    for (let i = 0; i < pieces.length; i++) {
      const { p, e, long, u, v, r, s } = pieces[i]
      const [a, b, c] = [x - p[0], y - p[1], z - p[2]]
      let t = (a * e[0] + b * e[1] + c * e[2]) / long
      t = t < 0 ? 0 : t > 1 ? 1 : t
      const d = Math.sqrt((a - e[0] * t) ** 2 + (b - e[1] * t) ** 2 + (c - e[2] * t) ** 2) - r - (s - r) * t
      if (d < best) [best, where] = [d, u + v * t]
    }
    return rough && best < 0.05 ? best - rough(where) : best
  }
}

/** A flat shape drawn by points on the plane xy, `thick` on each side of it. */
export function board(points, thick, round = 0.006) {
  const flat = polygon(points)
  return (x, y, z) => {
    const [a, b] = [flat(x, y) + round, Math.abs(z) - thick + round]
    return hypot(Math.max(a, 0), Math.max(b, 0)) + Math.min(Math.max(a, b), 0) - round
  }
}
export const polygon = (points) => (x, y) => {
  let [best, sign] = [Infinity, 1]
  for (let i = 0, j = points.length - 1; i < points.length; j = i++) {
    const [[ax, ay], [bx, by]] = [points[i], points[j]]
    const [ex, ey, wx, wy] = [bx - ax, by - ay, x - ax, y - ay]
    const t = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey))
    best = Math.min(best, hypot(wx - ex * t, wy - ey * t))
    if (ay > y !== by > y && x < (ex * (y - ay)) / ey + ax) sign = -sign
  }
  return best * sign
}

/** Something turned on a lathe around y: `radius(y)` between `low` and `high`, hollow if `thick` is said. */
export const lathe = (radius, low, high, { thick, round = 0.008, dent } = {}) => (x, y, z) => {
  const r = (hypot(x, z) - radius(clamp(y, low, high)) - (dent ? dent(Math.atan2(x, z), y) : 0)) * 0.85
  const wall = thick === undefined ? r : Math.max(r, -r - thick)
  return -melt(-wall, -Math.max(low - y, y - high), round)
}

/** A skin that lies `off` over `body`, only where `region` is negative, `thick`. */
export const plating = (body, region, off, thick = 0.014, round = 0.006) => (x, y, z) => {
  const r = region(x, y, z)
  if (r > 0.06) return r
  const b = Math.abs(body(x, y, z) - off + thick / 2) - thick / 2
  return -melt(-b, -r, round)
}

/** Raises ridges, or cuts grooves, on a field: `[points, wide, high]`, each drawn on its surface. */
export function marked(field, marks) {
  const lines = marks.map(([points, wide, high]) => {
    const spots = way(points.map((p) => onto(field, p, [0, 1, 0.01]).o), points.length * 3)
    const reach = wide * 1.7
    const low = [0, 1, 2].map((e) => Math.min(...spots.map(({ p }) => p[e])) - reach)
    const top = [0, 1, 2].map((e) => Math.max(...spots.map(({ p }) => p[e])) + reach)
    return { wide, high, low, top, reach, steps: spots.slice(1).map((b, i) => ({ p: spots[i].p, e: sub(b.p, spots[i].p), u: spots[i].u, v: b.u - spots[i].u })) }
  })
  const relief = (x, y, z) => {
    let d = 0
    for (let n = 0; n < lines.length; n++) {
      const { wide, high, low, top, reach, steps } = lines[n]
      if (x < low[0] || y < low[1] || z < low[2] || x > top[0] || y > top[1] || z > top[2]) continue
      let [best, at] = [reach * reach, 0]
      for (let i = 0; i < steps.length; i++) {
        const { p, e, u, v } = steps[i]
        const [a, b, c] = [x - p[0], y - p[1], z - p[2]]
        const t = clamp((a * e[0] + b * e[1] + c * e[2]) / (e[0] * e[0] + e[1] * e[1] + e[2] * e[2] || 1))
        const far = (a - e[0] * t) ** 2 + (b - e[1] * t) ** 2 + (c - e[2] * t) ** 2
        if (far < best) [best, at] = [far, u + v * t]
      }
      if (best >= reach * reach) continue
      const s = Math.sqrt(best) / wide
      const alive = Math.min(1, 5 * at * (1 - at) + 0.12)
      // A ridge has a crisp crest; a groove is soft.
      d += high * alive * (high > 0 ? Math.max(0, 1.12 - Math.sqrt(s * s + 0.0144)) ** 2 : Math.exp(-s * s * 1.6))
    }
    return d
  }
  const whole = (x, y, z) => {
    const d = field(x, y, z)
    return d > 0.06 || d < -0.06 ? d : d - relief(x, y, z)
  }
  /** How high the marks are at a point: the paint goes with them, dark in the grooves. */
  whole.relief = relief
  return whole
}
/** Darkens the grooves and lights the ridges of a `marked` field. */
export const shaded = (color, high, strong = 28) => mul(color, clamp(1 + high * strong, 0.45, 1.3))

// ---------------------------------------------------------------- cloth

/**
 * Folds of cloth that hangs, around an upright axis: `(angle, height) => metres`. Each has a
 * crisp crest and a slope steeper than the other; they wander, and are born at different heights.
 */
export function pleats(seed, count, { high = 0.03, wide = 0.85, from = 0.9, to = 0.5, wander = 0.25 } = {}) {
  const random = dice(seed)
  const all = Array.from({ length: count }, (_, i) => ({
    at: ((i + random(-0.28, 0.28)) / count) * Math.PI * 2, wide: (Math.PI / count) * wide * random(0.8, 1.35), high: high * random(0.55, 1.15),
    from: from + (from - to) * random(-0.25, 0.3), lean: random(-0.45, 0.45), wander: random(-wander, wander),
  }))
  return (a, y) => {
    let sum = 0
    for (let i = 0; i < all.length; i++) {
      const one = all[i]
      let s = a - one.at - one.wander * (one.from - y)
      s -= Math.round(s / (Math.PI * 2)) * Math.PI * 2
      s /= one.wide * (s > 0 ? 1 + one.lean : 1 - one.lean)
      if (s > 1.12 || s < -1.12) continue
      const crest = 1.12 - Math.sqrt(s * s + 0.0144)
      if (crest > 0) sum += one.high * crest * crest * smooth(one.from, to, y)
    }
    return sum
  }
}

/** A hem in rags: how low the cloth goes at each angle. */
export function ragged(seed, teeth, base, deep, shape = () => 0) {
  const random = dice(seed)
  const points = Array.from({ length: teeth * 2 }, (_, i) => base + (i % 2 ? random(0.35, 1) : -random(0.2, 1)) * deep)
  return (a) => {
    const at = ((a / (Math.PI * 2) + 2) % 1) * points.length
    const i = Math.floor(at)
    const [p, q] = [points[i % points.length], points[(i + 1) % points.length]]
    return p + (q - p) * (at - i) + shape(a)
  }
}

/**
 * Cloth around an upright axis: half as wide as `wide(y)`, as deep as `deep(y)`, moved forward by
 * `lean(y)`. It is a shell below `open`, and full above it. `gap(y)` opens it in front: half that angle.
 */
export function drape({ wide, deep, lean = () => 0, fold = () => 0, low, high, thick = 0.022, open = 99, gap, round = 0.012 }) {
  const floor = typeof low === 'function' ? low : () => low
  const across = (x, y, z) => {
    const h = Math.min(y, high)
    const [w, d] = [wide(h), deep(h)]
    const [p, q] = [x / w, (z - lean(h)) / d]
    const k = hypot(p, q)
    return [k < 0.05 ? -Math.min(w, d) : (k * (k - 1)) / hypot(p / w, q / d), Math.atan2(p, q), w]
  }
  const cloth = (x, y, z) => {
    if (y > high + 0.08) return y - high
    const [r, a, w] = across(x, y, z)
    if (r > 0.12) return r * 0.75
    const out = (r - fold(a, y)) * 0.82
    // Thicker than cloth is: with the triangles of the game its two sides would cross.
    let wall = Math.max(out, -out - thick - 0.012 - 0.6 * smooth(open, open + 0.05, y))
    if (gap) wall = -melt(-wall, -(gap(y) - Math.abs(a)) * w * 0.7, round)
    return -melt(-wall, -Math.max((floor(a) - y) * 0.75, y - high), round)
  }
  /** On which of its two sides a point is. The normal does not say it where a fold is steep. */
  cloth.isInside = (x, y, z) => {
    const [r, a] = across(x, y, z)
    return y < open && (r - fold(a, y)) * 0.82 < -0.6 * (thick + 0.012)
  }
  return cloth
}

// ---------------------------------------------------------------- lighter meshes

/** A field remembered at the corners of a grid and guessed between them: it is asked forty times for each point. */
function remembered(field, grid) {
  const low = grid.map((g) => g[0])
  const high = grid.map((g) => g[2])
  const [nx, ny, nz] = grid.map(([a, step, b]) => Math.max(1, Math.ceil((b - a) / step - 1e-6)))
  const [sx, sy, sz] = [(high[0] - low[0]) / nx, (high[1] - low[1]) / ny, (high[2] - low[2]) / nz]
  const known = new Float32Array((nx + 1) * (ny + 1) * (nz + 1)).fill(NaN)
  const corner = (i, j, k) => {
    const at = i + (nx + 1) * (j + (ny + 1) * k)
    const v = known[at]
    return v === v ? v : (known[at] = field(low[0] + i * sx, low[1] + j * sy, low[2] + k * sz))
  }
  return (x, y, z) => {
    const [cx, cy, cz] = [clamp(x, low[0], high[0]), clamp(y, low[1], high[1]), clamp(z, low[2], high[2])]
    const off = x === cx && y === cy && z === cz ? 0 : Math.sqrt((x - cx) ** 2 + (y - cy) ** 2 + (z - cz) ** 2)
    const [u, v, w] = [(cx - low[0]) / sx, (cy - low[1]) / sy, (cz - low[2]) / sz]
    const i = Math.min(Math.floor(u + 1e-6), nx - 1)
    const j = Math.min(Math.floor(v + 1e-6), ny - 1)
    const k = Math.min(Math.floor(w + 1e-6), nz - 1)
    const [a, b, c] = [u - i, v - j, w - k]
    const row = (j, k) => {
      if (a < 1e-5) return corner(i, j, k)
      const d = corner(i, j, k)
      return d + (corner(i + 1, j, k) - d) * a
    }
    const face = (k) => {
      if (b < 1e-5) return row(j, k)
      const d = row(j, k)
      return d + (row(j + 1, k) - d) * b
    }
    if (c < 1e-5) return face(k) + off
    const d = face(k)
    return d + (face(k + 1) - d) * c + off
  }
}

/** How much larger than written the cells are: the file keeps one triangle in ten. What is thin would tear. */
const coarse = (step) => (step > 0.0145 ? 1.36 : step > 0.0119 ? 1.2 : 1)

/** Sculpts a field between two corners, with cells of `step`. */
export function mould(statue, name, field, [low, high], step, paint, at = WORLD) {
  step *= coarse(step)
  const grid = uniform(low, high, step)
  const quick = remembered(field, grid)
  const raw = new Statue()
  // Only the skin keeps its cells as small as they are written, so here everything is skin.
  raw.sculpt('skin', quick, grid, () => C.black)
  const { p, n, i } = raw.bag('skin')
  const [points, normals, colors, faces] = [[], [], [], []]
  for (let v = 0; v < p.length; v += 3) {
    let here = [p[v], p[v + 1], p[v + 2]]
    here = add(here, [n[v], n[v + 1], n[v + 2]], clamp(-field(...here), -step * 0.5, step * 0.5))
    const up = slope(field, here, step * 0.4)
    points.push(outside(at, here))
    normals.push(turned(at, up))
    colors.push(paint(here, up))
  }
  for (let f = 0; f < i.length; f += 3) faces.push([i[f], i[f + 1], i[f + 2]])
  statue.put(name, points, normals, colors, faces)
  statue.solids.push({ at, field: quick, low, high, isHeld: name.endsWith('.weapon'), isBelt: name.endsWith('.belt') })
}
/**
 * Cloth with a border of another matter, `wide` and a little higher than it. `edge` is how far a
 * place is from the hem. They are two meshes, so that their colours stay apart in the game too.
 */
export function bordered(statue, name, trim, field, edge, wide, corners, step, paint, gold, at = WORLD) {
  mould(statue, name, (x, y, z) => {
    const d = field(x, y, z)
    return d > 0.08 ? d : Math.max(d, (wide - 0.012 - edge(x, y, z)) * 0.8)
  }, corners, step, paint, at)
  mould(statue, trim, (x, y, z) => {
    const d = field(x, y, z) - 0.0075
    return d > 0.08 ? d : -melt(-d, -(edge(x, y, z) - wide) * 0.8, 0.01)
  }, corners, step, gold, at)
}
/** The same field, that far from its box only says how far the box is. */
export const nearby = (field, [low, high]) => {
  const [a, b, c, d, e, f] = [...low, ...high]
  return (x, y, z) => {
    const p = Math.max(a - x, x - d, 0)
    const q = Math.max(b - y, y - e, 0)
    const r = Math.max(c - z, z - f, 0)
    const far = p * p + q * q + r * r
    return far > 0.017 ? Math.sqrt(far) : field(x, y, z)
  }
}
/** The box around some points, `by` larger. */
export const room = (by, ...points) => [Math.min, Math.max].map((pick, k) =>
  [0, 1, 2].map((e) => pick(...points.map((p) => p[e])) + (k ? by : -by)))

// ---------------------------------------------------------------- paint

/** From dark to light through some colours. */
export const ramp = (...colors) => {
  const list = colors.map((c) => (typeof c === 'number' ? hex(c) : c))
  return (t) => {
    const at = clamp(t) * (list.length - 1)
    const i = Math.min(Math.floor(at), list.length - 2)
    return mix(list[i], list[i + 1], at - i)
  }
}
/** Large soft stains, and small ones. */
export const stain = ([x, y, z], scale = 9) =>
  noise(x * scale, y * scale * 0.6, z * scale) * 0.65 + noise(x * scale * 3.1, y * scale * 2, z * scale * 3.1) * 0.35 - 0.5
/** A matter painted with a ramp: what looks up is lighter, and the stains are `rough`. */
export const wash = (colors, { rough = 0.5, middle = 0.5, up = 0.18, scale = 9 } = {}) => (p, n) =>
  colors(middle + up * n[1] + rough * stain(p, scale))

export const TONES = {
  leather: ramp(0x2c1a16, 0x5b3826, 0x8a5a38, 0xb07c4c),
  dark: ramp(0x1d1418, 0x3a2622, 0x5d4030, 0x7d5a40),
  iron: ramp(0x1c1a22, 0x3c3a46, 0x646272, 0x9896a6),
  rust: ramp(0x2c1512, 0x5c2c1a, 0x8c4824, 0xb47442),
  bronze: ramp(0x2a1812, 0x5e381c, 0x98622c, 0xdca458),
  bone: ramp(0x6b4e3a, 0xb09070, 0xdcc8a2, 0xf6ead0),
  wood: ramp(0x2b1a17, 0x523425, 0x7d5236, 0xa97a4e),
}
/** Iron that nobody has cleaned: rust where it stains. */
export const rusty = (share = 0.4) => (p, n) => {
  const clean = TONES.iron(0.55 + 0.25 * n[1] + 0.5 * stain(p, 14))
  return mix(clean, TONES.rust(0.5 + 0.7 * stain(p, 22)), smooth(0.62 - share, 0.72 - share, stain([p[2], p[0], p[1]], 11) + 0.5))
}

// ---------------------------------------------------------------- from the statue to the game

/** Paints light and shade as `finish` does, matter by matter, and gives the group with its feet where they were. */
export function done(statue, name) {
  const painted = {}
  for (const [part, bag] of Object.entries(statue.bags)) {
    const [matter, where] = part.split('.')
    // At rest the weapon goes through the body, but it will move away: they do not see each other.
    const some = new Statue()
    const around = [0, 1, 2].map((e) => {
      let [low, high] = [Infinity, -Infinity]
      for (let i = e; i < bag.p.length; i += 3) {
        low = Math.min(low, bag.p[i])
        high = Math.max(high, bag.p[i])
      }
      return [low - 0.09, high + 0.09]
    })
    some.solids = statue.solids.filter((one) => one.isHeld === (where === 'weapon')
      && (one.at !== WORLD || around.every(([low, high], e) => one.low[e] < high && one.high[e] > low)))
    // On metal so thin the worn edges would be everywhere, and white: bronze wears as stone does.
    const as = matter === 'metal' ? 'stone' : matter
    // What is under a belt stays: the hips turn, and one would see a hole. `finish` asks this far only for what is hidden.
    const fixed = new Statue()
    fixed.solids = some.solids.filter((one) => where === 'belt' || !one.isBelt)
    const one = { bags: { [as]: bag }, near: (p, reach) => (reach === 0.02 ? fixed : some).near(p, reach) }
    finish(one)
    painted[part] = one.bags[as]
  }
  statue.bags = painted
  let [low, high] = [Infinity, -Infinity]
  for (const { p } of Object.values(painted)) for (let i = 1; i < p.length; i += 3) {
    low = Math.min(low, p[i])
    high = Math.max(high, p[i])
  }
  const group = cast(statue, name, high - low)
  group.position.y = low
  for (const part of group.children) part.material.name = part.name.split('.')[0]
  return group
}

/** A light that shines by itself: `core` in the middle, `edge` around. */
export const shining = (core, edge) => {
  const [a, b] = [hex(core), hex(edge)]
  return (_, n) => mix(b, a, smooth(-0.2, 0.9, n[2] * 0.5 + n[1] * 0.6))
}
