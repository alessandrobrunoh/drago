/**
 * The body of the hero of `docs/designs/reference-hero.png`: tunic, arms, belt, trousers, boots.
 *
 * Big smooth masses first, then folds placed one by one. A fold is traced on the picture, in
 * its pixels, thrown on the cloth like a shadow and raised there: a crisp crest, soft feet,
 * a valley on one side, and it dies where the cloth is not pulled any more.
 */
import { LEFT, RIGHT } from './hero-pose.js'
import {
  C, Statue, WORLD, add, across, around, blend, box, carve, clamp, cross, dot, egg, hex, melt, mix, outside, paints, place, seg,
  slope, smooth, sub, turned, uniform, unit, way, within, worked,
} from './sculpt.js'

/** The paint of the workshop with its stains held back: here the folds must speak, not the brush. */
export const calm = (base, paint) => (p) => mix(base, paint(p), 0.35)
const BROWN = hex(0x6b4a35)
const BOOT = mix(C.leather, C.leatherDark, 0.45)
export const navy = calm(C.navy, paints.cloth)
export const trousers = calm(BROWN, worked(BROWN, hex(0x412b22), hex(0x8d6547)))
export const boots = calm(BOOT, worked(BOOT, C.leatherDark, C.leather))
const skin = (p, n) => mix(C.skin, C.skinRed, 0.25 * smooth(0.2, -0.8, n[1]))

// ---------------------------------------------------------------- shapes

/** `Math.hypot` is ten times slower, and the fields ask it all the time. */
export const hypot = (a, b) => Math.sqrt(a * a + b * b)
/** The same thing on his other side. */
export const flip = (side, field) => (side > 0 ? field : (x, y, z) => field(-x, y, z))
export const twin = (field) => (x, y, z) => field(Math.abs(x), y, z)
/** Where all the fields are: the opposite of `blend`, with edges `k` round. */
export const meet = (k, ...fields) => (x, y, z) => {
  let d = fields[0](x, y, z)
  for (let i = 1; i < fields.length; i++) d = -melt(-d, -fields[i](x, y, z), k)
  return d
}
/** Under a plane through `o` that looks along `n`. */
export const under = (o, n) => {
  const [a, b, c] = unit(n)
  const k = o[0] * a + o[1] * b + o[2] * c
  return (x, y, z) => x * a + y * b + z * c - k
}
/** An upright oval column whose half axes at height `y` are `wide(y)` and `deep(y)`. */
export const column = (wide, deep) => (x, y, z) => {
  const [a, b] = [wide(y), deep(y)]
  const k = hypot(x / a, z / b)
  if (k < 0.05) return -Math.min(a, b)
  return (k * (k - 1)) / hypot(x / a / a, z / b / b)
}
/** Distance from a polygon drawn on a plane, negative inside. */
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
/** A sheet that lies `off` above `body`, `thick`, only where `region` is negative; its hem is `round`. */
export const sheet = (body, region, off, thick = 0.02, round = 0.006) => (x, y, z) => {
  const r = region(x, y, z)
  if (r > 0.06) return r
  const b = Math.abs(body(x, y, z) - off + thick / 2) - thick / 2
  return -melt(-b, -r, round)
}

// ---------------------------------------------------------------- lighter meshes

/**
 * A field remembered at the corners of a grid, and guessed between them. A mesh asks its
 * field forty times for each point; with this the true one, slow, answers about six times.
 */
export function remembered(field, grid) {
  const [low, high] = [grid.map((g) => g[0]), grid.map((g) => g[2])]
  const count = grid.map(([a, step, b]) => Math.max(1, Math.ceil((b - a) / step - 1e-6)))
  const [sx, sy, sz] = count.map((n, i) => (high[i] - low[i]) / n)
  const [nx, ny, nz] = count
  const known = new Float32Array((nx + 1) * (ny + 1) * (nz + 1)).fill(NaN)
  const corner = (i, j, k) => {
    const at = i + (nx + 1) * (j + (ny + 1) * k)
    const v = known[at]
    return v === v ? v : (known[at] = field(low[0] + i * sx, low[1] + j * sy, low[2] + k * sz))
  }
  return (x, y, z) => {
    const cx = clamp(x, low[0], high[0])
    const cy = clamp(y, low[1], high[1])
    const cz = clamp(z, low[2], high[2])
    const off = x === cx && y === cy && z === cz ? 0 : Math.sqrt((x - cx) ** 2 + (y - cy) ** 2 + (z - cz) ** 2)
    const u = (cx - low[0]) / sx
    const v = (cy - low[1]) / sy
    const w = (cz - low[2]) / sz
    const i = Math.min(Math.floor(u + 1e-6), nx - 1)
    const j = Math.min(Math.floor(v + 1e-6), ny - 1)
    const k = Math.min(Math.floor(w + 1e-6), nz - 1)
    const a = u - i
    const b = v - j
    const c = w - k
    const row = (j, k) => {
      if (a < 1e-5) return corner(i, j, k)
      if (a > 0.99999) return corner(i + 1, j, k)
      const d = corner(i, j, k)
      return d + (corner(i + 1, j, k) - d) * a
    }
    const face = (k) => {
      if (b < 1e-5) return row(j, k)
      if (b > 0.99999) return row(j + 1, k)
      const d = row(j, k)
      return d + (row(j + 1, k) - d) * b
    }
    if (c < 1e-5) return face(k) + off
    if (c > 0.99999) return face(k + 1) + off
    const d = face(k)
    return d + (face(k + 1) - d) * c + off
  }
}

/**
 * Sculpts with small cells, then takes away the points that say nothing: broad smooth masses
 * need few triangles, folds and hems keep theirs. `error` is how far the surface may move.
 * The points that stay go on the true surface. A `rough` statue
 * (`sculptures/sketch.js`) has its own way to do all this, faster.
 */
export function model(statue, error, name, field, grid, paint, at = WORLD) {
  if (statue.rough) return statue.sculpt(name, field, grid, paint, at)
  const quick = remembered(field, grid)
  const raw = new Statue()
  // Only the skin keeps its cells as small as they are written, so here everything is skin.
  raw.sculpt('skin', quick, grid, () => C.black)
  const bag = statue.bag(name)
  const { p, n, i } = raw.bag('skin')
  const step = grid[0][1]
  const place = new Map()
  const faces = slim(p, n, i, error)
  // In a mirrored place every face looks inwards.
  if (dot(cross(at.x, at.y), at.z) < 0) faces.reverse()
  for (const v of faces) {
    if (!place.has(v)) {
      place.set(v, bag.p.length / 3)
      let here = [p[v * 3], p[v * 3 + 1], p[v * 3 + 2]]
      here = add(here, [n[v * 3], n[v * 3 + 1], n[v * 3 + 2]], clamp(-field(...here), -step * 0.5, step * 0.5))
      const up = slope(field, here, step * 0.45)
      bag.p.push(...outside(at, here))
      bag.n.push(...turned(at, up))
      bag.c.push(...paint(here, up))
    }
    bag.i.push(place.get(v))
  }
  statue.solids.push({ at, field: quick, low: grid.map((g) => g[0]), high: grid.map((g) => g[2]) })
}

/** A millimetre, for a man 1.9 metres tall. */
export const FINE = 0.0011

/** Closes the edges that change the surface least, a few rounds, each less severe. */
function slim(p, n, index, error) {
  const count = p.length / 3
  let faces = Int32Array.from(index)
  // The planes around each point, as a quadric.
  const Q = new Float64Array(count * 10)
  const plane = new Float64Array(3)
  const normal = (a, b, c) => {
    const [ux, uy, uz] = [p[b * 3] - p[a * 3], p[b * 3 + 1] - p[a * 3 + 1], p[b * 3 + 2] - p[a * 3 + 2]]
    const [vx, vy, vz] = [p[c * 3] - p[a * 3], p[c * 3 + 1] - p[a * 3 + 1], p[c * 3 + 2] - p[a * 3 + 2]]
    plane[0] = uy * vz - uz * vy
    plane[1] = uz * vx - ux * vz
    plane[2] = ux * vy - uy * vx
    return Math.sqrt(plane[0] ** 2 + plane[1] ** 2 + plane[2] ** 2)
  }
  for (let f = 0; f < faces.length; f += 3) {
    const long = normal(faces[f], faces[f + 1], faces[f + 2])
    if (!long) continue
    const [a, b, c] = [plane[0] / long, plane[1] / long, plane[2] / long]
    const d = -(a * p[faces[f] * 3] + b * p[faces[f] * 3 + 1] + c * p[faces[f] * 3 + 2])
    const terms = [a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d]
    for (let e = 0; e < 3; e++) for (let k = 0; k < 10; k++) Q[faces[f + e] * 10 + k] += terms[k]
  }
  /** What it costs to move `from` on `to`, their normals too. */
  const cost = (from, to) => {
    const [x, y, z] = [p[to * 3], p[to * 3 + 1], p[to * 3 + 2]]
    const q = from * 10
    const off = Q[q] * x * x + 2 * Q[q + 1] * x * y + 2 * Q[q + 2] * x * z + 2 * Q[q + 3] * x + Q[q + 4] * y * y
      + 2 * Q[q + 5] * y * z + 2 * Q[q + 6] * y + Q[q + 7] * z * z + 2 * Q[q + 8] * z + Q[q + 9]
    const turn = 1 - (n[from * 3] * n[to * 3] + n[from * 3 + 1] * n[to * 3 + 1] + n[from * 3 + 2] * n[to * 3 + 2])
    const long = (p[from * 3] - x) ** 2 + (p[from * 3 + 1] - y) ** 2 + (p[from * 3 + 2] - z) ** 2
    return Math.abs(off) + turn * long * 0.25
  }
  const start = new Int32Array(count + 1)
  for (let round = 1; round <= 9; round++) {
    const limit = (error * (round / 9)) ** 2
    start.fill(0)
    for (const v of faces) start[v + 1]++
    for (let v = 0; v < count; v++) start[v + 1] += start[v]
    const fill = start.slice()
    const near = new Int32Array(faces.length)
    for (let e = 0; e < faces.length; e++) near[fill[faces[e]]++] = Math.floor(e / 3)
    const busy = new Uint8Array(count)
    const goes = new Int32Array(count).fill(-1)
    for (let from = 0; from < count; from++) {
      if (busy[from] || start[from] === start[from + 1]) continue
      let [best, to] = [limit, -1]
      for (let k = start[from]; k < start[from + 1]; k++) for (let e = 0; e < 3; e++) {
        const other = faces[near[k] * 3 + e]
        if (other === from || busy[other]) continue
        const price = cost(from, other)
        if (price < best) [best, to] = [price, other]
      }
      if (to < 0) continue
      // No face may turn over, nor become a needle; and the two must share just two faces.
      let [fine, shared] = [true, 0]
      for (let k = start[from]; fine && k < start[from + 1]; k++) {
        const f = near[k] * 3
        const corner = [faces[f], faces[f + 1], faces[f + 2]]
        if (corner.includes(to)) {
          shared++
          continue
        }
        const old = normal(...corner)
        const [a, b, c] = plane
        const now = normal(...corner.map((v) => (v === from ? to : v)))
        fine = a * plane[0] + b * plane[1] + c * plane[2] > 0.6 * old * now && now > 1e-9
      }
      if (!fine || shared !== 2) continue
      goes[from] = to
      for (let k = 0; k < 10; k++) Q[to * 10 + k] += Q[from * 10 + k]
      for (const v of [from, to]) for (let k = start[v]; k < start[v + 1]; k++) {
        for (let e = 0; e < 3; e++) busy[faces[near[k] * 3 + e]] = 1
      }
    }
    const left = []
    for (let f = 0; f < faces.length; f += 3) {
      const [a, b, c] = [0, 1, 2].map((e) => (goes[faces[f + e]] < 0 ? faces[f + e] : goes[faces[f + e]]))
      if (a !== b && b !== c && a !== c) left.push(a, b, c)
    }
    faces = Int32Array.from(left)
  }
  return faces
}

// ---------------------------------------------------------------- folds

/** From the pixels of the picture to metres: the ground is at 596, and he leans, so his `middle` moves. */
const PIXEL = 1 / 291
const [CHEST, LEGS] = [299, 291]
const metres = ([x, y], middle = CHEST) => [(x - middle) * PIXEL, (596 - y) * PIXEL]

/** Throws points of the picture on a field, seen from `yaw` degrees around him. */
const trace = (field, points, middle, yaw = 0) => {
  const a = (yaw * Math.PI) / 180
  const [right, front] = [[Math.cos(a), 0, -Math.sin(a)], [Math.sin(a), 0, Math.cos(a)]]
  return points.map((pixel) => {
    const [x, y] = metres(pixel, middle)
    let p = add(add([0, y, 0], right, x), front, 0.45)
    let [near, best] = [p, Infinity]
    for (let i = 0; i < 90 && best > 0.0015; i++) {
      const d = field(...p)
      if (d < best) [near, best] = [p, d]
      p = add(p, front, -Math.max(d * 0.7, 0.004))
    }
    // Beside the silhouette the ray misses: the nearest point is good.
    for (let i = 0; i < 6; i++) near = add(near, slope(field, near), -field(...near) * 0.9)
    return near
  })
}

/**
 * One fold along `path`, `wide` on each side and `high`; a negative one is a groove. `lean`
 * makes the slope at the right of the path steeper, with a `valley` at its foot. It grows and
 * dies in the first and last part of its way, `from` and `to`.
 */
export function fold(field, path, wide, high, { lean = 0, valley = 0, from = 0.25, to = 0.35, crisp = 0.12 } = {}) {
  const line = way(path, path.length * 2 + 1).map(({ u, p, t }) => {
    const n = slope(field, p, 0.012)
    return { u, p, n, side: unit(cross(t, n)) }
  })
  const reach = wide * (valley ? Math.max(1.4, 2.05 / (1 + lean)) : 1.4)
  const low = [0, 1, 2].map((i) => Math.min(...line.map(({ p }) => p[i])) - reach)
  const top = [0, 1, 2].map((i) => Math.max(...line.map(({ p }) => p[i])) + reach)
  const steps = line.slice(1).map((b, i) => {
    const e = sub(b.p, line[i].p)
    return { a: line[i], b, e, p: line[i].p, long: dot(e, e) || 1 }
  })
  const [lx, ly, lz, tx, ty, tz] = [...low, ...top]
  const far = reach * reach
  // Asked millions of times: no lists are made in here.
  return (x, y, z) => {
    if (x < lx || y < ly || z < lz || x > tx || y > ty || z > tz) return 0
    let best = far
    let on = null
    let k = 0
    for (let i = 0; i < steps.length; i++) {
      const step = steps[i]
      const p = step.p
      const e = step.e
      const vx = x - p[0]
      const vy = y - p[1]
      const vz = z - p[2]
      let t = (vx * e[0] + vy * e[1] + vz * e[2]) / step.long
      t = t < 0 ? 0 : t > 1 ? 1 : t
      const ax = vx - e[0] * t
      const ay = vy - e[1] * t
      const az = vz - e[2] * t
      const d = ax * ax + ay * ay + az * az
      if (d < best) {
        best = d
        on = step
        k = t
      }
    }
    if (!on) return 0
    const { a, b, e } = on
    const vx = x - a.p[0] - e[0] * k
    const vy = y - a.p[1] - e[1] * k
    const vz = z - a.p[2] - e[2] * k
    const [m, o, r, q] = [a.n, b.n, a.side, b.side]
    const deep = vx * (m[0] + (o[0] - m[0]) * k) + vy * (m[1] + (o[1] - m[1]) * k) + vz * (m[2] + (o[2] - m[2]) * k)
    const right = vx * (r[0] + (q[0] - r[0]) * k) + vy * (r[1] + (q[1] - r[1]) * k) + vz * (r[2] + (q[2] - r[2]) * k)
    const flat = Math.sqrt(Math.max(best - deep * deep, 0))
    const s = (right < 0 ? -flat : flat) / wide
    const tight = s > 0 ? s * (1 + lean) : -s * (1 - lean * 0.4)
    const crest = Math.max(0, 1 + crisp - Math.sqrt(tight * tight + crisp * crisp))
    const foot = valley ? Math.max(0, 1 - Math.abs(s * (1 + lean) - 1.05) / 0.95) : 0
    const u = a.u + (b.u - a.u) * k
    const alive = (from ? smooth(0, from, u) : 1) * (to ? smooth(1, 1 - to, u) : 1)
    return high * alive * (crest * crest - valley * foot * foot * (3 - 2 * foot))
  }
}
/** The body with all its folds. */
export const folded = (field, folds) => (x, y, z) => {
  let d = field(x, y, z)
  if (Math.abs(d) > 0.055) return d
  for (const lift of folds) d -= lift(x, y, z)
  return d
}
/** Folds traced on one field: `[points, wide, high, options, yaw]`. */
export const traced = (field, middle, list) => folded(field, list.map(([points, wide, high, options, yaw]) =>
  fold(field, trace(field, points, middle, yaw), wide, high, options)))

// ---------------------------------------------------------------- tunic

export const chest = blend(0.055,
  egg([0, 1.3, -0.015], [0.198, 0.2, 0.13]),
  egg([0, 1.36, 0.045], [0.18, 0.09, 0.068]),
  egg([-0.095, 1.37, -0.08], [0.1, 0.11, 0.055]), egg([0.095, 1.37, -0.08], [0.1, 0.11, 0.055]),
  // Lower in the middle: the neck comes out there, inside the scarf.
  seg([0, 1.395, -0.022], [-0.15, 1.44, -0.022], 0.066), seg([-0.15, 1.44, -0.022], [-0.22, 1.443, -0.022], 0.066),
  seg([0, 1.395, -0.022], [0.15, 1.44, -0.022], 0.066), seg([0.15, 1.44, -0.022], [0.22, 1.443, -0.022], 0.066),
  seg([-0.24, 1.4, -0.018], [0.24, 1.4, -0.018], 0.078),
  egg([0, 1.17, 0.002], [0.172, 0.13, 0.124]))
/** The cloth hangs a little over the belt and goes back under it; the sleeves are sewn on a clean edge. */
const armhole = twin(meet(0.02, under([0.232, 1.415, 0], [-0.19, 0.058, 0]), under([0, 1.315, 0], [0, -1, 0])))
export const tunic = carve(0.008, blend(0.03, chest, egg([0, 1.122, 0.004], [0.2, 0.052, 0.152])), armhole)

export function trunk(statue, paint = navy) {
  const cloth = traced(tunic, CHEST, [
    // The hammock: from one side of the waist to the other, under the breast.
    [[[246, 226], [251, 246], [263, 260], [284, 269], [306, 264], [320, 250], [331, 234]], 0.04, 0.016, { lean: 0.3, valley: 0.4, crisp: 0.35 }],
    // Down from the left breast, long and soft.
    [[[345, 210], [325, 229], [300, 246], [272, 254]], 0.055, -0.012, { crisp: 0.5 }],
    // The blouse is pinched over the belt.
    [[[246, 262], [258, 270], [274, 275], [296, 277]], 0.026, -0.009, { crisp: 0.3 }],
    [[[348, 262], [336, 267], [318, 272], [300, 275]], 0.03, 0.008, { lean: -0.3, crisp: 0.2 }],
    // Pulled to the armpits.
    [[[236, 166], [242, 184], [241, 206]], 0.03, 0.008, { to: 0.5, crisp: 0.3 }],
    [[[360, 168], [354, 186], [356, 206]], 0.03, 0.008, { to: 0.5, crisp: 0.3 }],
    [[[239, 214], [250, 226], [268, 234]], 0.03, -0.008, { from: 0.1, crisp: 0.3 }],
    [[[355, 212], [348, 224], [336, 232]], 0.028, -0.006, { from: 0.1, crisp: 0.3 }],
    // Behind: two that go down to the waist, and the hollow of the spine.
    [[[250, 205], [268, 236], [296, 262]], 0.034, 0.011, { lean: 0.4, valley: 0.4 }, 180],
    [[[345, 212], [330, 240], [306, 258]], 0.03, 0.01, { lean: -0.4 }, 180],
    [[[296, 180], [296, 215], [296, 250]], 0.045, -0.01, { crisp: 0.5 }, 180],
    [[[244, 262], [275, 274], [318, 272], [350, 262]], 0.024, -0.009, {}, 180],
    // At the sides.
    [[[318, 206], [304, 234], [286, 262]], 0.028, 0.011, { lean: 0.4, valley: 0.4 }, 90],
    [[[274, 206], [288, 234], [306, 262]], 0.028, 0.011, { lean: -0.4 }, -90],
  ])
  const field = meet(0.01, cloth, under([0, 1.055, 0], [0, -1, 0]))
  model(statue, FINE, 'cloth', field, uniform([-0.29, 1.045, -0.2], [0.29, 1.53, 0.2], 0.0074), paint)
}

// ---------------------------------------------------------------- arms

export function sleeve(statue, { side, shoulder, sleeve: end, elbow }, paint = navy, rolled = (p) => mix(navy(p), C.navyLight, 0.25)) {
  const s = (x, y, z) => [x * side, y, z]
  const down = unit(sub(elbow, shoulder))
  const out = across([side, 0, 0], down)
  const on = (t, by = 0) => add(mix(shoulder, end, t), out, by)
  const arm = blend(0.035,
    egg(s(0.244, 1.408, -0.018), [0.079, 0.09, 0.08]),
    // It swells and ends before the roll, so that a deep crease divides them.
    seg(on(0.1, 0.01), on(0.36, 0.014), 0.08, 0.088),
    seg(on(0.3, -0.01), on(0.66, -0.02), 0.076, 0.068))
  const folds = side < 0
    // Two valleys that open from the armpit, with a soft swelling between them.
    ? [
      [[[240, 211], [226, 206], [208, 201]], 0.03, -0.011, { from: 0, to: 0.7, crisp: 0.4 }],
      [[[242, 226], [228, 226], [212, 217]], 0.026, -0.01, { from: 0, to: 0.7, crisp: 0.4 }],
      [[[206, 196], [214, 212], [228, 226]], 0.04, 0.006, { from: 0.4, crisp: 0.5 }],
    ]
    : [
      [[[355, 209], [369, 201], [388, 197]], 0.03, -0.011, { from: 0, to: 0.7, crisp: 0.4 }],
      [[[354, 224], [368, 225], [384, 214]], 0.026, -0.01, { from: 0, to: 0.7, crisp: 0.4 }],
      [[[392, 194], [382, 212], [368, 227]], 0.04, 0.006, { from: 0.4, crisp: 0.5 }],
    ]
  model(statue, FINE, 'cloth', traced(arm, CHEST, folds), around([shoulder, on(1)], 0.115, 0.0068), paint)

  // Rolled up: thick turns of cloth, one leaning on the other, over the lining.
  const turn = (t, lean, radius, thick, by = 0.012) => {
    const axis = unit(add(down, out, lean))
    const at = place(on(t, by), axis, [0, 0, 1])
    // The section is taller than deep, so that it is a band and not a sausage.
    return within(at, (x, y, z) => {
      const r = hypot(x, y) - radius
      const bulge = hypot(r * 1.15, z * 0.82)
      return (bulge - thick) * 0.85
    })
  }
  // They cross: near each other outside, apart towards the body.
  const roll = blend(0.007,
    turn(0.72, 0.46, 0.075, 0.023, 0.014),
    turn(0.89, 0.56, 0.077, 0.022, 0.012),
    turn(1.05, 0.44, 0.071, 0.021, 0.01))
  const inner = meet(0.004, seg(on(0.6, 0.01), on(1.35, 0.006), 0.07, 0.06), under(on(1.22), down))
  model(statue, FINE, 'cloth', blend(0.004, roll, inner), around([on(0.7), on(1.15)], 0.12, 0.0062), rolled)
}

export function forearm(statue, { side, elbow, wrist, fist: middle }, paint = skin) {
  const along = unit(sub(wrist, elbow))
  const out = across([side, 0.6, 0.25], along)
  const front = across([0, 0.3, 1], along)
  const on = (t, a = 0, b = 0) => add(add(mix(elbow, wrist, t), out, a), front, b)
  const muscles = blend(0.022,
    seg(on(-0.25), on(0.5), 0.05, 0.046),
    seg(on(0.4), on(1.1), 0.045, 0.036),
    // The long one over the bone, from above the elbow to the thumb.
    seg(on(-0.22, 0.022, 0.006), on(0.32, 0.028, 0.012), 0.04, 0.04),
    seg(on(0.32, 0.028, 0.012), on(0.95, 0.006, 0.01), 0.04, 0.022),
    // The mass that closes the hand.
    seg(on(0, -0.03, 0.004), on(0.36, -0.026, 0.012), 0.046, 0.04),
    seg(on(0.36, -0.026, 0.01), on(0.92, -0.012, 0.012), 0.038, 0.02))
  const groove = fold(muscles, [on(-0.1, 0.002, 0.06), on(0.3, 0, 0.055), on(0.72, 0.002, 0.045)].map((p) =>
    add(p, slope(muscles, p), -muscles(...p))), 0.02, -0.006, { crisp: 0.3 })
  // Arm and hand are one skin, cut in two at the wrist because the hand needs smaller cells.
  const hand = fist({ side, fist: middle })
  const limb = blend(0.03, folded(muscles, [groove]), within(hand.at, hand.flesh))
  const beyond = under(outside(hand.at, [0, -0.034, 0]), along)
  // Past the cut each half dives under the other, so that no crack shows.
  const half = (way) => (x, y, z) => {
    const past = beyond(x, y, z) * way
    return past > 0.06 ? past : Math.max(limb(x, y, z) + 0.006 * smooth(0.003, 0.014, past), past - 0.014)
  }
  model(statue, FINE * 0.8, 'skin', half(1), around([elbow, wrist], 0.09, 0.006), paint)
  model(statue, FINE * 0.6, 'skin', within(from(hand.at), half(-1)),
    uniform([-0.065, -0.09, -0.085], [0.136, 0.18, 0.114], 0.0052), paint, hand.at)
}
/** The way back: gives to a field of the world the points of the place `at`. */
export const from = (at) => ({
  o: [-dot(at.o, at.x), -dot(at.o, at.y), -dot(at.o, at.z)],
  x: [at.x[0], at.y[0], at.z[0]], y: [at.x[1], at.y[1], at.z[1]], z: [at.x[2], at.y[2], at.z[2]],
})

/** A closed hand. Its x is where the palm looks, y goes to the knuckles, z is where the thumb is. */
export function fist({ side, fist: middle }) {
  const mirror = ([x, y, z]) => [x * side, y, z]
  const y = unit([0.52, -0.66, 0.54])
  const z = across([-0.05, 0.62, 0.78], y)
  const x = cross(y, z)
  const at = { o: [0, 0, 0], x: mirror(x), y: mirror(y), z: mirror(z) }
  at.o = sub(middle, turned(at, [0.026, 0.068, 0]))
  const big = 1.3

  const fingers = [0.0415, 0.0135, -0.0145, -0.0405].map((h, i) => {
    const r = [0.0172, 0.0172, 0.0165, 0.015][i]
    const k = [0.098, 0.102, 0.097, 0.088][i]
    const reach = [1, 1.04, 1, 0.92][i]
    const chain = [[-0.006, k, h], [0.05 * reach, k + 0.013, h], [0.064 * reach, k - 0.034, h], [0.032, k - 0.052, h]]
    return blend(0.003, seg(chain[0], chain[1], r * 1.08, r), seg(chain[1], chain[2], r, r * 0.95), seg(chain[2], chain[3], r * 0.95, r * 0.85))
  })
  const palm = blend(0.024, box([0, 0.054, 0], [0.024, 0.048, 0.052], 0.02),
    egg([0.006, 0.012, 0.004], [0.032, 0.04, 0.042]), egg([0.026, 0.056, 0.016], [0.032, 0.048, 0.026]))
  // The thumb closes on the fingers and ends flat.
  const thumb = blend(0.008, seg([0.012, 0.01, 0.036], [0.054, 0.042, 0.054], 0.026, 0.021),
    meet(0.009, seg([0.054, 0.042, 0.054], [0.08, 0.092, 0.04], 0.0205, 0.02), under([0.08, 0.094, 0.04], [0.45, 0.85, -0.3])))
  const reach = box([0.03, 0.05, 0.004], [0.075, 0.08, 0.08], 0.02)
  const flesh = (a, b, c) => {
    a /= big; b /= big; c /= big
    const far = reach(a, b, c)
    if (far > 0.05) return far * big
    let f = fingers[0](a, b, c)
    for (let i = 1; i < 4; i++) f = melt(f, fingers[i](a, b, c), 0.005)
    return melt(melt(palm(a, b, c), f, 0.009), thumb(a, b, c), 0.004) * big
  }
  return { at, flesh }
}

// ---------------------------------------------------------------- trousers

export const pelvis = blend(0.05, egg([0, 0.95, -0.005], [0.18, 0.12, 0.13]),
  egg([-0.075, 0.905, -0.055], [0.1, 0.09, 0.085]), egg([0.075, 0.905, -0.055], [0.1, 0.09, 0.085]))
/** The wide cloth of the thigh, that falls over the knee and sags inside. */
export const thigh = blend(0.04,
  seg([0.112, 0.885, -0.006], [0.272, 0.7, 0.03], 0.114, 0.108),
  seg([0.15, 0.74, -0.02], [0.2, 0.642, -0.005], 0.085, 0.064))
export const thighs = blend(0.028, pelvis, twin(thigh))
/** What comes out under it. */
export const shin = blend(0.03, seg([0.3, 0.64, 0.035], [0.325, 0.5, 0.01], 0.09, 0.084), egg([0.318, 0.615, 0.06], [0.07, 0.085, 0.078]))

/** The cloth bunched on the boot: a collar that leans out and comes to a point, `dip` lower, at the angle `turn`. */
export const collar = (o, radius, turn, dip) => (x, y, z) => {
  x -= o[0]; y -= o[1]; z -= o[2]
  const apart = Math.max(Math.abs(y) - 0.115, Math.abs(x) - 0.13)
  if (apart > 0.03) return apart
  const r = hypot(x, z) - radius
  if (r > 0.06) return r - 0.02
  const away = Math.abs(((Math.atan2(x, z) - turn + 9 * Math.PI) % (2 * Math.PI)) - Math.PI) / Math.PI
  const h = y + dip * ((1 - away) * Math.sqrt(1 - away) - 0.35)
  // Its section leans: narrow above, wide at the hem.
  const t = clamp((0.034 - h + (r + 0.012) * 0.35) / 0.062)
  return (hypot(r + 0.014 - 0.024 * t, h - 0.034 + 0.056 * t) - 0.015 - 0.004 * t) * 0.8
}

export function legs(statue, paint = trousers, turned) {
  const right = blend(0.012, blend(0.03, thighs, egg([-0.322, 0.735, 0.045], [0.066, 0.05, 0.065])), flip(-1, shin))
  const ear = within(place([0.362, 0.708, 0.035], [0.5, 0, 1], [-0.45, 1, 0]), egg([0, 0, 0], [0.042, 0.024, 0.06]))
  const left = blend(0.018, blend(0.045, thighs, shin), ear)
  const base = blend(0.006, (x, y, z) => (x < 0 ? right : left)(x, y, z),
    collar([-0.32, 0.52, 0.008], 0.09, 0.5, 0.05), collar([0.322, 0.515, 0.008], 0.09, 0.5, 0.075))
  const cloth = traced(base, LEGS, [
    // His right leg. The knee pushes the cloth: a corner outside, a lip across it.
    [[[181, 377], [190, 385], [203, 392], [214, 399], [225, 400]], 0.034, 0.013, { lean: 0.4, valley: 0.5, from: 0.05, crisp: 0.2 }],
    [[[186, 397], [199, 403], [209, 413], [214, 427]], 0.03, -0.01, { from: 0.35, crisp: 0.4 }],
    [[[288, 352], [272, 360], [250, 368], [236, 372]], 0.04, -0.012, { from: 0.1, crisp: 0.3 }],
    [[[283, 366], [262, 379], [243, 398], [232, 416]], 0.036, 0.01, { lean: -0.3, valley: 0.3 }],
    [[[178, 444], [193, 449], [208, 445], [226, 434]], 0.026, -0.009, { crisp: 0.35 }],
    // The side seam.
    [[[247, 346], [236, 366], [228, 386], [225, 410], [212, 430], [214, 446], [216, 461]], 0.012, -0.005, { from: 0, to: 0, crisp: 0.3 }],
    [[[279, 371], [265, 381], [254, 401], [249, 428]], 0.016, 0.005, { from: 0.15, to: 0, crisp: 0.4 }],
    // His left leg: long folds from the groin, an ear at the outer side of the knee.
    [[[297, 357], [314, 368], [338, 384], [366, 396]], 0.042, -0.015, { from: 0.08, crisp: 0.2 }],
    [[[298, 352], [322, 361], [348, 376]], 0.036, 0.009, { from: 0.1, lean: 0.3 }],
    [[[380, 414], [383, 402], [390, 393], [401, 387]], 0.036, 0.01, { lean: 0.2, valley: 0.5, crisp: 0.4 }],
    [[[354, 432], [364, 440], [377, 441]], 0.024, -0.01, { from: 0.05, crisp: 0.2 }],
    [[[372, 446], [388, 436], [398, 418]], 0.036, 0.009, { lean: 0.3 }],
    [[[305, 371], [326, 391], [341, 412], [354, 432]], 0.016, 0.005, { from: 0.15, to: 0, crisp: 0.4 }],
    // In the middle.
    [[[297, 318], [295, 340], [291, 363]], 0.012, -0.006, { from: 0, to: 0, crisp: 0.3 }],
    // Behind: under the seat and at the hollows of the knees.
    [[[230, 352], [252, 360], [284, 356]], 0.03, -0.012, {}, 180],
    [[[362, 352], [340, 360], [308, 356]], 0.03, -0.012, {}, 180],
    [[[182, 402], [205, 414], [236, 410]], 0.028, 0.014, { lean: 0.5, valley: 0.6 }, 180],
    [[[412, 398], [390, 416], [358, 414]], 0.028, 0.014, { lean: -0.5, valley: 0.6 }, 180],
    [[[238, 370], [222, 388], [204, 396]], 0.03, 0.01, {}, 180],
    [[[354, 366], [370, 384], [392, 392]], 0.03, 0.01, {}, 180],
    [[[296, 320], [296, 345], [296, 364]], 0.012, -0.007, { from: 0, to: 0 }, 180],
  ])
  model(statue, FINE, 'cloth', meet(0.006, cloth, under([0, 1.0, 0], [0, 1, 0])), uniform([-0.47, 0.42, -0.2], [0.47, 1.01, 0.21], 0.0072), paint)
  for (const side of [RIGHT, LEFT]) cuff(statue, side, turned)
}

/** The end of the trousers folded back, open in front, with sharp corners. */
export function cuff(statue, { side, cuff: o, ankle }, paint = (p) => mix(trousers(p), hex(0x8d6547), 0.3)) {
  const at = place([o[0] - side * 0.014, 0.443, o[2]], sub([o[0], 0.6, o[2] + 0.02], [ankle[0], ankle[1], ankle[2]]), [0, 0, 1])
  const gap = side < 0 ? -0.62 : 0.4
  const field = (x, y, h) => {
    const turn = Math.atan2(x * -1, y) - gap
    const away = Math.abs(Math.atan2(Math.sin(turn), Math.cos(turn))) * 0.095
    const t = clamp((0.05 - h) / 0.1)
    // Wider at its foot, and the corners stand off.
    const r = hypot(x, y) - (0.078 + 0.028 * t + 0.01 * t * smooth(0.06, 0, away))
    const open = 0.002 + 0.024 * t - away
    const body = Math.abs(r) - 0.0065
    return -melt(-body, -Math.max(Math.abs(h) - 0.052 - 0.006 * smooth(0.05, 0, away) * (h < 0 ? 1 : 0), open), 0.005) * 0.9
  }
  model(statue, FINE, 'cloth', field, uniform([-0.125, -0.125, -0.066], [0.125, 0.125, 0.06], 0.0052), paint, at)
}

// ---------------------------------------------------------------- belt and what hangs from it

export const hips = column((y) => 0.172 + 0.11 * smooth(1.03, 0.8, y), (y) => 0.122 + 0.03 * smooth(1.03, 0.8, y))
export const waist = column(() => 0.182, () => 0.135)

export function skirt(statue, paint = navy) {
  const lying = blend(0.03, (x, y, z) => thighs(x, y, z) - 0.014, hips)
  const drape = traced(lying, CHEST, [
    [[[277, 312], [262, 324], [246, 332]], 0.026, -0.009, { from: 0.1, crisp: 0.2 }],
    [[[312, 318], [326, 328], [346, 332]], 0.026, -0.009, { from: 0.1, crisp: 0.2 }],
  ])
  const flaps = [
    [[[284, 306], [256, 350], [222, 333], [230, 306]], 1, 0.013],
    [[[302, 306], [327, 352], [380, 331], [362, 306]], 1, 0.013],
    [[[300, 306], [268, 352], [214, 334], [232, 306]], -1, 0.013],
    [[[292, 306], [324, 353], [378, 334], [360, 306]], -1, 0.016],
  ]
  for (const [pixels, front, off] of flaps) {
    const shape = polygon(pixels.map((p) => metres(p)))
    const region = (x, y, z) => Math.max(shape(x, y), -z * front - 0.02)
    const thick = (x, y, z) => drape(x, y, z) - 0.024 * smooth(0.97, 0.85, y)
    const xs = pixels.map((p) => metres(p)[0])
    model(statue, FINE, 'cloth', sheet(thick, region, off, 0.02, 0.013),
      [[Math.min(...xs) - 0.02, 0.006, Math.max(...xs) + 0.02], [0.82, 0.006, 1.01], front > 0 ? [-0.04, 0.006, 0.23] : [-0.24, 0.006, 0.04]], paint)
  }
}

export function belt(statue, { sash = (p) => mix(navy(p), C.navyDark, 0.5), strap = paints.leather, cases = paints.tan } = {}) {
  // A sash of cloth shows above the leather.
  const band = (low, high) => (_, y) => Math.abs(y - (low + high) / 2) - (high - low) / 2
  const whole = (step) => uniform([-0.225, 0.95, -0.18], [0.225, 1.1, 0.18], step)
  model(statue, FINE, 'cloth', sheet(waist, band(1.05, 1.092), 0.008), whole(0.0068), sash)
  model(statue, FINE * 0.8, 'leather', sheet(waist, band(0.985, 1.066), 0.016), whole(0.0065), strap)

  // At his sides two cases, with a thick frame on the inner side and below, and a flat pocket in it.
  for (const [start, end] of [[-33, -100], [43, 100]]) {
    const way = Math.sign(end)
    const long = ((Math.abs(end) - Math.abs(start)) * Math.PI * 0.165) / 180
    const plate = (x, y, z) => {
      // Along the belt from the inner side, and up from the lower one.
      const along = (Math.atan2(x / 0.182, z / 0.135) * way - (Math.abs(start) * Math.PI) / 180) * 0.165
      const up = y - 0.968
      const frame = Math.max(-along, along - long, -up, up - 0.108)
      if (frame > 0.05) return frame
      const pocket = Math.max(0.03 - along, 0.026 - up)
      const high = 0.0285 - 0.005 * smooth(0.002, -0.004, pocket) - 0.006 * smooth(0.005, 0, Math.abs(pocket + 0.001))
      return -melt(high - waist(x, y, z), -frame, 0.011)
    }
    const [a, b] = start < 0 ? [-0.222, -0.06] : [0.09, 0.222]
    model(statue, FINE * 0.8, 'leather', plate, uniform([a, 0.955, -0.05], [b, 1.09, 0.17], 0.005), cases)
  }
  buckle(statue, place([0.002, 1.017, 0.164], [0.02, -0.03, 1], [-0.09, 1, 0]))
}

export function buckle(statue, at) {
  const frame = carve(0.002, box([0, 0, 0], [0.063, 0.057, 0.011], 0.006), box([0, 0, 0], [0.04, 0.035, 0.05], 0.005))
  const field = blend(0.003, frame, seg([-0.056, -0.002, 0.007], [-0.022, -0.002, 0.007], 0.0065, 0.005))
  model(statue, FINE * 0.5, 'metal', field,uniform([-0.07, -0.064, -0.017], [0.07, 0.064, 0.02], 0.0038), paints.brass, at)
  // The leather swells inside it.
  model(statue, FINE * 0.8, 'leather', box([0.004, 0, -0.004], [0.037, 0.031, 0.01], 0.008), uniform([-0.04, -0.038, -0.018], [0.048, 0.038, 0.012], 0.0052), paints.leather, at)
}

/** The large bag on his right hip, leaning outwards, with a thick flap over its top. */
export function pouch(statue) {
  const at = place([-0.262, 0.998, 0.078], [-0.3, 0.04, 1], [0.62, 1, 0])
  const [wide, tall, deep] = [0.048, 0.094, 0.036]
  const bag = box([0, 0, 0], [wide, tall, deep], 0.022)
  model(statue, FINE * 0.8, 'leather', bag, uniform([-0.058, -0.104, -0.046], [0.058, 0.104, 0.046], 0.0066), paints.leather, at)
  // The flap goes over the top: on the front only its thick rim shows, an arch around the bag.
  const rim = (x, y, z) => {
    const arch = hypot(x - 0.006, Math.max(y - 0.024, 0)) - 0.034
    return Math.max(z > 0 ? -arch * 0.9 : -0.02, 0.012 + 0.25 * x - y)
  }
  // Two layers of leather, seen from the side.
  const layers = (x, y, z) => bag(x, y, z) + 0.004 * smooth(0.005, 0, Math.abs(z - 0.006)) + 0.004 * smooth(0.005, 0, Math.abs(z + 0.014))
  model(statue, FINE * 0.8, 'leather', sheet(layers, rim, 0.012, 0.02, 0.009), uniform([-0.07, -0.012, -0.058], [0.07, 0.116, 0.058], 0.0055), paints.tan, at)
}

// ---------------------------------------------------------------- boots

export function boot(statue, { side, cuff: top, ankle }, paint = boots) {
  const foot = place([ankle[0], 0, ankle[2]], [side * 0.5, 0, 1])
  const upper = blend(0.024,
    egg([0, 0.105, -0.028], [0.053, 0.075, 0.06]),
    seg([0, 0.145, -0.002], [0, 0.092, 0.13], 0.056, 0.052),
    // The toes: flat faces, that meet in soft edges.
    meet(0.012, box([0, 0.075, 0.175], [0.066, 0.055, 0.08], 0.024),
      under([0, 0.112, 0.188], [0, 0.93, 0.36]), under([0, 0.08, 0.238], [0, 0.35, 0.94]),
      under([0.052, 0.085, 0.215], [0.75, 0.35, 0.5]), under([-0.052, 0.085, 0.215], [-0.75, 0.35, 0.5])))
  const shaft = blend(0.03,
    seg(add(top, [0, 0.05, 0]), mix(top, ankle, 0.38), 0.069, 0.055),
    seg(mix(top, ankle, 0.38), mix(top, ankle, 0.6), 0.055, 0.061),
    seg(mix(top, ankle, 0.6), add(ankle, [0, 0.02, 0]), 0.058, 0.05))
  const whole = blend(0.03, shaft, within(foot, upper))
  // The leather sinks around the ankle in thick turns, each leaning on the one below.
  const at = (y) => mix(top, ankle, (top[1] - y) / (top[1] - ankle[1]))
  const leather = blend(0.014, whole,
    collar(at(0.292), 0.046, side * 0.5, 0.04), collar(at(0.24), 0.045, side * -0.7, 0.03))
  // A cap on the toes with a double hem, and a counter at the heel, stand on the leather.
  const pieces = within(foot, (x, y, z) => {
    const cap = 0.128 - 9 * x * x - z
    const counter = z + 0.004 + 0.3 * (y - 0.05)
    const hem = smooth(0.0095, 0, Math.abs(cap - 0.01))
    return 0.005 * smooth(0.006, -0.006, cap) + 0.004 * hem + 0.007 * smooth(0.005, -0.005, counter)
  })
  const cut = meet(0.004, (x, y, z) => leather(x, y, z) - (y < 0.17 ? pieces(x, y, z) : 0), under([0, 0.035, 0], [0, -1, 0]))
  model(statue, FINE * 0.8, 'leather', cut, around([add(top, [0, 0.02, 0]), outside(foot, [0, 0.12, -0.05]), outside(foot, [0, 0.1, 0.185])], 0.095, 0.0062), paint)

  const plan = (x, z, wide, long, round) => {
    const [a, b] = [Math.abs(x) - wide + round, Math.abs(z) - long + round]
    return hypot(Math.max(a, 0), Math.max(b, 0)) + Math.min(Math.max(a, b), 0) - round
  }
  const sole = blend(0.004,
    meet(0.008, (x, y, z) => plan(x, z - 0.156, 0.078 - 0.12 * Math.max(0, 0.11 - z), 0.106, 0.05), (x, y) => Math.abs(y - 0.026) - 0.026),
    meet(0.008, (x, y, z) => plan(x, z + 0.036, 0.062, 0.054, 0.03), (x, y) => Math.abs(y - 0.031) - 0.031),
    box([0, 0.046, 0.03], [0.046, 0.013, 0.06], 0.006))
  model(statue, FINE * 0.8, 'leather', sole, uniform([-0.086, -0.006, -0.098], [0.086, 0.07, 0.27], 0.0062), (p) => mix(C.sole, C.leatherDark, smooth(0.01, 0.045, p[1])), foot)
}

export function body(statue) {
  trunk(statue)
  legs(statue)
  skirt(statue)
  belt(statue)
  pouch(statue)
  for (const side of [RIGHT, LEFT]) {
    sleeve(statue, side)
    forearm(statue, side)
    boot(statue, side)
  }
}
