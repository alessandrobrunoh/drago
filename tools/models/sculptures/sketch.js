/**
 * A statue made fast, for who is as tall as a finger on the screen and made of many pieces.
 * Cells are larger than those written in the grids, and a field is asked only once for each
 * corner near its surface: all the rest (points, normals, shade) is guessed from there.
 */
import { Statue, WORLD, clamp, outside, turned } from '../sculpt.js'

/** How much larger a cell is made: a small one was written so because something is thin there. */
const larger = (step, rough) => step * rough * clamp(step / 0.0074, 0.68, 1)

/** The lines of a grid on one axis, and in which of its cells a place is. The net makes no faces in the first cell: a free one is added at each end. */
function axis(list, rough) {
  const at = [list[0] - larger(list[1], rough), list[0]]
  for (let i = 1; i < list.length; i += 2) {
    const from = at.at(-1)
    const n = Math.max(1, Math.round((list[i + 1] - from) / larger(list[i], rough)))
    for (let j = 1; j <= n; j++) at.push(from + ((list[i + 1] - from) * j) / n)
  }
  at.push(at.at(-1) + larger(list.at(-2), rough))
  const [low, high, last] = [at[0], at.at(-1), at.length - 2]
  const table = new Uint16Array(257)
  for (let i = 0, k = 0; i <= 256; i++) {
    while (k < last && at[k + 1] <= low + ((high - low) * i) / 256) k++
    table[i] = k
  }
  const per = 256 / (high - low)
  const lines = Float64Array.from(at)
  const cell = (v) => {
    let k = table[((v - low) * per) | 0]
    while (k < last && lines[k + 1] < v) k++
    return k
  }
  return { at: lines, low, high, cell, count: at.length }
}

/** The field known at the corners of a grid; between them it is guessed. */
class Known {
  constructor(field, grid, rough) {
    const [X, Y, Z] = grid.map((list) => axis(list, rough))
    Object.assign(this, { X, Y, Z })
    const [nx, ny, nz] = [X.count, Y.count, Z.count]
    const value = (this.value = new Float32Array(nx * ny * nz))
    const B = 5
    for (let k = 0; k < nz; k += B) for (let j = 0; j < ny; j += B) for (let i = 0; i < nx; i += B) {
      const [I, J, K] = [Math.min(i + B, nx) - 1, Math.min(j + B, ny) - 1, Math.min(k + B, nz) - 1]
      const [dx, dy, dz] = [X.at[I] - X.at[i], Y.at[J] - Y.at[j], Z.at[K] - Z.at[k]]
      const reach = Math.sqrt(dx * dx + dy * dy + dz * dz) / 2
      const middle = field(X.at[i] + dx / 2, Y.at[j] + dy / 2, Z.at[k] + dz / 2)
      const far = Math.abs(middle) > reach * 1.35 + 0.016
      for (let c = k; c <= K; c++) for (let b = j; b <= J; b++) {
        let at = i + nx * (b + ny * c)
        for (let a = i; a <= I; a++) value[at++] = far ? middle : field(X.at[a], Y.at[b], Z.at[c])
      }
    }
  }

  ask = (x, y, z) => {
    const { X, Y, Z, value } = this
    const cx = x < X.low ? X.low : x > X.high ? X.high : x
    const cy = y < Y.low ? Y.low : y > Y.high ? Y.high : y
    const cz = z < Z.low ? Z.low : z > Z.high ? Z.high : z
    const off = x === cx && y === cy && z === cz ? 0 : Math.sqrt((x - cx) ** 2 + (y - cy) ** 2 + (z - cz) ** 2)
    const [i, j, k] = [X.cell(cx), Y.cell(cy), Z.cell(cz)]
    const u = (cx - X.at[i]) / (X.at[i + 1] - X.at[i])
    const v = (cy - Y.at[j]) / (Y.at[j + 1] - Y.at[j])
    const w = (cz - Z.at[k]) / (Z.at[k + 1] - Z.at[k])
    const up = X.count
    const deep = up * Y.count
    const at = i + up * j + deep * k
    const a = value[at] + (value[at + 1] - value[at]) * u
    const b = value[at + up] + (value[at + up + 1] - value[at + up]) * u
    const c = value[at + deep] + (value[at + deep + 1] - value[at + deep]) * u
    const d = value[at + deep + up] + (value[at + deep + up + 1] - value[at + deep + up]) * u
    const near = a + (b - a) * v
    return near + (c + (d - c) * v - near) * w + off
  }
}

/** The surface of a known field (surface nets): points, their normals, and faces. */
function net({ X, Y, Z, value, ask }) {
  const [nx, ny, nz] = [X.count, Y.count, Z.count]
  const deep = nx * ny
  const index = new Int32Array(value.length).fill(-1)
  const [points, cells, faces] = [[], [], []]
  const shift = [0, 1, nx, nx + 1, deep, deep + 1, deep + nx, deep + nx + 1]
  for (let k = 0; k < nz - 1; k++) for (let j = 0; j < ny - 1; j++) for (let i = 0; i < nx - 1; i++) {
    const at = i + nx * j + deep * k
    let mask = 0
    for (let c = 0; c < 8; c++) if (value[at + shift[c]] < 0) mask |= 1 << c
    if (mask === 0 || mask === 255) continue
    let [sx, sy, sz, n] = [0, 0, 0, 0]
    for (let c = 0; c < 8; c++) for (let way = 1; way < 8; way <<= 1) {
      if (c & way || ((mask >> c) & 1) === ((mask >> (c | way)) & 1)) continue
      const va = value[at + shift[c]]
      const t = va / (va - value[at + shift[c | way]])
      sx += (c & 1) + (way === 1 ? t : 0)
      sy += ((c >> 1) & 1) + (way === 2 ? t : 0)
      sz += (c >> 2) + (way === 4 ? t : 0)
      n++
    }
    const [dx, dy, dz] = [X.at[i + 1] - X.at[i], Y.at[j + 1] - Y.at[j], Z.at[k + 1] - Z.at[k]]
    index[at] = cells.length
    cells.push(Math.min(dx, dy, dz))
    points.push(X.at[i] + (dx * sx) / n, Y.at[j] + (dy * sy) / n, Z.at[k] + (dz * sz) / n)
  }
  const quad = (a, b, c, d) => {
    if (a >= 0 && b >= 0 && c >= 0 && d >= 0) faces.push(a, b, c, a, c, d)
  }
  for (let k = 1; k < nz - 1; k++) for (let j = 1; j < ny - 1; j++) for (let i = 1; i < nx - 1; i++) {
    const at = i + nx * j + deep * k
    const here = value[at] < 0
    if (here !== value[at + 1] < 0) quad(index[at], index[at - nx], index[at - nx - deep], index[at - deep])
    if (here !== value[at + nx] < 0) quad(index[at], index[at - 1], index[at - 1 - deep], index[at - deep])
    if (here !== value[at + deep] < 0) quad(index[at], index[at - 1], index[at - 1 - nx], index[at - nx])
  }

  const count = cells.length
  const p = Float64Array.from(points)
  const n = new Float64Array(count * 3)
  const slopes = (by) => {
    for (let i = 0; i < count; i++) {
      const [x, y, z, e] = [p[i * 3], p[i * 3 + 1], p[i * 3 + 2], cells[i] * by]
      const a = ask(x + e, y, z) - ask(x - e, y, z)
      const b = ask(x, y + e, z) - ask(x, y - e, z)
      const c = ask(x, y, z + e) - ask(x, y, z - e)
      const long = Math.sqrt(a * a + b * b + c * c) || 1
      n[i * 3] = a / long
      n[i * 3 + 1] = b / long
      n[i * 3 + 2] = c / long
    }
  }
  // The points spread evenly and go back on the surface, or the hems would have teeth.
  for (let round = 0; round < 2; round++) {
    const sums = new Float64Array(count * 3)
    const links = new Uint16Array(count)
    for (let f = 0; f < faces.length; f += 3) for (let e = 0; e < 3; e++) {
      const [a, b] = [faces[f + e], faces[f + ((e + 1) % 3)]]
      for (let k = 0; k < 3; k++) {
        sums[a * 3 + k] += p[b * 3 + k]
        sums[b * 3 + k] += p[a * 3 + k]
      }
      links[a]++
      links[b]++
    }
    for (let i = 0; i < count; i++) if (links[i]) for (let k = 0; k < 3; k++) p[i * 3 + k] += (sums[i * 3 + k] / links[i] - p[i * 3 + k]) * 0.5
    slopes(0.6)
    for (let i = 0; i < count; i++) {
      const by = clamp(-ask(p[i * 3], p[i * 3 + 1], p[i * 3 + 2]), -cells[i] * 0.5, cells[i] * 0.5)
      for (let k = 0; k < 3; k++) p[i * 3 + k] += n[i * 3 + k] * by
    }
  }
  slopes(0.8)
  return { count, p, n, faces }
}

const flat = ([x, y, z]) => [-x, y, z]

/** A statue in pieces, each with the bones it follows. */
export class Sketch extends Statue {
  pieces = []

  constructor(stance, rough = 2.4) {
    super()
    this.stance = stance
    this.rough = rough
    this.follow(['hips'])
  }

  /** All that is sculpted from here on, or by `make`, follows these bones. */
  follow(bones, make) {
    const { now } = this
    this.now = { bones, bags: {}, purse: this.purse, apart: this.apart, after: [] }
    this.pieces.push(this.now)
    if (!make) return
    make()
    if (now) this.follow(now.bones)
  }

  /** What `make` sculpts in some matters is made of others: `{ leather: 'metal' }`. */
  as(matters, make) {
    const { others } = this
    this.others = matters
    make()
    this.others = others
  }

  /** What `make` sculpts has cells `by` times as large: under 1 for what is looked at. */
  finer(by, make) {
    const { rough } = this
    this.rough = rough * by
    make()
    this.rough = rough
  }

  /** What `make` sculpts has its own triangles when the statue is made lighter: more for a face, that is looked at. */
  spend(triangles, make) {
    const { purse, now } = this
    this.purse = { triangles }
    this.follow(now.bones, make)
    this.purse = purse
    this.follow(now.bones)
  }

  /**
   * Cloth that hangs around the legs, and what is held: in the pose of the sculptor a limb can
   * go through it, but not when he stands. What `make` sculpts hides nothing of the others, nor
   * they of it. With `isRigid` the `shape` of the body does not bend it.
   */
  loose(make, { isRigid = false } = {}) {
    const { apart, now, solids } = this
    const first = solids.length
    this.apart = { isRigid }
    this.follow(now.bones, make)
    for (const solid of solids.slice(first)) solid.apart ??= this.apart
    this.apart = apart
    this.follow(now.bones)
  }

  /** The distance from the solids that a piece stands among. */
  nearFor({ apart }) {
    const among = { solids: this.solids.filter((solid) => solid.apart === apart) }
    return (p, reach) => super.near.call(among, p, reach)
  }

  /** Small things that nobody may take away: rivets, stitches. */
  keep(bones, make) {
    this.spend(Infinity, () => this.follow(bones, make))
  }

  bag(matter) {
    const name = this.others?.[matter] ?? matter
    return (this.now.bags[name] ??= { p: [], n: [], c: [], i: [] })
  }

  sculpt(name, field, grid, paint, at = WORLD) {
    const known = new Known(field, grid, this.rough)
    const { count, p, n, faces } = net(known)
    const bag = this.bag(name)
    const base = bag.p.length / 3
    for (let i = 0; i < count * 3; i += 3) {
      const [here, up] = [[p[i], p[i + 1], p[i + 2]], [n[i], n[i + 1], n[i + 2]]]
      bag.p.push(...outside(at, here))
      bag.n.push(...turned(at, up))
      bag.c.push(...paint(here, up))
    }
    for (let f = 0; f < faces.length; f += 3) {
      const [a, b, c] = [faces[f], faces[f + 1], faces[f + 2]]
      const right = facing(bag, base + a, base + b, base + c)
      bag.i.push(base + a, base + (right ? b : c), base + (right ? c : b))
    }
    this.solids.push({ at, field: known.ask, low: grid.map((g) => g[0]), high: grid.map((g) => g.at(-1)) })
  }

  /** Both sides at once: `make(1, 'L')` is the left one. */
  sides(make) {
    make(1, 'L')
    make(-1, 'R')
  }

  /** The place of a stick in a fist: z goes along it, to the thumb, y away from the wrist. */
  stick(side) {
    const { at, x, y, z } = this.stance.grip
    return side === 'L' ? { o: at, x, y, z } : { o: flat(at), x: flat(x), y: flat(y), z: flat(z) }
  }

  /** What a hand holds, sculpted at `stick(side)`. */
  held(side, make) {
    this.loose(() => this.follow([`hand.${side}`], () => make(this.stick(side))))
  }
}

/** Whether a face looks where its points do. */
function facing({ p, n }, a, b, c) {
  a *= 3; b *= 3; c *= 3
  const [ux, uy, uz] = [p[b] - p[a], p[b + 1] - p[a + 1], p[b + 2] - p[a + 2]]
  const [vx, vy, vz] = [p[c] - p[a], p[c + 1] - p[a + 1], p[c + 2] - p[a + 2]]
  const [x, y, z] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]
  return x * (n[a] + n[b] + n[c]) + y * (n[a + 1] + n[b + 1] + n[c + 1]) + z * (n[a + 2] + n[b + 2] + n[c + 2]) >= 0
}
