/**
 * What the animals are sculpted with. `Flesh` melts bones, muscles and locks of hair in one
 * field; `Carving` keeps the pieces of a statue apart by the bones that they follow.
 *
 * All that is added is on both sides of the body, unless it is `alone`.
 */
import * as THREE from 'three'
import { Statue, across, add, clamp, cross, melt, mix, mul, noise, onto, outside, shape, smooth, sub, unit, way } from '../sculpt.js'

/** Side of the cells of space that remember which pieces are near. */
const CELL = 0.11

/** The distance from a chain of `[x, y, z, r]`; with `flat` it is thinner along `out`, as a lock of hair. */
function chain(dots, out, flat) {
  const pieces = dots.slice(1).map((b, i) => {
    const a = dots[i]
    const u = sub(b, a)
    return { a, u, square: u[0] ** 2 + u[1] ** 2 + u[2] ** 2 || 1, r: a[3], grow: b[3] - a[3], n: out && across(out, unit(u)) }
  })
  const more = out ? 1 / flat ** 2 - 1 : 0
  const calm = out ? 0.5 + flat / 2 : 1
  let along = 0
  const far = (x, y, z) => {
    let best = Infinity
    for (let i = 0; i < pieces.length; i++) {
      const { a, u, square, r, grow, n } = pieces[i]
      const [px, py, pz] = [x - a[0], y - a[1], z - a[2]]
      const t = clamp((px * u[0] + py * u[1] + pz * u[2]) / square)
      const [vx, vy, vz] = [px - u[0] * t, py - u[1] * t, pz - u[2] * t]
      let d = vx * vx + vy * vy + vz * vz
      if (n) d += (vx * n[0] + vy * n[1] + vz * n[2]) ** 2 * more
      d = Math.sqrt(d) * calm - (r + grow * t) * calm
      if (d < best) {
        best = d
        along = (i + t) / pieces.length
      }
    }
    return best
  }
  /** From 0 at the root to 1 at the tip. */
  far.along = (x, y, z) => (far(x, y, z), along)
  return far
}

/** An egg turned by `turn`, degrees around x, y and z. */
function oval([cx, cy, cz], [rx, ry, rz], turn = [0, 0, 0]) {
  const e = new THREE.Matrix4().makeRotationFromEuler(new THREE.Euler(...turn.map((v) => (v * Math.PI) / 180))).elements
  const least = Math.min(rx, ry, rz)
  return (x, y, z) => {
    x -= cx; y -= cy; z -= cz
    const a = (x * e[0] + y * e[1] + z * e[2]) / rx
    const b = (x * e[4] + y * e[5] + z * e[6]) / ry
    const c = (x * e[8] + y * e[9] + z * e[10]) / rz
    const k = Math.sqrt(a * a + b * b + c * c)
    if (k < 0.05) return -least
    return (k * (k - 1)) / Math.sqrt((a / rx) ** 2 + (b / ry) ** 2 + (c / rz) ** 2)
  }
}

/** Where a point goes when what is around `at` is made `by` times larger. */
export const grown = (by, at) => (p) => mix(at, p, by)

export class Flesh {
  /** `soft` is how much a piece melts in the others, if it does not say. */
  constructor(soft = 0.06) {
    this.soft = soft
    this.parts = []
    this.cuts = []
    this.cells = new Map()
    this.field = (x, y, z) => this.far(x, y, z)
  }

  /** All that `draw` adds is `by` times larger, around `at`. */
  larger(by, at, draw) {
    this.size = [by, at]
    draw()
    this.size = undefined
    return this
  }

  grown(dots) {
    if (!this.size) return dots
    const [by, at] = this.size
    return dots.map(([x, y, z, r]) => [...grown(by, at)([x, y, z]), r * by])
  }

  put(far, { k = this.soft, alone = false, tag, seed = 0 } = {}) {
    this.parts.push({ far, k, alone, tag, seed })
    this.cells.clear()
    return this
  }

  oval(at, radii, turn) {
    return this.size ? oval(grown(...this.size)(at), mul(radii, this.size[0]), turn) : oval(at, radii, turn)
  }

  limb(dots, options) {
    return this.put(chain(this.grown(dots)), options)
  }

  egg(at, radii, options = {}) {
    return this.put(this.oval(at, radii, options.turn), options)
  }

  /** A lock of hair, a scale, a strap of muscle: flat, and its flat side looks at `out`. */
  lock(dots, out, options = {}) {
    return this.put(chain(this.grown(dots), out, options.flat ?? 0.5), options)
  }

  /** A groove. */
  cut(dots, { k = 0.02, alone = false } = {}) {
    this.cuts.push({ far: chain(this.grown(dots)), k, alone })
    this.cells.clear()
    return this
  }

  /** A groove traced on the surface, through points that need not be on it. */
  furrow(dots, options) {
    return this.cut(dots.map(([x, y, z, r]) => [...onto(this.field, [x, y, z], [0, 1, 0], r * 0.3).o, r]), options)
  }

  hole(at, radii, { k = 0.02, alone = false, turn } = {}) {
    this.cuts.push({ far: this.oval(at, radii, turn), k, alone })
    this.cells.clear()
    return this
  }

  near(x, y, z) {
    const [i, j, l] = [Math.floor(x / CELL), Math.floor(y / CELL), Math.floor(z / CELL)]
    const key = (i + 64) * 16384 + (j + 64) * 128 + l + 64
    let cell = this.cells.get(key)
    if (!cell) {
      const middle = [(i + 0.5) * CELL, (j + 0.5) * CELL, (l + 0.5) * CELL]
      const ask = ({ far, alone }) => far(alone ? middle[0] : Math.abs(middle[0]), middle[1], middle[2])
      const all = this.parts.map(ask)
      const least = Math.min(...all) + CELL * 1.75
      cell = {
        parts: this.parts.filter((part, n) => all[n] < least + part.k),
        cuts: this.cuts.filter((cut) => ask(cut) < CELL * 0.9 + cut.k),
      }
      this.cells.set(key, cell)
    }
    return cell
  }

  far(x, y, z) {
    const { parts, cuts } = this.near(x, y, z)
    const side = Math.abs(x)
    let d = 9
    for (let i = 0; i < parts.length; i++) {
      const { far, k, alone } = parts[i]
      d = melt(d, far(alone ? x : side, y, z), k)
    }
    for (let i = 0; i < cuts.length; i++) {
      const { far, k, alone } = cuts[i]
      d = -melt(-d, far(alone ? x : side, y, z), k)
    }
    return d
  }

  /** The piece that makes the surface at a point: its tag, its seed and how far from its root. */
  owner([x, y, z]) {
    let [best, found] = [Infinity, undefined]
    for (const part of this.near(x, y, z).parts) {
      const d = part.far(part.alone ? x : Math.abs(x), y, z)
      if (d < best) [best, found] = [d, part]
    }
    return { tag: found?.tag, seed: found?.seed ?? 0, along: found?.far.along?.(found.alone ? x : Math.abs(x), y, z) ?? 0 }
  }

  /**
   * A lock that starts at `from` and lies on `skin` along `flow`, `long` and `wide`. Its tip is
   * `lift` above, and `fall` turns it down while it goes.
   */
  lay(skin, from, flow, long, wide, { lift = 0.03, sink = 0.35, flat = 0.5, tip = 0.12, fall = 0, ...options } = {}) {
    const steps = 3
    let at = onto(skin, from, [0, 1, 0])
    const out = at.z
    let going = across(flow, at.z)
    const dots = [[...add(at.o, at.z, -wide * flat * sink), wide * 0.72]]
    for (let i = 1; i <= steps; i++) {
      const t = i / steps
      going = unit(add(across(going, at.z), [0, -1, 0], fall))
      at = onto(skin, add(at.o, going, long / steps), [0, 1, 0])
      const up = lift * t * t + wide * flat * (0.15 - sink * (1 - t))
      dots.push([...add(at.o, at.z, up), wide * (i === steps ? tip : [0, 1, 0.78][i])])
    }
    return this.lock(dots, unit(add(out, at.z)), { flat, ...options })
  }
}

/**
 * A field remembered at the corners of a grid, and guessed between them. A mesh asks its
 * field forty times for each point, and the paint as much again: the true one answers few times.
 */
function remembered(field, grid) {
  const low = grid.map((list) => list[0])
  const step = Math.min(...grid.flatMap((list) => list.filter((_, i) => i % 2)))
  const count = grid.map((list, i) => Math.ceil((list.at(-1) - low[i]) / step) + 1)
  const [nx, ny, nz] = count
  const high = low.map((v, i) => v + (count[i] - 1) * step)
  const known = new Float32Array(nx * ny * nz).fill(NaN)
  const corner = (i, j, k) => {
    const at = i + nx * (j + ny * k)
    const v = known[at]
    return v === v ? v : (known[at] = field(low[0] + i * step, low[1] + j * step, low[2] + k * step))
  }
  return (x, y, z) => {
    const [cx, cy, cz] = [clamp(x, low[0], high[0]), clamp(y, low[1], high[1]), clamp(z, low[2], high[2])]
    const off = x === cx && y === cy && z === cz ? 0 : Math.sqrt((x - cx) ** 2 + (y - cy) ** 2 + (z - cz) ** 2)
    const [u, v, w] = [(cx - low[0]) / step, (cy - low[1]) / step, (cz - low[2]) / step]
    const [i, j, k] = [Math.min(Math.floor(u), nx - 2), Math.min(Math.floor(v), ny - 2), Math.min(Math.floor(w), nz - 2)]
    const [a, b, c] = [u - i, v - j, w - k]
    const row = (j, k) => corner(i, j, k) * (1 - a) + corner(i + 1, j, k) * a
    return (row(j, k) * (1 - b) + row(j + 1, k) * b) * (1 - c) + (row(j, k + 1) * (1 - b) + row(j + 1, k + 1) * b) * c + off
  }
}

class Piece extends Statue {
  sculpt(name, field, grid, paint, at) {
    super.sculpt(name, remembered(field, grid), grid, paint, at)
  }
}

/** Pieces that follow different bones; each hides what is under it, whatever it follows. */
export class Carving {
  solids = []
  pieces = []

  /** `triangles` are those that it keeps in the game. `on` are its bones; if nothing is said, any of them. */
  piece(triangles, on) {
    const statue = new Piece()
    statue.solids = this.solids
    this.pieces.push({ triangles, on, statue })
    return statue
  }

  /** A group for each piece, with a mesh for each matter, called as it. `finish` paints a statue. */
  group(name, finish) {
    const group = new THREE.Group()
    group.name = name
    for (const { triangles, on, statue } of this.pieces) {
      finish(statue)
      const piece = new THREE.Group()
      piece.userData = { triangles, on }
      for (const [matter, bag] of Object.entries(statue.bags)) {
        if (!bag.i.length) continue
        const mesh = new THREE.Mesh(shape(bag), new THREE.MeshStandardMaterial({ name: matter, vertexColors: true }))
        mesh.name = matter
        piece.add(mesh)
      }
      group.add(piece)
    }
    return group
  }
}

/** Broad strokes of three colours; `along` is how they are stretched. */
export const coat = (base, dark, light, along = [9, 5, 6]) => ([x, y, z]) => {
  const v = noise(x * along[0] + 7, y * along[1], z * along[2]) * 0.7 + noise(x * 31, y * 17, z * 23) * 0.3
  return v < 0.5 ? mix(dark, base, smooth(0.15, 0.5, v)) : mix(base, light, smooth(0.5, 0.88, v) * 0.7)
}

/** A flat band that lies on a field, through points that need not be on it. */
export function strap(statue, name, field, points, wide, thick, paint, { rows = 14, off = 0, ends = 1 } = {}) {
  const rings = way(points, rows).map(({ u, p, t }) => {
    const { o, z } = onto(field, p, [0, 1, 0], off)
    const side = unit(cross(z, t))
    const w = wide * (u === 0 || u === 1 ? ends : 1)
    return [[-1, -0.6], [-0.84, 1], [0.84, 1], [1, -0.6]].map(([a, b]) => add(add(o, side, a * w), z, b * thick))
  })
  statue.loft(name, rings, (u, v, p) => paint(p, [0, 1, 0]))
}

/** A square ring with its tongue. */
export function buckle(statue, at, wide, tall, thick, paint) {
  const corners = [[1, 0.6], [0.6, 1], [-0.6, 1], [-1, 0.6], [-1, -0.6], [-0.6, -1], [0.6, -1], [1, -0.6], [1, 0.6]]
  statue.loft('metal', corners.map(([a, b]) => {
    const [o, way] = [[a * wide, b * tall], unit([a * wide, b * tall, 0])]
    return [[-1, 0], [0, 1.2], [1, 0], [0, -1]].map(([c, d]) => outside(at, [o[0] + way[0] * c * thick, o[1] + way[1] * c * thick, d * thick]))
  }), (u, v, p) => paint(p))
  statue.loft('metal', [-1, 1.05].map((a) => [[1, 0], [0, 1], [-1, 0], [0, -1]].map(([c, d]) =>
    outside(at, [a * wide, c * thick * 0.6, thick * (0.8 + d * 0.6)]))), (u, v, p) => paint(p))
}
