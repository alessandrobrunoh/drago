/**
 * The adventurer of `docs/designs/reference.png`: red scarf, steel and leather, a blue
 * orb on the right shoulder and a burning sword.
 *
 * The body, the clothes and the armour are sculpted as distance fields and turned into
 * meshes here; hair, blade, eyes and scarf tails are lofted. The light of the painting
 * (cavities, worn edges, warm and cold sides, glow of the sword) is in the vertex colours.
 *
 * +Z is forward, +Y up, the right hand is at -X. Feet at 0, 1.9 tall.
 */
import * as THREE from 'three'

const HEIGHT = 1.9
/** How much coarser than written the big pieces are: more is lighter. */
const COARSE = 1.32

// ---------------------------------------------------------------- numbers and vectors

const clamp = (v, a = 0, b = 1) => (v < a ? a : v > b ? b : v)
const smooth = (a, b, v) => {
  const t = clamp((v - a) / (b - a))
  return t * t * (3 - 2 * t)
}
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
const mul = (a, k) => [a[0] * k, a[1] * k, a[2] * k]
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const size = (a) => Math.sqrt(dot(a, a))
const unit = (a) => mul(a, 1 / (size(a) || 1))
const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
/** What is left of `a` once its part along the unit vector `n` is gone. */
const across = (a, n) => unit(add(a, n, -dot(a, n)))

const hash = (x, y, z) => {
  const s = Math.sin(x * 127.1 + y * 311.7 + z * 74.7) * 43758.5453
  return s - Math.floor(s)
}
const noise = (x, y, z) => {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  const [u, v, w] = [smooth(0, 1, x - i), smooth(0, 1, y - j), smooth(0, 1, z - k)]
  const row = (b, c) => hash(i, j + b, k + c) * (1 - u) + hash(i + 1, j + b, k + c) * u
  return (row(0, 0) * (1 - v) + row(1, 0) * v) * (1 - w) + (row(0, 1) * (1 - v) + row(1, 1) * v) * w
}

function dice(seed) {
  let s = seed
  return (a = 0, b = 1) => {
    s = (s * 1664525 + 1013904223) % 4294967296
    return a + (b - a) * (s / 4294967296)
  }
}

// ---------------------------------------------------------------- colours, linear

const hex = (value) => new THREE.Color(value).toArray()
const C = {
  navy: hex(0x30354c), navyDark: hex(0x1d2032), navyLight: hex(0x4b5474),
  leather: hex(0x74452b), leatherDark: hex(0x3f261e), tan: hex(0x9a643a),
  brass: hex(0xb67a36), brassDark: hex(0x6e4020), brassLight: hex(0xf2c078),
  steel: hex(0x8b92a5), steelDark: hex(0x474c60), silver: hex(0xc8ccd8),
  red: hex(0xb02425), redDark: hex(0x5a1019), redLight: hex(0xe0492f),
  skin: hex(0xdf9a72), skinDark: hex(0x9a4e3c), skinRed: hex(0xcc6a50), skinLight: hex(0xf4bd94),
  lip: hex(0xb4604f), hairDark: hex(0x3a1a11), hair: hex(0x86401d), hairLight: hex(0xd07a38),
  sole: hex(0x241a1b), black: hex(0x120c10), white: hex(0xe9e2d8),
  ember: hex(0xe2480d), fire: hex(0xff8317), flame: hex(0xffc34a), hot: hex(0xfff0b8),
  blueDark: hex(0x0f3f9c), blue: hex(0x2f9dff), blueHot: hex(0xc9f4ff),
}

// ---------------------------------------------------------------- distance fields

const seg = (a, b, ra, rb = ra) => {
  const [ax, ay, az] = a
  const [ux, uy, uz] = sub(b, a)
  const long = ux * ux + uy * uy + uz * uz || 1
  return (x, y, z) => {
    x -= ax; y -= ay; z -= az
    const t = clamp((x * ux + y * uy + z * uz) / long)
    x -= ux * t; y -= uy * t; z -= uz * t
    return Math.sqrt(x * x + y * y + z * z) - ra - (rb - ra) * t
  }
}

const egg = ([cx, cy, cz], [rx, ry, rz]) => {
  const least = Math.min(rx, ry, rz)
  return (x, y, z) => {
    x = (x - cx) / rx; y = (y - cy) / ry; z = (z - cz) / rz
    const k = Math.sqrt(x * x + y * y + z * z)
    if (k < 0.05) return -least
    const g = Math.sqrt((x * x) / (rx * rx) + (y * y) / (ry * ry) + (z * z) / (rz * rz))
    return (k * (k - 1)) / g
  }
}

const box = ([cx, cy, cz], [hx, hy, hz], round) => (x, y, z) => {
  x = Math.abs(x - cx) - hx + round; y = Math.abs(y - cy) - hy + round; z = Math.abs(z - cz) - hz + round
  const [a, b, c] = [Math.max(x, 0), Math.max(y, 0), Math.max(z, 0)]
  return Math.sqrt(a * a + b * b + c * c) + Math.min(Math.max(x, y, z), 0) - round
}

/** A ring around the axis z. */
const ring = (radius, thick) => (x, y, z) => {
  const r = Math.sqrt(x * x + y * y) - radius
  return Math.sqrt(r * r + z * z) - thick
}

const melt = (a, b, k) => {
  const h = Math.max(k - Math.abs(a - b), 0) / k
  return Math.min(a, b) - h * h * k * 0.25
}
const blend = (k, ...fields) => (x, y, z) => {
  let d = fields[0](x, y, z)
  for (let i = 1; i < fields.length; i++) d = melt(d, fields[i](x, y, z), k)
  return d
}
const carve = (k, from, ...holes) => (x, y, z) => {
  let d = from(x, y, z)
  for (const hole of holes) d = -melt(-d, hole(x, y, z), k)
  return d
}

const WORLD = { o: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }
/** A place that looks along `z`, with `up` as near as it can be to its y. */
function place(o, z, up = [0, 1, 0]) {
  z = unit(z)
  const y = across(up, z)
  return { o, x: cross(y, z), y, z }
}
const inside = (at, p) => {
  const d = sub(p, at.o)
  return [dot(d, at.x), dot(d, at.y), dot(d, at.z)]
}
const outside = (at, [x, y, z]) => add(add(add(at.o, at.x, x), at.y, y), at.z, z)
const turned = (at, [x, y, z]) => add(add(mul(at.x, x), at.y, y), at.z, z)
const within = ({ o, x: a, y: b, z: c }, field) => (x, y, z) => {
  x -= o[0]; y -= o[1]; z -= o[2]
  return field(x * a[0] + y * a[1] + z * a[2], x * b[0] + y * b[1] + z * b[2], x * c[0] + y * c[1] + z * c[2])
}

/** Something worn on `body`: where `region` is negative, `off` thick, with a raised hem. */
const worn = (body, region, off, hem = 0, high = 0.0035) => (x, y, z) => {
  const r = region(x, y, z)
  if (r > 0.06) return r
  const b = body(x, y, z)
  const rise = hem ? smooth(-hem - 0.004, -hem + 0.003, r) * high : 0
  return Math.max(-melt(rise + off - b, -r, 0.011), -b - 0.012)
}
const belt = (o, axis, half) => {
  const n = unit(axis)
  return (x, y, z) => Math.abs((x - o[0]) * n[0] + (y - o[1]) * n[1] + (z - o[2]) * n[2]) - half
}

const slope = (field, [x, y, z], e = 0.002) => unit([
  field(x + e, y, z) - field(x - e, y, z),
  field(x, y + e, z) - field(x, y - e, z),
  field(x, y, z + e) - field(x, y, z - e),
])
/** The place on a surface nearest to `p`, that looks away from it. */
function onto(field, p, up, off = 0) {
  for (let i = 0; i < 8; i++) p = add(p, slope(field, p), (off - field(...p)) * 0.85)
  return place(p, slope(field, p), up)
}

// ---------------------------------------------------------------- meshes

class Statue {
  bags = {}
  solids = []

  bag(name) {
    return (this.bags[name] ??= { p: [], n: [], c: [], i: [] })
  }

  /** Adds triangles, all turned to the side of their normals. */
  put(name, points, normals, colors, faces) {
    const bag = this.bag(name)
    const base = bag.p.length / 3
    for (let i = 0; i < points.length; i++) {
      bag.p.push(...points[i])
      bag.n.push(...normals[i])
      bag.c.push(...colors[i])
    }
    for (const [a, b, c] of faces) {
      const way = cross(sub(points[b], points[a]), sub(points[c], points[a]))
      const right = dot(way, add(add(normals[a], normals[b]), normals[c])) >= 0
      bag.i.push(base + a, base + (right ? b : c), base + (right ? c : b))
    }
  }

  /**
   * Turns a field into a mesh (surface nets). `grid` has for each axis its start, then
   * pairs of step and end, so that a face can be finer than a nape.
   */
  sculpt(name, field, grid, paint, at = WORLD) {
    const [X, Y, Z] = grid.map((list) => {
      const out = [list[0]]
      for (let i = 1; i < list.length; i += 2) {
        const from = out.at(-1)
        const step = name !== 'skin' && list[i] > 0.0055 ? list[i] * COARSE : list[i]
        const n = Math.max(1, Math.ceil((list[i + 1] - from) / step - 1e-6))
        for (let j = 1; j <= n; j++) out.push(from + ((list[i + 1] - from) * j) / n)
      }
      return out
    })
    const [nx, ny, nz] = [X.length, Y.length, Z.length]
    const at3 = (i, j, k) => i + nx * (j + ny * k)
    const value = new Float32Array(nx * ny * nz)
    const B = 6
    // Blocks far from the surface only need a sign.
    for (let k = 0; k < nz; k += B) for (let j = 0; j < ny; j += B) for (let i = 0; i < nx; i += B) {
      const [I, J, K] = [Math.min(i + B, nx) - 1, Math.min(j + B, ny) - 1, Math.min(k + B, nz) - 1]
      const reach = Math.hypot(X[I] - X[i], Y[J] - Y[j], Z[K] - Z[k]) / 2
      const middle = field((X[i] + X[I]) / 2, (Y[j] + Y[J]) / 2, (Z[k] + Z[K]) / 2)
      const far = Math.abs(middle) > reach * 1.5 + 0.012
      for (let c = k; c <= K; c++) for (let b = j; b <= J; b++) for (let a = i; a <= I; a++) {
        value[at3(a, b, c)] = far ? middle : field(X[a], Y[b], Z[c])
      }
    }
    const index = new Int32Array(nx * ny * nz).fill(-1)
    const [points, cells, faces] = [[], [], []]
    for (let k = 0; k < nz - 1; k++) for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
      let mask = 0
      for (let c = 0; c < 8; c++) if (value[at3(i + (c & 1), j + ((c >> 1) & 1), k + (c >> 2))] < 0) mask |= 1 << c
      if (mask === 0 || mask === 255) continue
      let [sx, sy, sz, n] = [0, 0, 0, 0]
      for (let c = 0; c < 8; c++) for (let axis = 1; axis < 8; axis <<= 1) {
        if (c & axis) continue
        const d = c | axis
        if (((mask >> c) & 1) === ((mask >> d) & 1)) continue
        const va = value[at3(i + (c & 1), j + ((c >> 1) & 1), k + (c >> 2))]
        const vb = value[at3(i + (d & 1), j + ((d >> 1) & 1), k + (d >> 2))]
        const t = va / (va - vb)
        sx += (c & 1) + (axis === 1 ? t : 0)
        sy += ((c >> 1) & 1) + (axis === 2 ? t : 0)
        sz += (c >> 2) + (axis === 4 ? t : 0)
        n++
      }
      const cell = Math.min(X[i + 1] - X[i], Y[j + 1] - Y[j], Z[k + 1] - Z[k])
      const p = [X[i] + (X[i + 1] - X[i]) * (sx / n), Y[j] + (Y[j + 1] - Y[j]) * (sy / n), Z[k] + (Z[k + 1] - Z[k]) * (sz / n)]
      index[at3(i, j, k)] = points.length
      cells.push(cell)
      points.push(p)
    }
    const quad = (a, b, c, d) => {
      if (a < 0 || b < 0 || c < 0 || d < 0) return
      faces.push([a, b, c], [a, c, d])
    }
    for (let k = 1; k < nz - 1; k++) for (let j = 1; j < ny - 1; j++) for (let i = 1; i < nx - 1; i++) {
      const here = value[at3(i, j, k)] < 0
      const v = (a, b, c) => index[at3(i - a, j - b, k - c)]
      if (here !== value[at3(i + 1, j, k)] < 0) quad(v(0, 0, 0), v(0, 1, 0), v(0, 1, 1), v(0, 0, 1))
      if (here !== value[at3(i, j + 1, k)] < 0) quad(v(0, 0, 0), v(1, 0, 0), v(1, 0, 1), v(0, 0, 1))
      if (here !== value[at3(i, j, k + 1)] < 0) quad(v(0, 0, 0), v(1, 0, 0), v(1, 1, 0), v(0, 1, 0))
    }

    // The points spread evenly and go back on the surface, or the hems would have teeth.
    const settle = () => points.forEach((p, i) => {
      const cell = cells[i]
      points[i] = add(p, slope(field, p, cell * 0.4), clamp(-field(...p), -cell * 0.5, cell * 0.5))
    })
    settle()
    for (let round = 0; round < 3; round++) {
      const [sums, links] = [points.map(() => [0, 0, 0]), new Uint16Array(points.length)]
      for (const [a, b, c] of faces) for (const [i, j] of [[a, b], [b, c], [c, a]]) {
        for (const [to, from] of [[i, j], [j, i]]) {
          for (let e = 0; e < 3; e++) sums[to][e] += points[from][e]
          links[to]++
        }
      }
      points.forEach((p, i) => {
        if (links[i]) points[i] = mix(p, mul(sums[i], 1 / links[i]), 0.5)
      })
      settle()
    }
    const normals = points.map((p, i) => slope(field, p, cells[i] * 0.5))
    const colors = points.map((p, i) => paint(p, normals[i]))
    this.put(name, points.map((p) => outside(at, p)), normals.map((n) => turned(at, n)), colors, faces)
    this.solids.push({ at, field, low: [X[0], Y[0], Z[0]], high: [X.at(-1), Y.at(-1), Z.at(-1)] })
  }

  /** How far a point is from everything sculpted, not beyond `reach`. */
  near(p, reach) {
    let d = reach
    for (const { at, field, low, high } of this.solids) {
      const [x, y, z] = at === WORLD ? p : inside(at, p)
      if (x < low[0] - d || y < low[1] - d || z < low[2] - d || x > high[0] + d || y > high[1] + d || z > high[2] + d) continue
      d = Math.min(d, field(x, y, z))
    }
    return d
  }

  /** Joins closed rings of points; `color(u, v, p)` goes along and around. */
  loft(name, rings, color) {
    const m = rings[0].length
    const points = rings.flat()
    const colors = rings.flatMap((r, i) => r.map((p, j) => color(i / (rings.length - 1), j / m, p)))
    const faces = []
    for (let i = 0; i + 1 < rings.length; i++) for (let j = 0; j < m; j++) {
      const [a, b] = [i * m + j, i * m + ((j + 1) % m)]
      faces.push([a, b, b + m], [a, b + m, a + m])
    }
    for (const [i, turn] of [[0, true], [rings.length - 1, false]]) {
      const middle = points.length
      points.push(mul(rings[i].reduce((a, b) => add(a, b)), 1 / m))
      colors.push(colors[i * m])
      for (let j = 0; j < m; j++) {
        const [a, b] = [i * m + j, i * m + ((j + 1) % m)]
        faces.push(turn ? [middle, b, a] : [middle, a, b])
      }
    }
    const normals = points.map(() => [0, 0, 0])
    let volume = 0
    for (const face of faces) {
      const [a, b, c] = face.map((i) => points[i])
      const n = cross(sub(b, a), sub(c, a))
      volume += dot(sub(a, points[0]), n)
      for (const i of face) normals[i] = add(normals[i], n)
    }
    this.put(name, points, normals.map((n) => mul(unit(n), volume < 0 ? -1 : 1)), colors, faces)
  }

  /** A dome on a surface: rivets, gems, orbs, eyes. `color(r, angle)`, r from 0 to 1. */
  dome(name, at, wide, high, color, { sides = 12, rows = 4, tall = 1, bend = Math.PI / 2 } = {}) {
    const [points, normals, colors, faces] = [[], [], [], []]
    for (let i = 0; i <= rows; i++) for (let j = 0; j < sides; j++) {
      const [r, turn] = [(i / rows) * bend, (j / sides) * Math.PI * 2]
      const [x, y, z] = [Math.sin(r) * Math.cos(turn), Math.sin(r) * Math.sin(turn), Math.cos(r)]
      points.push(outside(at, [x * wide, y * wide * tall, z * high]))
      normals.push(unit(turned(at, [x / wide, y / wide / tall, z / high])))
      colors.push(color(i / rows, turn))
      if (i === rows) continue
      const [a, b] = [i * sides + j, i * sides + ((j + 1) % sides)]
      faces.push([a, b, b + sides], [a, b + sides, a + sides])
    }
    this.put(name, points, normals, colors, faces)
  }
}

/** A smooth way through some points, with its direction. */
function way(points, n) {
  const curve = new THREE.CatmullRomCurve3(points.map((p) => new THREE.Vector3(...p)), false, 'centripetal')
  return Array.from({ length: n + 1 }, (_, i) => ({
    u: i / n, p: curve.getPoint(i / n).toArray(), t: curve.getTangent(i / n).toArray(),
  }))
}

/** A lock of hair or of fire: wide in the middle, with a ridge, sharp at its end. */
function lock(statue, name, points, out, wide, color, { rows = 7, flat = 0.42, root = 0.55 } = {}) {
  const rings = way(points, rows).map(({ u, p, t }) => {
    const side = unit(cross(out, t))
    const up = cross(t, side)
    const w = wide * Math.max((root + (1 - root) * smooth(0, 0.35, u)) * Math.pow(1 - u, 0.72), 0.012)
    return [[1, 0], [0.45, 0.75], [0, 1], [-0.45, 0.62], [-1, 0], [0, -0.6]].map(([a, b]) =>
      add(add(p, side, a * w), up, b * w * flat))
  })
  statue.loft(name, rings, color)
}

// ---------------------------------------------------------------- paint

const worked = (base, dark, light, scale = 26) => ([x, y, z]) => {
  const v = noise(x * scale, y * scale * 0.55, z * scale) * 0.65 + noise(x * scale * 3, y * scale * 2, z * scale * 3) * 0.35
  return v < 0.5 ? mix(dark, base, smooth(0.12, 0.5, v)) : mix(base, light, smooth(0.5, 0.95, v) * 0.6)
}
const paints = {
  cloth: worked(C.navy, C.navyDark, C.navyLight),
  leather: worked(C.leather, C.leatherDark, C.tan),
  boot: worked(mix(C.leather, C.leatherDark, 0.55), C.leatherDark, C.leather),
  tan: worked(C.tan, C.leather, C.brass),
  steel: worked(C.steel, C.steelDark, C.silver, 18),
  dark: worked(mix(C.steelDark, C.navy, 0.45), C.navyDark, C.steel, 18),
  silver: worked(C.silver, C.steel, C.white, 18),
  brass: worked(C.brass, C.brassDark, C.brassLight, 34),
  red: worked(C.red, C.redDark, C.redLight, 20),
}
/** One paint inside, another along the hem, a dark line between them. */
const hemmed = (body, hem, region, wide) => (p, n) => {
  const r = region(...p)
  const plain = mix(body(p, n), C.black, 0.6 * smooth(-wide - 0.008, -wide - 0.002, r))
  return mix(plain, hem(p, n), smooth(-wide - 0.002, -wide + 0.002, r))
}

const uniform = (low, high, step) => low.map((v, i) => [v, step, high[i]])
const around = (points, by, step) => uniform(
  [0, 1, 2].map((i) => Math.min(...points.map((p) => p[i])) - by),
  [0, 1, 2].map((i) => Math.max(...points.map((p) => p[i])) + by), step)

/** Creases of cloth along `t`: slanted, deep here and gone there. */
const crease = (x, y, z, t) => {
  const deep = smooth(0.25, 0.72, noise(x * 11 + 3, y * 8, z * 11))
  const wave = Math.sin(t * 74 + 3.4 * Math.sin(x * 17 + z * 13) + 2.6 * Math.sin(y * 21 - x * 9))
  return deep * (1 - 2 * Math.abs(wave) ** 1.5) * 0.9
}

// ---------------------------------------------------------------- the pose

const RIGHT = {
  side: -1, hip: [-0.1, 0.9, 0], knee: [-0.235, 0.515, 0.19], ankle: [-0.285, 0.105, 0.09], toe: [-0.42, 0, 0.9],
  shoulder: [-0.232, 1.4, -0.012], elbow: [-0.415, 1.17, -0.1], wrist: [-0.485, 0.925, -0.035],
}
const LEFT = {
  side: 1, hip: [0.1, 0.9, 0], knee: [0.25, 0.515, 0.07], ankle: [0.335, 0.105, -0.12], toe: [0.72, 0, 0.7],
  shoulder: [0.232, 1.4, -0.012], elbow: [0.42, 1.185, -0.085], wrist: [0.43, 1.02, 0.125],
}
const BLADE = unit([-0.36, -0.47, 0.8])
const HEAD = (() => {
  const z = unit([0.24, -0.05, 0.97])
  return place([0.004, 1.69, 0.022], z, [0.03, 1, 0])
})()

// ---------------------------------------------------------------- head

function head(statue) {
  const both = (make) => [make(-1), make(1)]
  const skull = egg([0, 0.035, -0.02], [0.081, 0.092, 0.1])
  const mass = blend(0.035, skull,
    egg([0, -0.026, 0.026], [0.064, 0.084, 0.066]),
    ...both((s) => seg([s * 0.056, -0.058, -0.004], [s * 0.016, -0.108, 0.057], 0.0195, 0.0155)),
    egg([0, -0.109, 0.067], [0.021, 0.017, 0.02]))
  const boned = blend(0.018, mass,
    ...both((s) => egg([s * 0.047, -0.031, 0.05], [0.023, 0.014, 0.024])),
    ...both((s) => seg([s * 0.011, 0.014, 0.087], [s * 0.05, 0.023, 0.066], 0.0105, 0.009)),
    egg([0, -0.07, 0.07], [0.03, 0.025, 0.023]))
  const hollow = carve(0.014, boned,
    ...both((s) => egg([s * 0.031, -0.003, 0.092], [0.022, 0.0128, 0.018])),
    ...both((s) => egg([s * 0.07, -0.07, 0.066], [0.013, 0.024, 0.02])))
  const nosed = blend(0.011, hollow,
    seg([0, 0.014, 0.087], [0, -0.032, 0.108], 0.0065, 0.0085),
    egg([0, -0.0365, 0.109], [0.0105, 0.0088, 0.0105]),
    ...both((s) => egg([s * 0.0112, -0.0405, 0.0975], [0.0068, 0.0064, 0.0088])))
  const lips = blend(0.005, nosed,
    ...both((s) => seg([s * 0.021, -0.0735, 0.0845], [s * 0.004, -0.069, 0.0945], 0.0025, 0.0044)),
    ...both((s) => seg([s * 0.017, -0.0785, 0.0855], [0, -0.081, 0.0925], 0.003, 0.0054)),
    // The lids hold the eyes.
    ...both((s) => seg([s * 0.0155, -0.0055, 0.0805], [s * 0.029, 0.0082, 0.0838], 0.0028, 0.0036)),
    ...both((s) => seg([s * 0.029, 0.0082, 0.0838], [s * 0.0475, 0.0005, 0.0705], 0.0036, 0.003)),
    ...both((s) => seg([s * 0.018, -0.0095, 0.08], [s * 0.044, -0.0085, 0.0728], 0.0022, 0.0022)))
  const cut = carve(0.004, lips,
    ...both((s) => seg([s * 0.0225, -0.0762, 0.0885], [0, -0.0742, 0.1005], 0.0012, 0.002)),
    ...both((s) => egg([s * 0.0062, -0.0462, 0.104], [0.0036, 0.0036, 0.0055])),
    egg([0, -0.0585, 0.0995], [0.003, 0.007, 0.004]))
  const ears = both((s) => carve(0.006,
    blend(0.008, egg([s * 0.081, -0.006, -0.014], [0.012, 0.03, 0.019]), egg([s * 0.077, -0.034, -0.005], [0.008, 0.011, 0.009])),
    egg([s * 0.0945, -0.004, -0.011], [0.0085, 0.02, 0.0105])))
  const neck = blend(0.02, seg([0, -0.08, -0.03], [0, -0.27, -0.045], 0.051, 0.056),
    ...both((s) => seg([s * 0.055, -0.06, -0.03], [s * 0.014, -0.235, 0.012], 0.014, 0.012)),
    egg([0, -0.165, 0.016], [0.011, 0.016, 0.012]))
  const field = blend(0.012, cut, ...ears, neck)

  const skin = ([x, y, z], n) => {
    const side = Math.abs(x)
    const spot = (cx, cy, cz, r) => 1 - smooth(r * 0.25, r, Math.hypot(side - cx, y - cy, z - cz))
    let c = mix(C.skin, C.skinLight, 0.55 * smooth(0.1, 0.9, n[1] * 0.5 + n[2] * 0.55))
    c = mix(c, C.skinRed, 0.55 * spot(0.045, -0.035, 0.06, 0.034) + 0.5 * spot(0, -0.038, 0.115, 0.02))
    c = mix(c, C.skinRed, 0.65 * spot(0.086, -0.006, -0.014, 0.034))
    c = mix(c, C.skinDark, 0.62 * spot(0.03, 0.0015, 0.082, 0.026))
    c = mix(c, C.skinLight, 0.6 * smooth(0.0065, 0.002, side) * smooth(-0.045, -0.03, y) * smooth(0.02, 0, y) * smooth(0.09, 0.1, z))
    // The shadow of a beard, and that of the jaw on the neck.
    c = mix(c, mix(C.skinDark, C.steelDark, 0.4), 0.26 * smooth(-0.05, -0.085, y) * smooth(-0.02, 0.03, z))
    c = mix(c, C.skinDark, 0.75 * smooth(-0.115, -0.15, y))
    const mouth = Math.hypot(side / 0.0235, (y + 0.075) / (0.0108 - side * 0.2))
    if (z > 0.07) {
      c = mix(c, C.lip, 0.8 * smooth(1.05, 0.75, mouth))
      c = mix(c, C.black, 0.72 * smooth(0.0028, 0.0008, Math.abs(y + 0.0743 + side * 0.09)) * smooth(0.025, 0.02, side))
      const lash = Math.hypot((side - 0.031) / 0.0195, (y + 0.001) / 0.0105)
      if (y > -0.003) c = mix(c, C.black, 0.82 * smooth(0.25, 0.1, Math.abs(lash - 0.85)))
    }
    return c
  }
  statue.sculpt('skin', field, [
    [-0.102, 0.0028, 0.102],
    [-0.27, 0.009, -0.135, 0.0026, 0.036, 0.007, 0.135],
    [-0.128, 0.008, -0.03, 0.0045, 0.03, 0.0026, 0.126],
  ], skin, HEAD)

  for (const s of [-1, 1]) {
    const eye = place(outside(HEAD, [s * 0.031, -0.002, 0.0665]), HEAD.z, HEAD.y)
    statue.dome('eye', eye, 0.0168, 0.0168, (r, turn) => {
      if (r < 0.15) return C.black
      if (Math.hypot(r * Math.cos(turn) + 0.13, r * Math.sin(turn) - 0.17) < 0.075) return C.white
      if (r < 0.38) return mix(hex(0x4b230f), hex(0xb8732c), smooth(0.4, -0.7, Math.sin(turn)) * 0.8)
      if (r < 0.44) return hex(0x20100d)
      return mix(C.white, C.skinDark, 0.25 + 0.5 * smooth(0.1, 0.7, r * Math.sin(turn)))
    }, { sides: 28, rows: 15, bend: 1.35 })

    // The brows go down towards the nose: he is not in the mood.
    for (let i = 0; i < 11; i++) {
      const t = i / 10
      const root = [s * (0.0105 + 0.042 * t), 0.0165 + 0.0125 * Math.sin(t * 2.2), 0.1 - 0.03 * t * t]
      const from = onto(field, root, [0, 1, 0], 0.001)
      const to = onto(field, add(root, [s * 0.015, 0.0045 - 0.007 * t, -0.006 - 0.006 * t]), [0, 1, 0], 0.0015)
      const middle = add(mix(from.o, to.o, 0.5), from.z, 0.0015)
      lock(statue, 'hair', [from.o, middle, to.o].map((p) => outside(HEAD, p)), turned(HEAD, from.z), 0.0066 - 0.0024 * t,
        (u) => mix(C.hairDark, C.hair, u * 0.35), { rows: 4, flat: 0.5, root: 0.75 })
    }
  }
  hair(statue, skull)
}

function hair(statue, skull) {
  // Where the forehead, the temples and the nape begin.
  const line = (y) => (y > 0.062 ? 0.072 + (y - 0.062) * 0.5 : y > -0.01 ? 0.026 + (y + 0.01) * 0.64 : -0.05 + (y + 0.08) * 1.08)
  const region = (x, y, z) => Math.max((z - line(y)) * 0.72, -0.085 - y,
    0.0265 - Math.hypot((y + 0.008) * 0.85, z + 0.012) - Math.max(0, 0.06 - Math.abs(x)))
  const scalp = blend(0.03, skull, egg([0, -0.03, -0.05], [0.058, 0.06, 0.05]))
  const cap = (x, y, z) => {
    const r = region(x, y, z)
    if (r > 0.05) return r
    const d = scalp(x, y, z)
    return Math.max(d - 0.009 - 0.0025 * Math.sin(Math.atan2(x, 0.05 - z) * 26 + y * 30), -d - 0.012, r)
  }
  statue.sculpt('hair', cap, uniform([-0.106, -0.1, -0.14], [0.106, 0.146, 0.1], 0.0062), ([x, y, z]) =>
    mix(C.hairDark, C.hair, 0.45 * noise(x * 90, y * 25, z * 40) + 0.2 * smooth(0, 0.12, y)), HEAD)

  const roll = dice(1851)
  const strand = (turn, rise, flow, long, lift, wide, curl = 0) => {
    const [a, e] = [(turn * Math.PI) / 180, (rise * Math.PI) / 180]
    const n = [Math.sin(a) * Math.cos(e), Math.sin(e), Math.cos(a) * Math.cos(e)]
    const root = [n[0] * 0.082, 0.035 + n[1] * 0.093, -0.02 + n[2] * 0.101]
    const t = across(flow, n)
    const bend = mul(cross(n, t), curl * long)
    const at = (along, up, side) => outside(HEAD, add(add(add(root, t, along * long), n, up * long + 0.002), bend, side))
    const glow = roll(-0.14, 0.2)
    lock(statue, 'hair', [at(0, 0, 0), at(0.28, lift * 0.75, 0.1), at(0.68, lift, 0.35), at(1.05, lift * 0.72, 1)],
      turned(HEAD, n), wide, (u, v) => {
        const ridge = v > 0.1 && v < 0.6 ? 0.2 : -0.12
        const shade = clamp(0.1 + u * 0.72 + ridge + glow)
        return shade < 0.5 ? mix(C.hairDark, C.hair, shade * 2) : mix(C.hair, C.hairLight, (shade - 0.5) * 1.7)
      }, { rows: 8 })
  }
  const j = (by) => roll(-by, by)
  // Nape and back, down.
  for (const [rise, count, long] of [[-32, 9, 0.045], [-10, 11, 0.06], [14, 11, 0.07], [36, 11, 0.075]]) {
    for (let i = 0; i < count; i++) {
      const turn = 112 + (136 * (i + 0.5)) / count + j(5)
      strand(turn, rise + j(5), [j(0.25), -1, -0.35], long * roll(0.85, 1.25), 0.22, roll(0.012, 0.017), j(0.25))
    }
  }
  // Sides, brushed back over the ears.
  for (const s of [-1, 1]) for (const [rise, count, long] of [[14, 6, 0.056], [27, 6, 0.066], [41, 7, 0.078]]) {
    for (let i = 0; i < count; i++) {
      strand(s * (46 + (70 * i) / (count - 1) + j(5)), rise + j(4), [s * 0.1, 0.22, -1], long * roll(0.85, 1.2), 0.17, roll(0.011, 0.016), j(0.2))
    }
  }
  // Sideburns.
  for (const s of [-1, 1]) for (let i = 0; i < 3; i++) strand(s * (68 + i * 5), 4 - i * 5, [0, -1, 0.1], 0.034, 0.1, 0.01)
  // Top, up and back.
  for (const [rise, count, long] of [[54, 17, 0.09], [68, 13, 0.095], [82, 7, 0.095]]) {
    for (let i = 0; i < count; i++) {
      const turn = -115 + (230 * i) / (count - 1) + j(8)
      strand(turn, rise + j(4), [Math.sin((turn * Math.PI) / 180) * 0.3 + 0.35, 0.25, -1], long * roll(0.8, 1.25), roll(0.2, 0.42), roll(0.012, 0.019), j(0.35))
    }
  }
  // The tuft in front goes up and falls to one side.
  for (let i = 0; i < 17; i++) {
    const turn = -48 + 6 * i + j(3)
    strand(turn, 35 + j(4) - Math.abs(turn) * 0.1, [0.75 + turn * 0.008, 0.8, -0.3], roll(0.062, 0.098), roll(0.28, 0.5), roll(0.011, 0.018), roll(-0.15, 0.45))
  }
  for (const [turn, long, curl] of [[-33, 0.036, 0.3], [-20, 0.045, 0.4], [-9, 0.034, -0.25], [8, 0.04, 0.3], [18, 0.056, -0.4], [28, 0.046, 0.25], [39, 0.038, 0.3]]) {
    strand(turn, 31, [0.5 * Math.sign(turn), -1, 0.3], long, 0.42, 0.0115, curl)
  }
}

// ---------------------------------------------------------------- scarf

function scarf(statue) {
  const loop = (wide, deep, high, dip, vee, thick, tall, lean, phase) => (x, y, z) => {
    z += 0.018
    const turn = Math.atan2(x / wide, z / deep)
    const front = Math.cos(turn)
    const r = Math.sqrt(x * x + z * z)
    const edge = Math.sqrt((wide * Math.sin(turn)) ** 2 + (deep * front) ** 2)
    const v = y - (high - dip * front - vee * Math.max(front, 0) ** 5)
    const a = r - edge + v * lean
    const fold = Math.sin(v * 150 + 2.4 * Math.sin(turn * 2 + phase) + turn * 1.5 + phase)
    const k = Math.sqrt((a / thick) ** 2 + (v / tall) ** 2)
    return (k - 1) * Math.min(thick, tall) * 0.8 - 0.0048 * fold - 0.002 * Math.sin(turn * 9 + v * 60)
  }
  const inner = loop(0.092, 0.092, 1.5, 0.036, 0.004, 0.028, 0.05, 0.2, 0.4)
  const outer = loop(0.142, 0.132, 1.468, 0.04, 0.018, 0.036, 0.058, 0.62, 2.1)
  const field = blend(0.006, inner, outer)
  statue.sculpt('cloth', field, uniform([-0.215, 1.3, -0.215], [0.215, 1.6, 0.2], 0.0062), (p) => {
    const [x, y, z] = p
    const c = paints.red([x, y * 2.2, z])
    return mix(c, C.redDark, 0.55 * smooth(0.002, -0.006, inner(x, y, z) - outer(x, y, z)))
  })

  const tail = (points, wide, phase) => {
    const rows = way(points, 26)
    const rings = rows.map(({ u, p, t }) => {
      const side = across([1, 0.12, 0.35], t)
      const out = cross(t, side)
      const w = wide * (0.5 + 0.6 * smooth(0, 0.45, u))
      const at = (a, lift) => {
        const wave = Math.sin(a * 5.2 + phase + u * 3.4) * 0.013 * (0.4 + u) + Math.sin(a * 11 + u * 5) * 0.003
        // The end is torn.
        const torn = u === 1 ? 0.03 * hash(Math.round(a * 5), phase, 3) : 0
        return add(add(add(p, side, a * w), out, wave + lift * (1 - a * a * 0.7)), t, torn)
      }
      const top = Array.from({ length: 13 }, (_, i) => at(-1 + i / 6, 0.0042))
      return [...top, ...Array.from({ length: 11 }, (_, i) => at(1 - (i + 1) / 6, -0.0042))]
    })
    statue.loft('cloth', rings, (u, v, p) => {
      const c = mix(paints.red(p), C.redDark, 0.25 + 0.3 * Math.sin(v * 40 + phase) * 0.5)
      return u > 0.91 && u < 0.95 ? C.brass : mix(c, C.redLight, 0.25 * u)
    })
  }
  tail([[0.045, 1.5, -0.13], [0.065, 1.43, -0.185], [0.1, 1.29, -0.215], [0.15, 1.13, -0.265], [0.2, 1.0, -0.35], [0.27, 0.93, -0.45]], 0.062, 0.3)
  tail([[0.0, 1.49, -0.14], [-0.005, 1.42, -0.19], [0.01, 1.3, -0.205], [0.035, 1.18, -0.24], [0.06, 1.08, -0.31]], 0.05, 2.2)
}

// ---------------------------------------------------------------- torso

const pelvis = blend(0.05, egg([0, 0.945, -0.005], [0.148, 0.105, 0.105]),
  egg([-0.07, 0.915, -0.055], [0.075, 0.08, 0.07]), egg([0.07, 0.915, -0.055], [0.075, 0.08, 0.07]))
const torso = (() => {
  const mirrored = [-1, 1].flatMap((s) => [
    egg([s * 0.076, 1.335, 0.068], [0.088, 0.066, 0.052]),
    egg([s * 0.125, 1.27, -0.035], [0.062, 0.13, 0.075]),
    seg([s * 0.05, 1.49, -0.035], [s * 0.2, 1.415, -0.02], 0.042, 0.052),
  ])
  return blend(0.05, egg([0, 1.295, -0.008], [0.168, 0.185, 0.118]), egg([0, 1.1, 0], [0.128, 0.14, 0.096]), ...mirrored, pelvis)
})()

function trunk(statue) {
  statue.sculpt('cloth', torso, uniform([-0.27, 0.99, -0.17], [0.27, 1.55, 0.16], 0.0085), (p) => {
    // Quilted.
    const line = Math.min(Math.abs(Math.sin((p[0] + p[1]) * 62)), Math.abs(Math.sin((p[0] - p[1]) * 62)))
    return mix(C.navyDark, paints.cloth(p), 0.35 + 0.65 * smooth(0.05, 0.3, line))
  })

  const keel = (x, y, z) => torso(x, y, z) - (z > 0 ? 0.009 * Math.exp(-((x / 0.022) ** 2)) : 0)
  const hole = (x, y, z) => Math.min(
    Math.hypot(Math.abs(x) - 0.245, (y - 1.4) * 0.85, z + 0.01) - 0.098,
    Math.hypot(x, z + 0.012) - 0.086)
  const chest = (x, y, z) => Math.max(1.225 - 0.045 * Math.max(0, 1 - Math.abs(x) / 0.13) - y, y - 1.445, -hole(x, y, z))
  const chestPaint = hemmed((p) => {
    const [x, y, z] = p
    const side = Math.abs(x)
    let c = mix(paints.steel(p), C.silver, 0.45 * smooth(1.3, 1.42, y))
    if (z > 0) {
      // Two engraved lines follow the breast.
      for (const [at, bend] of [[1.285, 2.6], [1.3, 2.6]]) {
        const d = Math.abs(y - at + bend * (side - 0.075) ** 2 * 2)
        c = mix(c, C.steelDark, 0.75 * smooth(0.0055, 0.002, d) * smooth(0.015, 0.03, side))
      }
      c = mix(c, C.silver, 0.6 * smooth(0.009, 0.003, side))
    }
    return c
  }, paints.brass, chest, 0.011)
  statue.sculpt('metal', worn(keel, chest, 0.015, 0.011), uniform([-0.25, 1.15, -0.2], [0.25, 1.5, 0.175], 0.0062), chestPaint)

  // Leather lames on the belly, one over the other.
  const belly = (x, y, z) => Math.max(1.02 - y, y - 1.245)
  const lames = (x, y, z) => {
    const b = belly(x, y, z)
    if (b > 0.05) return b
    const d = torso(x, y, z)
    const t = (y - 1.02 + 0.03 * Math.min(1, Math.abs(x) / 0.13)) / 0.047
    return Math.max(d - 0.007 - 0.0075 * (1 - (t - Math.floor(t))), -d - 0.012, b)
  }
  statue.sculpt('leather', lames, uniform([-0.225, 1.005, -0.175], [0.225, 1.26, 0.17], 0.0064), (p) => {
    const t = (p[1] - 1.02 + 0.03 * Math.min(1, Math.abs(p[0]) / 0.13)) / 0.047
    const f = t - Math.floor(t)
    const c = mix(paints.leather(p), C.tan, 0.6 * smooth(0.2, 0.04, f))
    return mix(c, C.leatherDark, 0.8 * smooth(0.82, 0.98, f))
  })
  for (const s of [-1, 1]) for (let i = 0; i < 4; i++) {
    stud(statue, onto(torso, [s * 0.055, 1.075 + i * 0.047 - 0.012, 0.12], undefined, 0.012), 0.0062)
  }

  // From the left shoulder to the right hip.
  const bias = unit([0.62, -0.78, 0.05])
  const strap = (x, y, z) => Math.max(belt([0, 1.27, 0], cross([0, 0, 1], bias), 0.021)(x, y, z), 1.05 - y, y - 1.47)
  statue.sculpt('leather', worn(torso, strap, 0.028, 0.004, 0.002), uniform([-0.21, 1.03, -0.19], [0.21, 1.49, 0.185], 0.0062), (p) => {
    const r = strap(...p)
    const stitch = Math.abs(r + 0.0075) < 0.0022 && Math.sin(dot(p, bias) * 520) > 0
    return stitch ? C.tan : mix(paints.leather(p), C.leatherDark, 0.35)
  })
  buckle(statue, onto(torso, [0.03, 1.31, 0.17], [-0.62, 0.78, 0], 0.03), 0.031, 0.024)

  // Two belts, the second hangs on the right.
  const first = belt([0, 1.018, 0], [0, 1, 0.04], 0.023)
  statue.sculpt('leather', worn(torso, first, 0.024, 0.005, 0.002), uniform([-0.2, 0.98, -0.16], [0.2, 1.056, 0.17], 0.006), (p) =>
    mix(paints.boot(p), C.tan, 0.5 * smooth(-0.007, -0.003, first(...p))))
  const second = belt([0, 0.982, 0], [0.24, 1, 0.05], 0.017)
  statue.sculpt('leather', worn(torso, second, 0.034, 0.004, 0.002), uniform([-0.225, 0.9, -0.2], [0.225, 1.06, 0.18], 0.006), paints.leather)
  buckle(statue, onto(torso, [0, 1.018, 0.16], undefined, 0.027), 0.036, 0.031)
  for (const x of [-0.11, -0.075, 0.075, 0.11]) stud(statue, onto(torso, [x, 1.018, 0.13], undefined, 0.024), 0.0075)

  pouch(statue, onto(torso, [0.165, 0.965, 0.075], undefined, 0.045), 0.04, 0.046, 0.026)
  pouch(statue, onto(torso, [0.155, 0.975, -0.1], undefined, 0.045), 0.045, 0.043, 0.027)
  pouch(statue, onto(torso, [-0.09, 0.975, -0.15], undefined, 0.045), 0.05, 0.04, 0.026)
}

function stud(statue, at, wide, paint = C.brass) {
  statue.dome('metal', at, wide, wide * 0.62, (r) => mix(C.brassLight, r > 0.8 ? C.brassDark : paint, smooth(0, 0.7, r)), { sides: 9, rows: 3 })
}

function buckle(statue, at, wide, tall) {
  const frame = carve(0.002, box([0, 0, 0], [wide, tall, 0.0085], 0.005), box([0, 0, 0], [wide * 0.62, tall * 0.56, 0.03], 0.003))
  const field = blend(0.003, frame, seg([-wide * 0.8, 0, 0.004], [wide * 0.75, 0, 0.005], 0.0036))
  statue.sculpt('metal', field, uniform([-wide - 0.006, -tall - 0.006, -0.014], [wide + 0.006, tall + 0.006, 0.014], 0.0036), paints.brass, at)
}

function pouch(statue, at, wide, tall, deep) {
  const flap = (x, y) => -y - tall * 0.12 + 0.35 * Math.abs(x)
  const bag = box([0, 0, 0], [wide, tall, deep], 0.014)
  const field = (x, y, z) => bag(x, y, z) - 0.0055 * smooth(0.002, -0.002, flap(x, y)) * smooth(-0.01, 0.005, z) - 0.002 * Math.sin(y * 90 + x * 30)
  statue.sculpt('leather', field, uniform([-wide - 0.012, -tall - 0.012, -deep - 0.01], [wide + 0.012, tall + 0.012, deep + 0.014], 0.0062), (p) => {
    const f = flap(p[0], p[1])
    const c = f < 0 ? paints.leather(p) : paints.boot(p)
    return mix(c, C.tan, 0.6 * smooth(-0.009, -0.003, f) * (f < 0.001 ? 1 : 0))
  }, at)
  stud(statue, { ...at, o: outside(at, [0, -tall * 0.02, deep + 0.004]) }, 0.0085)
}

// ---------------------------------------------------------------- legs

function legs(statue) {
  const thigh = ({ side, hip, knee, ankle }) => {
    const front = across([side * 0.25, 0, 1], unit(sub(knee, hip)))
    const on = (t, by) => add(mix(hip, knee, t), front, by)
    return blend(0.03, seg(hip, knee, 0.09, 0.058),
      seg(on(0.25, 0.022), on(0.72, 0.024), 0.066, 0.05),
      seg(on(0.2, -0.03), on(0.65, -0.022), 0.06, 0.044),
      seg(knee, mix(knee, ankle, 0.35), 0.057, 0.056))
  }
  const pants = blend(0.03, pelvis, thigh(RIGHT), thigh(LEFT))
  const creased = (x, y, z) => {
    const deep = 0.3 + 0.7 * smooth(0.74, 0.58, y) + 0.4 * smooth(0.8, 0.88, y)
    const d = pants(x, y, z)
    return Math.abs(d) > 0.03 ? d : d - 0.0055 * deep * crease(x, y, z, y + z * 0.3)
  }
  statue.sculpt('cloth', creased, uniform([-0.33, 0.37, -0.16], [0.35, 1.03, 0.29], 0.0088), (p) => {
    const fold = crease(...p, p[1] + p[2] * 0.3)
    return mix(paints.cloth(p), fold > 0 ? C.navyLight : C.navyDark, Math.abs(fold) * 0.32)
  })

  // Leather and steel that hang from the belt.
  for (const [turn, wide, long, off, steel] of [
    [-34, 0.05, 0.15, 0.017, false], [34, 0.05, 0.15, 0.017, false],
    [-86, 0.076, 0.215, 0.03, true], [86, 0.076, 0.215, 0.03, true],
    [-140, 0.062, 0.17, 0.018, false], [140, 0.062, 0.17, 0.018, false],
  ]) {
    const a = (turn * Math.PI) / 180
    const at = place([0, 0.995, 0], [Math.sin(a), 0, Math.cos(a)])
    const region = within(at, (x, y, z) => {
      const t = clamp(-y / long)
      const w = wide * (0.86 + 0.24 * Math.sin(t * 2.4)) * (t > 0.72 ? 1 - ((t - 0.72) / 0.28) ** 1.6 : 1)
      return Math.max((Math.abs(x) - w) * 0.8, y, -y - long, 0.068 - z)
    })
    const middle = outside(at, [0, -long / 2, 0.14])
    const paint = hemmed(steel ? paints.dark : paints.leather, steel ? paints.brass : paints.tan, region, steel ? 0.012 : 0.007)
    statue.sculpt(steel ? 'metal' : 'leather', worn(pants, region, off, steel ? 0.012 : 0.007), around([middle], long / 2 + 0.075, 0.0066), paint)
    if (steel) {
      const gem = onto(pants, outside(at, [0, -long * 0.42, 0.2]), undefined, off - 0.001)
      const setting = within(place([0, 0, 0], [0, 0, 1]), (x, y, z) => {
        const d = (Math.abs(x) * 1.5 + Math.abs(y)) / 1.8
        return Math.max(Math.abs(d - 0.026) - 0.0058, Math.abs(z) - 0.011)
      })
      statue.sculpt('metal', setting, uniform([-0.036, -0.056, -0.016], [0.036, 0.056, 0.016], 0.0042), paints.brass, gem)
      jewel(statue, { ...gem, o: add(gem.o, gem.z, 0.002) }, 0.027, 0.042, 0.017, [C.ember, C.fire, C.hot])
    } else stud(statue, onto(pants, outside(at, [0, -long * 0.72, 0.2]), undefined, off), 0.008)
  }
  for (const side of [RIGHT, LEFT]) boot(statue, side)
}

/** A cut stone: flat faces, lighter towards the top. */
function jewel(statue, at, wide, tall, high, [dark, body, light]) {
  const rim = [[wide, 0], [wide * 0.5, tall * 0.5], [0, tall], [-wide * 0.5, tall * 0.5], [-wide, 0], [-wide * 0.5, -tall * 0.5], [0, -tall], [wide * 0.5, -tall * 0.5]]
  const p = (x, y, z) => outside(at, [x, y, z])
  const face = (points, colors) => {
    const n = cross(sub(points[1], points[0]), sub(points[2], points[0]))
    const normal = mul(unit(n), dot(n, at.z) < 0 ? -1 : 1)
    statue.put('glow', points, points.map(() => normal), colors, points.length === 3 ? [[0, 1, 2]] : [[0, 1, 2], [0, 2, 3]])
  }
  rim.forEach(([x, y], i) => {
    const [a, b] = rim[(i + 1) % rim.length]
    const lit = i % 2 ? 0.35 : 0
    const edge = mix(dark, body, lit + (y + b > 0 ? 0.35 : 0))
    face([p(x, y, 0), p(a, b, 0), p(a * 0.5, b * 0.5, high), p(x * 0.5, y * 0.5, high)], [edge, edge, mix(body, light, lit), mix(body, light, lit)])
    face([p(x * 0.5, y * 0.5, high), p(a * 0.5, b * 0.5, high), p(0, 0, high * 1.12)], [body, mix(body, light, 0.4), light])
  })
}

function boot(statue, { side, knee, ankle, toe }) {
  const down = unit(sub(ankle, knee))
  const shin = place(knee, across([toe[0], 0, toe[2]], down), mul(down, -1))
  const long = size(sub(ankle, knee))
  const foot = place([ankle[0], 0, ankle[2]], toe)
  const step = blend(0.028,
    egg([0, 0.055, -0.042], [0.041, 0.05, 0.046]),
    seg([0, 0.085, -0.012], [0, 0.05, 0.095], 0.046, 0.038),
    egg([side * -0.004, 0.043, 0.128], [0.05, 0.034, 0.06]))
  const shaft = blend(0.03,
    within(shin, blend(0.03, seg([0, -0.1, 0], [0, -long, 0], 0.062, 0.043), seg([0, -0.13, -0.02], [0, -0.24, -0.018], 0.05, 0.042))),
    within(foot, step))
  const height = (p) => dot(sub(p, knee), shin.y)
  const leather = (x, y, z) => {
    const h = height([x, y, z])
    // It wrinkles around the ankle.
    const fold = 0.0032 * Math.sin(h * 130 + 3 * Math.sin(x * 30)) * smooth(-0.27, -0.34, h) * smooth(0.03, 0.07, y)
    return Math.max(shaft(x, y, z) - fold, h + 0.085, 0.012 - y)
  }
  const box3 = around([add(knee, [0, -0.05, 0]), outside(foot, [0, 0.03, 0.17]), outside(foot, [0, 0.03, -0.07])], 0.085, 0.0075)
  box3[1][0] = -0.012
  statue.sculpt('leather', leather, box3, paints.boot)

  const sole = (x, y, z) => {
    const t = clamp((z + 0.045) / 0.175)
    const flat = Math.hypot(x, z + 0.045 - 0.175 * t) - (0.044 + 0.014 * t)
    const arch = z > -0.02 && z < 0.045 ? 0.009 : 0
    return Math.max(flat, y - 0.027, arch - y)
  }
  statue.sculpt('leather', sole, uniform([-0.07, -0.008, -0.1], [0.07, 0.036, 0.2], 0.0065), (p) => mix(C.sole, C.leatherDark, smooth(0.01, 0.027, p[1])), foot)

  // Steel on the toes.
  const tip = within(foot, (x, y, z) => Math.max(0.105 + 0.25 * Math.abs(x) - z, 0.024 - y))
  statue.sculpt('metal', worn(within(foot, step), tip, 0.0065, 0.008), around([outside(foot, [0, 0.05, 0.14])], 0.078, 0.0062),
    hemmed(paints.dark, paints.brass, tip, 0.008))

  const calf = (x, y, z) => shaft(x, y, z)
  const cuff = within(shin, (x, y, z) => Math.abs(y + 0.1) - 0.024)
  const near = (y, by) => around([outside(shin, [0, y, 0])], by, 0.0064)
  statue.sculpt('leather', worn(calf, cuff, 0.015, 0.006), near(-0.1, 0.1), hemmed(paints.leather, paints.tan, cuff, 0.007))
  for (const y of [-0.205, -0.295]) {
    const band = within(shin, (_, h) => Math.abs(h - y) - 0.0125)
    statue.sculpt('leather', worn(calf, band, 0.0095), near(y, 0.09), paints.tan)
    buckle(statue, onto(calf, outside(shin, [side * 0.09, y, 0.005]), shin.y, 0.0125), 0.014, 0.017)
  }

  const plate = within(shin, (x, y, z) => {
    const t = clamp((-y - 0.075) / 0.275)
    return Math.max((Math.abs(x) - 0.051 * (1 - t ** 2.4) - 0.006) * 0.85, y + 0.075, -0.35 - y, -z)
  })
  const ridged = (x, y, z) => calf(x, y, z) - 0.009 * Math.exp(-((dot(sub([x, y, z], knee), shin.x) / 0.016) ** 2))
  statue.sculpt('metal', worn(ridged, plate, 0.019, 0.009), around([outside(shin, [0, -0.1, 0.05]), outside(shin, [0, -0.32, 0.05])], 0.075, 0.0062),
    hemmed(paints.steel, paints.brass, plate, 0.009))

  const cop = (x, y, z) => {
    const dome = egg([0, 0.005, 0.02], [0.062, 0.068, 0.062])(x, y, z) - 0.008 * Math.exp(-((x / 0.013) ** 2))
    const wing = egg([side * 0.06, -0.002, 0.002], [0.016, 0.036, 0.034])(x, y, z)
    const rim = smooth(0.034, 0.03, z) * 0.0045
    return melt(Math.max(dome - rim, 0.018 - z + Math.abs(y) * 0.15), wing, 0.012)
  }
  statue.sculpt('metal', cop, uniform([-0.088, -0.085, -0.045], [0.088, 0.085, 0.105], 0.0062), (p) =>
    p[2] < 0.033 && Math.abs(p[0]) < 0.07 ? paints.brass(p) : paints.steel(p), shin)
  stud(statue, { ...shin, z: mul(shin.x, side), x: shin.z, o: outside(shin, [side * 0.075, -0.002, 0.002]) }, 0.011)
}

// ---------------------------------------------------------------- arms

function arm(statue, { side, shoulder, elbow, wrist }) {
  const [high, low] = [unit(sub(elbow, shoulder)), unit(sub(wrist, elbow))]
  const front = across([0, 0.2, 1], high)
  const sleeve = blend(0.022, seg(shoulder, elbow, 0.059, 0.044),
    egg(add(shoulder, [side * 0.02, -0.02, 0]), [0.064, 0.075, 0.068]),
    seg(add(mix(shoulder, elbow, 0.4), front, 0.016), add(mix(shoulder, elbow, 0.72), front, 0.014), 0.046, 0.041),
    seg(elbow, mix(elbow, wrist, 0.35), 0.044, 0.042))
  const folded = (x, y, z) => {
    const t = dot(sub([x, y, z], shoulder), high)
    const d = sleeve(x, y, z)
    return Math.abs(d) > 0.03 ? d : d - 0.005 * crease(x, y, z, t * 1.25) * smooth(0.06, 0.16, t)
  }
  statue.sculpt('cloth', folded, around([shoulder, elbow, mix(elbow, wrist, 0.35)], 0.09, 0.0078), (p) => {
    const t = dot(sub(p, shoulder), high)
    return mix(paints.cloth(p), C.navyLight, 0.22 + 0.25 * crease(...p, t * 1.25))
  })

  const long = size(sub(wrist, elbow))
  const fore = place(elbow, across([side, 0.25, 0.1], low), mul(low, -1))
  const lower = within(fore, blend(0.02, seg([0, 0, 0], [0, -long, 0], 0.043, 0.03), seg([0, -0.045, 0.012], [0, -0.13, 0.008], 0.042, 0.036)))
  const guard = within(fore, (_, y) => Math.max(y + 0.055, -y - long - 0.004))
  const reach = around([elbow, wrist], 0.075, 0.0062)
  statue.sculpt('leather', worn(lower, guard, 0.0085, 0.008), reach, hemmed(paints.leather, paints.tan, guard, 0.008))
  for (const y of [-0.095, -0.2]) {
    const band = within(fore, (_, h) => Math.abs(h - y) - 0.0095)
    statue.sculpt('leather', worn(lower, band, 0.0135), around([outside(fore, [0, y, 0])], 0.074, 0.006), paints.boot)
  }
  const plate = within(fore, (x, y, z) => {
    const t = clamp((-y - 0.04) / (long - 0.045))
    return Math.max((Math.abs(x) - 0.034 - 0.01 * Math.sin(t * 3)) * 0.9, y + 0.04 + Math.abs(x) * 0.5, -y - long + 0.005 + Math.abs(x) * 0.5, -z)
  })
  statue.sculpt('metal', worn(lower, plate, 0.0185, 0.0075), reach, hemmed(side < 0 ? paints.dark : paints.steel, paints.brass, plate, 0.0075))
  for (const y of [-0.095, -0.2]) stud(statue, onto(lower, outside(fore, [0, y, 0.08]), undefined, 0.0185), 0.008)

  const back = place(elbow, unit(sub(high, low)), mul(low, -1))
  const cop = (x, y, z) => Math.max(egg([0, 0, 0.004], [0.053, 0.056, 0.058])(x, y, z) - 0.006 * Math.exp(-((x / 0.011) ** 2)) - 0.004 * smooth(0.02, 0.016, z), 0.006 - z)
  statue.sculpt('metal', cop, uniform([-0.066, -0.068, -0.004], [0.066, 0.068, 0.08], 0.006), (p) => (p[2] < 0.019 ? paints.brass(p) : paints.steel(p)), back)
}

/** A closed hand. In its place x is where the palm looks, y the knuckles, z the thumb. */
function fist(statue, at, open) {
  const fingers = [0.03, 0.0105, -0.009, -0.0275].map((z, i) => {
    const r = [0.0118, 0.0122, 0.0116, 0.0102][i]
    const [k, reach] = [[0.086, 0.09, 0.086, 0.078][i], [1, 1.05, 1, 0.9][i]]
    const chain = [[-0.002, k, z], [0.036 * reach, k + 0.014, z], [0.063 * open * reach, k - 0.017, z], [0.043 * open, 0.036, z]]
    return blend(0.004, seg(chain[0], chain[1], r * 1.08, r), seg(chain[1], chain[2], r, r * 0.95), seg(chain[2], chain[3], r * 0.95, r * 0.85))
  })
  const palm = blend(0.016, box([0, 0.046, 0.001], [0.0165, 0.043, 0.04], 0.013), seg([0, -0.01, 0], [0, 0.03, 0], 0.029, 0.026),
    egg([0.014, 0.03, 0.028], [0.018, 0.028, 0.02]))
  const thumb = blend(0.004, seg([0.012, 0.022, 0.04], [0.045, 0.052, 0.052], 0.0145, 0.0125), seg([0.045, 0.052, 0.052], [0.066 * open, 0.083, 0.04], 0.0125, 0.0105))
  const flesh = (x, y, z) => {
    let d = palm(x, y, z)
    let f = fingers[0](x, y, z)
    for (let i = 1; i < 4; i++) f = melt(f, fingers[i](x, y, z), 0.0025)
    d = melt(d, f, 0.009)
    return melt(d, thumb(x, y, z), 0.007)
  }
  statue.sculpt('leather', flesh, uniform([-0.035, -0.045, -0.055], [0.09, 0.122, 0.075], 0.0038), (p) => {
    const [x, y, z] = p
    const gap = Math.min(...[0.0202, 0.0007, -0.0183].map((s) => Math.abs(z - s)))
    const c = mix(paints.leather(p), C.tan, 0.35)
    return y > 0.075 || x > 0.03 ? mix(c, C.leatherDark, 0.75 * smooth(0.0035, 0.001, gap)) : c
  }, at)
  // Steel on the back of the hand.
  const cover = (x, y, z) => Math.max((Math.abs(z - 0.001) - 0.033) * 0.95, Math.abs(y - 0.045) - 0.031 + Math.abs(z) * 0.25, x)
  statue.sculpt('metal', worn(palm, cover, 0.0068, 0.006, 0.0025), uniform([-0.042, 0.002, -0.045], [0.006, 0.088, 0.047], 0.0046), hemmed(paints.steel, paints.brass, cover, 0.006), at)
  for (const [i, z] of [0.03, 0.0105, -0.009, -0.0275].entries()) {
    const knuckle = onto(flesh, [-0.02, [0.09, 0.094, 0.09, 0.082][i], z], [0, 0, 1], -0.001)
    stud(statue, { o: outside(at, knuckle.o), x: turned(at, knuckle.x), y: turned(at, knuckle.y), z: turned(at, knuckle.z) }, 0.0088, C.steel)
  }
}

function pauldron(statue, { side, shoulder, elbow }) {
  const down = unit(sub(elbow, shoulder))
  const out = unit([side * 0.62, 0.76, 0.12])
  const body = side < 0 ? paints.dark : paints.silver
  for (let i = 2; i >= 0; i--) {
    const wide = [0.106, 0.1, 0.09][i]
    const at = place(add(add(shoulder, [side * 0.008, 0.004, 0]), down, i * 0.043), unit(add(out, down, i * 0.28)), [0, 0, 1])
    const dome = egg([0, 0, 0], [wide * 0.98, wide * 1.1, wide * 0.94])
    const cut = i ? 0.012 : 0.004
    const field = (x, y, z) => {
      const ridges = side > 0 && !i ? 0.0045 * (Math.exp(-((x / 0.009) ** 2)) + Math.exp(-(((Math.abs(x) - 0.042) / 0.008) ** 2))) : 0
      const d = dome(x, y, z)
      return Math.max(-melt(ridges - d + 0.0058 * smooth(cut + 0.018, cut + 0.012, z), z - cut, 0.008), -d - 0.017)
    }
    const by = wide * 1.1 + 0.014
    statue.sculpt('metal', field, uniform([-by, -by, -0.006], [by, by, by], 0.0066), (p) => {
      if (p[2] < cut + 0.0165) return i || side > 0 ? paints.brass(p) : paints.silver(p)
      let c = body(p)
      c = mix(c, C.black, 0.5 * smooth(cut + 0.026, cut + 0.018, p[2]))
      return mix(c, side < 0 ? C.navyLight : C.white, 0.35 * smooth(0.05, 0.095, p[2]))
    }, at)
    for (let k = 0; k < 7; k++) {
      const a = (k / 7) * Math.PI * 2 + 0.4
      const spot = onto(dome, [Math.cos(a) * wide, Math.sin(a) * wide, cut + 0.009], undefined, 0.005)
      stud(statue, { o: outside(at, spot.o), x: turned(at, spot.x), y: turned(at, spot.y), z: turned(at, spot.z) }, 0.0052, C.steel)
    }
  }
  if (side > 0) return

  // The orb looks out and forward, held by a ring and four claws.
  const look = unit([-0.72, 0.36, 0.6])
  const at = place(add(add(shoulder, [-0.008, 0.004, 0]), look, 0.096), look)
  const claws = [0, 1, 2, 3].map((i) => {
    const a = (i / 4) * Math.PI * 2 + 0.78
    const on = (r, z) => [Math.cos(a) * r, Math.sin(a) * r, z]
    return blend(0.004, seg(on(0.06, -0.008), on(0.051, 0.016), 0.0085, 0.0065), seg(on(0.051, 0.016), on(0.036, 0.029), 0.0065, 0.0028))
  })
  const socket = blend(0.004, ring(0.049, 0.0098), (x, y, z) => Math.max(Math.abs(Math.hypot(x, y) - 0.058) - 0.008, Math.abs(z + 0.008) - 0.01), ...claws)
  statue.sculpt('metal', socket, uniform([-0.074, -0.074, -0.024], [0.074, 0.074, 0.038], 0.0046), (p) =>
    Math.hypot(p[0], p[1]) > 0.0595 ? paints.dark(p) : paints.silver(p), at)
  statue.dome('glow', at, 0.042, 0.032, (r, turn) => {
    const swirl = noise(3 + r * 5 * Math.cos(turn + r * 2.4), 7 + r * 5 * Math.sin(turn + r * 2.4), 1.7)
    const shine = Math.hypot(r * Math.cos(turn) + 0.22, r * Math.sin(turn) - 0.3)
    let c = mix(C.blueHot, C.blue, smooth(0.05, 0.5, r + (swirl - 0.5) * 0.5))
    c = mix(c, C.blueDark, smooth(0.55, 1, r + (swirl - 0.5) * 0.35))
    return mix(c, [1, 1, 1], 0.9 * smooth(0.2, 0.08, shine))
  }, { sides: 36, rows: 14 })
}

// ---------------------------------------------------------------- sword

function sword(statue, at) {
  // Hilt: z is where the blade goes, y its upper edge, x its flat side.
  const grip = (x, y, z) => {
    const twist = Math.sin(z * 210 + Math.atan2(y, x))
    return Math.max(Math.hypot(x * 1.1, y * 0.9) - 0.0155 - 0.0016 * twist, Math.abs(z + 0.012) - 0.078)
  }
  statue.sculpt('leather', grip, uniform([-0.024, -0.026, -0.098], [0.024, 0.026, 0.074], 0.0046), (p) =>
    mix(C.leatherDark, C.leather, 0.5 + 0.5 * Math.sin(p[2] * 210 + Math.atan2(p[1], p[0]))), at)

  const wings = [-1, 1].flatMap((s) => [
    seg([0, 0, 0.076], [0, s * 0.062, 0.084], 0.0185, 0.0145),
    seg([0, s * 0.062, 0.084], [0, s * 0.108, 0.122], 0.0145, 0.0045),
    seg([0, s * 0.052, 0.088], [0, s * 0.045, 0.158], 0.012, 0.003),
  ])
  const guard = blend(0.012, box([0, 0, 0.088], [0.0215, 0.035, 0.027], 0.009), ...wings)
  statue.sculpt('metal', guard, uniform([-0.032, -0.122, 0.045], [0.032, 0.122, 0.17], 0.0046), (p) =>
    mix(paints.brass(p), paints.dark(p), smooth(0.03, 0.045, Math.abs(p[1])) * smooth(0.092, 0.075, Math.abs(p[1]))), at)
  const knob = blend(0.006, egg([0, 0, -0.106], [0.02, 0.024, 0.02]), within({ ...WORLD, o: [0, 0, -0.088] }, ring(0.0135, 0.006)))
  statue.sculpt('metal', knob, uniform([-0.028, -0.031, -0.134], [0.028, 0.031, -0.076], 0.0044), paints.brass, at)
  for (const s of [-1, 1]) {
    jewel(statue, { o: outside(at, [s * 0.0205, 0, 0.088]), z: mul(at.x, s), y: at.z, x: at.y }, 0.017, 0.022, 0.008, [C.ember, C.fire, C.hot])
  }

  // The blade, face by face: silver above, burning in the middle and below.
  const [from, long, rows] = [0.108, 0.93, 40]
  const half = (u) => 0.041 * (1 + 0.16 * Math.sin(u * 5.2 - 0.6) * (1 - u)) * (u > 0.78 ? Math.max(1 - ((u - 0.78) / 0.22) ** 1.35, 0) : 1)
  const section = (u) => {
    const [w, t] = [Math.max(half(u), 0.0004), 0.0105 * (1 - 0.45 * u) * (u > 0.8 ? 1 - ((u - 0.8) / 0.2) * 0.9 : 1)]
    const f = w * 0.3 * smooth(0.93, 0.78, u) + w * 0.02
    const top = [[w, 0], [w * 0.6, t], [f, t], [f * 0.7, t * 0.35], [-f * 0.7, t * 0.35], [-f, t], [-w * 0.6, t], [-w, 0]]
    return [...top, ...top.slice(1, 7).reverse().map(([y, x]) => [y, -x])]
  }
  const kinds = ['edge', 'flat', 'wall', 'core', 'wall', 'low', 'burn', 'burn', 'low', 'wall', 'core', 'wall', 'flat', 'edge']
  const heat = (kind, u, y, x) => {
    const lick = noise(u * 17, y * 60 + 5, x > 0 ? 1 : 4)
    const fire = smooth(0.45, 1, u + (lick - 0.5) * 0.35)
    if (kind === 'core') return mix(mix(C.fire, C.flame, 0.3 + 0.7 * lick), C.hot, 0.25 + 0.6 * fire)
    if (kind === 'wall') return mix(C.ember, C.fire, lick)
    if (kind === 'edge') return mix(mix(C.silver, [1, 1, 1], 0.6 * lick), C.hot, fire)
    if (kind === 'burn') return mix(mix(C.fire, C.flame, lick), C.hot, fire * 0.6)
    const steel = mix(C.steelDark, C.steel, 0.35 + 0.65 * lick)
    const glow = clamp(fire + (kind === 'low' ? 0.55 : 0.16) + 0.3 * smooth(0.12, 0, u))
    return mix(steel, mix(C.ember, C.fire, 0.35 + 0.65 * lick), glow)
  }
  for (let i = 0; i < rows; i++) {
    const [u, v] = [i / rows, (i + 1) / rows]
    const [a, b] = [section(u), section(v)]
    kinds.forEach((kind, j) => {
      const k = (j + 1) % kinds.length
      const corners = [[a[j], u], [a[k], u], [b[k], v], [b[j], v]]
      const points = corners.map(([[y, x], t]) => outside(at, [x, y, from + long * t]))
      const n = cross(sub(points[2], points[0]), sub(points[3], points[1]))
      const away = turned(at, [(a[j][1] + a[k][1]) || 0, a[j][0] + a[k][0], 0])
      const normal = mul(unit(n), dot(n, away) < 0 ? -1 : 1)
      statue.put('glow', points, points.map(() => normal), corners.map(([[y, x], t]) => heat(kind, t, y, x || a[k][1])), [[0, 1, 2], [0, 2, 3]])
    })
  }

  // Tongues of fire run towards the tip; black is nothing, since they are only added.
  const roll = dice(77)
  for (let i = 0; i < 26; i++) {
    const u = 0.06 + (0.84 * i) / 25
    const s = i % 3 === 0 ? 1 : -1
    const face = roll(-1, 1)
    const root = [face * 0.007, s * half(u) * roll(0.55, 0.95), from + long * u]
    const reach = roll(0.05, 0.115)
    const points = [root, add(root, [face * 0.012, s * reach * 0.22, reach * 0.4]), add(root, [face * 0.02, s * reach * 0.3, reach * 0.85]), add(root, [face * 0.014, s * reach * roll(0.1, 0.5), reach * 1.4])]
    lock(statue, 'flame', points.map((p) => outside(at, p)), at.x, roll(0.007, 0.013), (t) =>
      mul(mix(C.fire, C.ember, t), 0.75 * smooth(0, 0.2, t) * (1 - t) ** 1.2), { rows: 7, flat: 0.35 })
  }
  statue.loft('halo', Array.from({ length: 25 }, (_, i) => {
    const u = i / 24
    const swell = Math.sin(Math.PI * clamp(u * 0.94 + 0.03)) ** 0.45
    return Array.from({ length: 18 }, (_, j) => {
      const a = (j / 18) * Math.PI * 2
      return outside(at, [Math.sin(a) * 0.05 * swell, Math.cos(a) * (half(u) * 0.7 + 0.052) * swell, from - 0.03 + (long + 0.075) * u])
    })
  }), () => C.fire)
}

// ---------------------------------------------------------------- the light of the painting

const EDGE = { metal: [0.75, C.white], leather: [0.4, C.tan], cloth: [0.16, C.steel], skin: [0, C.white], hair: [0.1, C.hairLight], eye: [0, C.white] }

/** Drops what nobody can see, then paints cavities, worn edges, sun, shade and glow. */
function finish(statue, blade, orb) {
  const sun = unit([-0.45, 0.8, 0.5])
  const [cold, warm] = [[0.6, 0.55, 0.82], [1.16, 1.06, 0.93]]
  const line = sub(blade[1], blade[0])
  for (const [name, [worn, light]] of Object.entries(EDGE)) {
    const bag = statue.bags[name]
    const count = bag.p.length / 3
    const at = (list, i) => [list[i * 3], list[i * 3 + 1], list[i * 3 + 2]]
    const points = Array.from({ length: count }, (_, i) => at(bag.p, i))
    const hidden = points.map((p) => statue.near(p, 0.02) < -0.0055)

    const kept = []
    const [bend, links] = [new Float32Array(count), new Uint16Array(count)]
    for (let f = 0; f < bag.i.length; f += 3) {
      const face = [bag.i[f], bag.i[f + 1], bag.i[f + 2]]
      for (let e = 0; e < 3; e++) for (const [i, j] of [[face[e], face[(e + 1) % 3]], [face[(e + 1) % 3], face[e]]]) {
        const d = sub(points[j], points[i])
        bend[i] += dot(d, at(bag.n, i)) / (dot(d, d) + 1e-8)
        links[i]++
      }
      if (!face.every((i) => hidden[i])) kept.push(...face)
    }

    // Only the points that are left.
    const place = new Int32Array(count).fill(-1)
    const out = { p: [], n: [], c: [], i: [] }
    for (const i of kept) {
      if (place[i] < 0) {
        place[i] = out.p.length / 3
        const [p, n] = [points[i], at(bag.n, i)]
        let c = at(bag.c, i)
        const curve = bend[i] / Math.max(links[i], 1)
        if (name !== 'eye') {
          c = mix(c, light, worn * smooth(28, 115, -curve) * (0.55 + 0.45 * noise(p[0] * 60, p[1] * 60, p[2] * 60)))
          c = mul(c, 1 - 0.45 * smooth(18, 90, curve))
        }
        let open = 0
        for (const [reach, weight] of [[0.012, 0.28], [0.032, 0.38], [0.08, 0.34]]) {
          open += weight * clamp(statue.near(add(p, n, reach), reach) / reach)
        }
        const dim = 1 - open
        c = [c[0] * (1 - 0.66 * dim), c[1] * (1 - 0.76 * dim), c[2] * (1 - 0.66 * dim)]
        const facing = dot(n, sun) + (noise(p[0] * 34, p[1] * 20, p[2] * 34) - 0.5) * 0.35
        const lit = mix(cold, warm, smooth(-0.55, 0.65, facing))
        const low = 0.8 + 0.2 * smooth(0, 0.9, p[1])
        c = [c[0] * lit[0] * low, c[1] * lit[1] * low, c[2] * lit[2] * low]

        // Fire from the sword, a little blue from the orb.
        const t = clamp(dot(sub(p, blade[0]), line) / dot(line, line))
        const fire = sub(add(blade[0], line, t), p)
        const blue = sub(orb, p)
        const [df, db] = [size(fire), size(blue)]
        const kf = 0.5 * smooth(0.42, 0.04, df) * clamp(0.25 + dot(n, fire) / df) * (0.35 + 0.65 * open)
        const kb = 0.55 * smooth(0.13, 0.03, db) * clamp(0.3 + dot(n, blue) / db)
        c = add(add(c, C.fire, kf * 0.55), C.blue, kb * 0.6)
        out.p.push(...p)
        out.n.push(...n)
        out.c.push(...c.map((v) => clamp(v)))
      }
      out.i.push(place[i])
    }
    statue.bags[name] = out
  }
}

/** Light of the scene, plus strokes of the brush and an edge that catches the sky. */
function painted(name, options, rim, stroke) {
  const material = new THREE.MeshStandardMaterial({ name, vertexColors: true, ...options })
  material.onBeforeCompile = (shader) => {
    shader.uniforms.rim = { value: new THREE.Color(rim) }
    shader.uniforms.stroke = { value: stroke }
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vRest;')
      .replace('#include <begin_vertex>', '#include <begin_vertex>\nvRest = position;')
    shader.fragmentShader = shader.fragmentShader
      .replace('#include <common>', `#include <common>
        varying vec3 vRest;
        uniform vec3 rim;
        uniform float stroke;
        float dab(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
        float brush(vec3 p) {
          vec3 i = floor(p), f = fract(p);
          f = f * f * (3.0 - 2.0 * f);
          vec2 e = vec2(0.0, 1.0);
          return mix(
            mix(mix(dab(i), dab(i + e.yxx), f.x), mix(dab(i + e.xyx), dab(i + e.yyx), f.x), f.y),
            mix(mix(dab(i + e.xxy), dab(i + e.yxy), f.x), mix(dab(i + e.xyy), dab(i + e.yyy), f.x), f.y), f.z);
        }`)
      .replace('#include <color_fragment>', `#include <color_fragment>
        vec3 slant = vec3(vRest.x + vRest.y * 0.45, vRest.y - vRest.x * 0.3, vRest.z + vRest.y * 0.3);
        float mark = brush(slant * vec3(150.0, 38.0, 150.0)) * 0.6 + brush(slant * vec3(330.0, 90.0, 330.0)) * 0.4 - 0.5;
        diffuseColor.rgb *= 1.0 + mark * stroke;`)
      .replace('#include <opaque_fragment>', `
        float graze = pow(1.0 - saturate(dot(normal, normalize(vViewPosition))), 3.2);
        outgoingLight += rim * graze * (0.25 + diffuseColor.rgb) * (0.6 + mark);
        #include <opaque_fragment>`)
  }
  material.customProgramCacheKey = () => 'adventurer-painted'
  return material
}

const MATERIALS = {
  skin: () => painted('skin', { roughness: 0.62 }, 0x6a3a34, 0.1),
  eye: () => new THREE.MeshStandardMaterial({ name: 'eye', vertexColors: true, roughness: 0.18 }),
  hair: () => painted('hair', { roughness: 0.55, side: THREE.DoubleSide }, 0x7a4426, 0.35),
  cloth: () => painted('cloth', { roughness: 0.92 }, 0x4a4468, 0.34),
  leather: () => painted('leather', { roughness: 0.7 }, 0x57402f, 0.38),
  metal: () => painted('metal', { roughness: 0.4, metalness: 0.28 }, 0x8088a8, 0.3),
  glow: () => new THREE.MeshBasicMaterial({ name: 'glow', vertexColors: true, toneMapped: false }),
  flame: () => new THREE.MeshBasicMaterial({
    name: 'flame', vertexColors: true, toneMapped: false, transparent: true, depthWrite: false, blending: THREE.AdditiveBlending, side: THREE.DoubleSide,
  }),
  halo: () => new THREE.ShaderMaterial({
    name: 'halo', transparent: true, depthWrite: false, blending: THREE.AdditiveBlending,
    uniforms: { tint: { value: new THREE.Color(0xff6a14) } },
    vertexShader: `
      varying vec3 vN;
      varying vec3 vV;
      void main() {
        vec4 seen = modelViewMatrix * vec4(position, 1.0);
        vN = normalMatrix * normal;
        vV = -seen.xyz;
        gl_Position = projectionMatrix * seen;
      }`,
    fragmentShader: `
      uniform vec3 tint;
      varying vec3 vN;
      varying vec3 vV;
      void main() {
        float k = pow(max(dot(normalize(vN), normalize(vV)), 0.0), 2.6);
        gl_FragColor = vec4(tint * k * 0.34, 1.0);
        #include <colorspace_fragment>
      }`,
  }),
}

// ---------------------------------------------------------------- the adventurer

export function adventurer() {
  const statue = new Statue()
  head(statue)
  scarf(statue)
  trunk(statue)
  legs(statue)
  for (const side of [RIGHT, LEFT]) {
    arm(statue, side)
    pauldron(statue, side)
  }

  // The right hand closes on the hilt, the left on itself.
  const reach = across(sub(RIGHT.wrist, RIGHT.elbow), BLADE)
  const palm = cross(BLADE, reach)
  const right = { o: RIGHT.wrist, x: mul(palm, palm[0] < 0 ? -1 : 1), y: reach, z: BLADE }
  fist(statue, right, 1)
  const ahead = unit(sub(LEFT.wrist, LEFT.elbow))
  const thumb = across([-0.35, 1, 0.3], ahead)
  const inward = cross(ahead, thumb)
  fist(statue, { o: LEFT.wrist, x: mul(inward, inward[0] > 0 ? -1 : 1), y: ahead, z: thumb }, 0.86)

  // Turned a little, so that its flat side is seen from the front and from above.
  const edge = across(add(mul(reach, -1), right.x, -0.55), BLADE)
  const hilt = { o: outside(right, [0.034, 0.062, 0]), x: cross(edge, BLADE), y: edge, z: BLADE }
  sword(statue, hilt)

  const orb = add(RIGHT.shoulder, unit([-0.72, 0.36, 0.6]), 0.14)
  finish(statue, [outside(hilt, [0, 0, 0.12]), outside(hilt, [0, 0, 1.03])], orb)

  // Exactly on the ground and exactly as tall as said.
  let [low, high] = [Infinity, -Infinity]
  for (const name of Object.keys(EDGE)) {
    const { p } = statue.bags[name]
    for (let i = 1; i < p.length; i += 3) {
      low = Math.min(low, p[i])
      high = Math.max(high, p[i])
    }
  }
  const scale = HEIGHT / (high - low)

  const group = new THREE.Group()
  group.name = 'adventurer'
  for (const [name, { p, n, c, i }] of Object.entries(statue.bags)) {
    const geometry = new THREE.BufferGeometry()
    geometry.setAttribute('position', new THREE.Float32BufferAttribute(p, 3))
    geometry.setAttribute('normal', new THREE.Float32BufferAttribute(n, 3))
    geometry.setAttribute('color', new THREE.Float32BufferAttribute(c, 3))
    geometry.setIndex(i)
    geometry.translate(0, -low, 0).scale(scale, scale, scale)
    const mesh = new THREE.Mesh(geometry, MATERIALS[name]())
    mesh.name = name
    const isLight = name === 'flame' || name === 'halo'
    mesh.castShadow = !isLight
    mesh.receiveShadow = !isLight && name !== 'glow'
    if (isLight) mesh.renderOrder = name === 'halo' ? 1 : 2
    group.add(mesh)
  }
  return group
}
