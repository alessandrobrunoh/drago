/**
 * The tools to sculpt a model with code. A shape is a distance field, `(x, y, z) => metres
 * from its surface`; `Statue.sculpt` turns it into a mesh. Hair and straps are lofted.
 * `finish` paints cavities, worn edges, sun and shade in the vertex colours.
 *
 * +Z is forward, +Y up, metres.
 */
import * as THREE from 'three'

/** How much coarser than written the big pieces are: more is lighter. */
const COARSE = 1.32

// ---------------------------------------------------------------- numbers and vectors

export const clamp = (v, a = 0, b = 1) => (v < a ? a : v > b ? b : v)
export const smooth = (a, b, v) => {
  const t = clamp((v - a) / (b - a))
  return t * t * (3 - 2 * t)
}
export const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
export const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
export const mul = (a, k) => [a[0] * k, a[1] * k, a[2] * k]
export const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
export const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
export const size = (a) => Math.sqrt(dot(a, a))
export const unit = (a) => mul(a, 1 / (size(a) || 1))
export const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
/** What is left of `a` once its part along the unit vector `n` is gone. */
export const across = (a, n) => unit(add(a, n, -dot(a, n)))

export const hash = (x, y, z) => {
  const s = Math.sin(x * 127.1 + y * 311.7 + z * 74.7) * 43758.5453
  return s - Math.floor(s)
}
export const noise = (x, y, z) => {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  const [u, v, w] = [smooth(0, 1, x - i), smooth(0, 1, y - j), smooth(0, 1, z - k)]
  const row = (b, c) => hash(i, j + b, k + c) * (1 - u) + hash(i + 1, j + b, k + c) * u
  return (row(0, 0) * (1 - v) + row(1, 0) * v) * (1 - w) + (row(0, 1) * (1 - v) + row(1, 1) * v) * w
}

export function dice(seed) {
  let s = seed
  return (a = 0, b = 1) => {
    s = (s * 1664525 + 1013904223) % 4294967296
    return a + (b - a) * (s / 4294967296)
  }
}

// ---------------------------------------------------------------- colours, linear

export const hex = (value) => new THREE.Color(value).toArray()
export const C = {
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

export const seg = (a, b, ra, rb = ra) => {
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

export const egg = ([cx, cy, cz], [rx, ry, rz]) => {
  const least = Math.min(rx, ry, rz)
  return (x, y, z) => {
    x = (x - cx) / rx; y = (y - cy) / ry; z = (z - cz) / rz
    const k = Math.sqrt(x * x + y * y + z * z)
    if (k < 0.05) return -least
    const g = Math.sqrt((x * x) / (rx * rx) + (y * y) / (ry * ry) + (z * z) / (rz * rz))
    return (k * (k - 1)) / g
  }
}

export const box = ([cx, cy, cz], [hx, hy, hz], round) => (x, y, z) => {
  x = Math.abs(x - cx) - hx + round; y = Math.abs(y - cy) - hy + round; z = Math.abs(z - cz) - hz + round
  const [a, b, c] = [Math.max(x, 0), Math.max(y, 0), Math.max(z, 0)]
  return Math.sqrt(a * a + b * b + c * c) + Math.min(Math.max(x, y, z), 0) - round
}

/** A ring around the axis z. */
export const ring = (radius, thick) => (x, y, z) => {
  const r = Math.sqrt(x * x + y * y) - radius
  return Math.sqrt(r * r + z * z) - thick
}

export const melt = (a, b, k) => {
  const h = Math.max(k - Math.abs(a - b), 0) / k
  return Math.min(a, b) - h * h * k * 0.25
}
export const blend = (k, ...fields) => (x, y, z) => {
  let d = fields[0](x, y, z)
  for (let i = 1; i < fields.length; i++) d = melt(d, fields[i](x, y, z), k)
  return d
}
export const carve = (k, from, ...holes) => (x, y, z) => {
  let d = from(x, y, z)
  for (const hole of holes) d = -melt(-d, hole(x, y, z), k)
  return d
}

export const WORLD = { o: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }
/** A place that looks along `z`, with `up` as near as it can be to its y. */
export function place(o, z, up = [0, 1, 0]) {
  z = unit(z)
  const y = across(up, z)
  return { o, x: cross(y, z), y, z }
}
export const inside = (at, p) => {
  const d = sub(p, at.o)
  return [dot(d, at.x), dot(d, at.y), dot(d, at.z)]
}
export const outside = (at, [x, y, z]) => add(add(add(at.o, at.x, x), at.y, y), at.z, z)
export const turned = (at, [x, y, z]) => add(add(mul(at.x, x), at.y, y), at.z, z)
export const within = ({ o, x: a, y: b, z: c }, field) => (x, y, z) => {
  x -= o[0]; y -= o[1]; z -= o[2]
  return field(x * a[0] + y * a[1] + z * a[2], x * b[0] + y * b[1] + z * b[2], x * c[0] + y * c[1] + z * c[2])
}

/** Something worn on `body`: where `region` is negative, `off` thick, with a raised hem. */
export const worn = (body, region, off, hem = 0, high = 0.0035) => (x, y, z) => {
  const r = region(x, y, z)
  if (r > 0.06) return r
  const b = body(x, y, z)
  const rise = hem ? smooth(-hem - 0.004, -hem + 0.003, r) * high : 0
  return Math.max(-melt(rise + off - b, -r, 0.011), -b - 0.012)
}
export const belt = (o, axis, half) => {
  const n = unit(axis)
  return (x, y, z) => Math.abs((x - o[0]) * n[0] + (y - o[1]) * n[1] + (z - o[2]) * n[2]) - half
}

export const slope = (field, [x, y, z], e = 0.002) => unit([
  field(x + e, y, z) - field(x - e, y, z),
  field(x, y + e, z) - field(x, y - e, z),
  field(x, y, z + e) - field(x, y, z - e),
])
/** The place on a surface nearest to `p`, that looks away from it. */
export function onto(field, p, up, off = 0) {
  for (let i = 0; i < 8; i++) p = add(p, slope(field, p), (off - field(...p)) * 0.85)
  return place(p, slope(field, p), up)
}

// ---------------------------------------------------------------- meshes

export class Statue {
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
export function way(points, n) {
  const curve = new THREE.CatmullRomCurve3(points.map((p) => new THREE.Vector3(...p)), false, 'centripetal')
  return Array.from({ length: n + 1 }, (_, i) => ({
    u: i / n, p: curve.getPoint(i / n).toArray(), t: curve.getTangent(i / n).toArray(),
  }))
}

/** A lock of hair or of fire: wide in the middle, with a ridge, sharp at its end. */
export function lock(statue, name, points, out, wide, color, { rows = 7, flat = 0.42, root = 0.55 } = {}) {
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

export const worked = (base, dark, light, scale = 26) => ([x, y, z]) => {
  const v = noise(x * scale, y * scale * 0.55, z * scale) * 0.65 + noise(x * scale * 3, y * scale * 2, z * scale * 3) * 0.35
  return v < 0.5 ? mix(dark, base, smooth(0.12, 0.5, v)) : mix(base, light, smooth(0.5, 0.95, v) * 0.6)
}
export const paints = {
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
export const hemmed = (body, hem, region, wide) => (p, n) => {
  const r = region(...p)
  const plain = mix(body(p, n), C.black, 0.6 * smooth(-wide - 0.008, -wide - 0.002, r))
  return mix(plain, hem(p, n), smooth(-wide - 0.002, -wide + 0.002, r))
}

export const uniform = (low, high, step) => low.map((v, i) => [v, step, high[i]])
export const around = (points, by, step) => uniform(
  [0, 1, 2].map((i) => Math.min(...points.map((p) => p[i])) - by),
  [0, 1, 2].map((i) => Math.max(...points.map((p) => p[i])) + by), step)

/** Creases of cloth along `t`: slanted, deep here and gone there. */
export const crease = (x, y, z, t) => {
  const deep = smooth(0.25, 0.72, noise(x * 11 + 3, y * 8, z * 11))
  const wave = Math.sin(t * 74 + 3.4 * Math.sin(x * 17 + z * 13) + 2.6 * Math.sin(y * 21 - x * 9))
  return deep * (1 - 2 * Math.abs(wave) ** 1.5) * 0.9
}

// ---------------------------------------------------------------- the light of the painting

const EDGE = { metal: [0.75, C.white], leather: [0.4, C.tan], cloth: [0.16, C.steel], skin: [0, C.white], stone: [0.3, C.tan], wood: [0.3, C.tan], team: [0.2, C.white], hair: [0.1, C.hairLight], eye: [0, C.white] }

/** Drops what nobody can see, then paints cavities, worn edges, sun and shade. */
export function finish(statue) {
  const sun = unit([-0.45, 0.8, 0.5])
  const [cold, warm] = [[0.6, 0.55, 0.82], [1.16, 1.06, 0.93]]
  for (const [name, bag] of Object.entries(statue.bags)) {
    // It has its own light.
    if (name === 'glow') continue
    const [worn, light] = EDGE[name] ?? [0.1, C.white]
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
  material.customProgramCacheKey = () => 'sculpted'
  return material
}

const MATERIALS = {
  skin: () => painted('skin', { roughness: 0.62 }, 0x6a3a34, 0.1),
  eye: () => new THREE.MeshStandardMaterial({ name: 'eye', vertexColors: true, roughness: 0.18 }),
  hair: () => painted('hair', { roughness: 0.55, side: THREE.DoubleSide }, 0x7a4426, 0.35),
  cloth: () => painted('cloth', { roughness: 0.92 }, 0x4a4468, 0.34),
  leather: () => painted('leather', { roughness: 0.7 }, 0x57402f, 0.38),
  metal: () => painted('metal', { roughness: 0.4, metalness: 0.28 }, 0x8088a8, 0.3),
  // In the game it takes the colour of the side.
  team: () => painted('team', { roughness: 0.92, color: 0x3a7ed6 }, 0x4a4468, 0.34),
  glow: () => new THREE.MeshBasicMaterial({ name: 'glow', vertexColors: true }),
}

/** The lists of a bag (points, normals, colours, corners) as a geometry. */
export function shape({ p, n, c, i }) {
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(p, 3))
  geometry.setAttribute('normal', new THREE.Float32BufferAttribute(n, 3))
  geometry.setAttribute('color', new THREE.Float32BufferAttribute(c, 3))
  geometry.setIndex(i)
  return geometry
}

/** The finished statue: one mesh for each matter, `height` tall, with its feet on the ground. */
export function cast(statue, name, height) {
  const lists = Object.entries(statue.bags)
  let [low, high] = [Infinity, -Infinity]
  for (const [, { p }] of lists) for (let i = 1; i < p.length; i += 3) {
    low = Math.min(low, p[i])
    high = Math.max(high, p[i])
  }
  const scale = height / (high - low)
  const group = new THREE.Group()
  group.name = name
  for (const [matter, bag] of lists) {
    const geometry = shape(bag).translate(0, -low, 0).scale(scale, scale, scale)
    const mesh = new THREE.Mesh(geometry, (MATERIALS[matter] ?? MATERIALS.cloth)())
    mesh.name = matter
    mesh.castShadow = mesh.receiveShadow = true
    group.add(mesh)
  }
  return group
}
