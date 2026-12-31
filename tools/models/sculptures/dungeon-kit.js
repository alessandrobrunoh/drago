/**
 * What the walls and the furniture of the three dungeons are sculpted with. It adds to
 * `../sculpt.js` shapes that know the room they take, so that many of them can be melted
 * together quickly, and a finish for things that stand still: walls are turned in every
 * direction, so their light comes from above and not from a side.
 *
 * A tile goes from -0.5 to 0.5, and what has a face looks along +Z: the game turns it to
 * one of the two sides that are seen.
 */
import * as THREE from 'three'
import { Statue, WORLD, add, box, clamp, cross, dot, egg, hex, melt, mix, mul, noise, outside, shape, smooth, sub, unit } from '../sculpt.js'

// ---------------------------------------------------------------- paint

/** From the darkest to the lightest. */
export const tones = (...colors) => colors.map(hex)
export const ramp = (colors, t) => {
  const at = clamp(t, 0, 0.9999) * (colors.length - 1)
  const i = Math.floor(at)
  return mix(colors[i], colors[i + 1], at - i)
}
/** Tones by the way a place looks, in strokes as long as `grain` says; `more` adds to them. */
export const paint = (colors, { base = 0.5, up = 0.2, rough = 0.5, grain = [9, 5, 9], more } = {}) => (p, n) =>
  ramp(colors, base + up * n[1] + rough * (noise(p[0] * grain[0] + 7, p[1] * grain[1] + 3, p[2] * grain[2] + 5) - 0.5) + (more ? more(p, n) : 0))
/** `other` where `field` is less than zero, with an edge as soft as `soft`. */
export const over = (first, field, other, soft = 0.012) => (p, n) => {
  const k = smooth(soft, -soft, field(...p))
  return k === 0 ? first(p, n) : k === 1 ? other(p, n) : mix(first(p, n), other(p, n), k)
}
/** Its own light: hot at `at`, dying `far` from there. */
export const shining = (colors, at, far, rough = 0.35) => (p) => {
  const d = sub(p, at)
  return ramp(colors, 1 - Math.sqrt(dot(d, d)) / far + rough * (noise(p[0] * 17, p[1] * 17, p[2] * 17) - 0.5))
}

// ---------------------------------------------------------------- shapes

const bounded = (field, low, high) => Object.assign(field, { low, high })
/** A field of any kind, with the room that it takes. */
export const region = bounded

export const lump = (at, r) => bounded(egg(at, r), sub(at, r), add(at, r))
export const brick = (at, half, round = 0.02) => bounded(box(at, half, round), sub(at, half), add(at, half))

/** A limb through some knots `[x, y, z, thick]`, bent smoothly. */
export function tube(knots, pieces = (knots.length - 1) * 4) {
  const curve = new THREE.CatmullRomCurve3(knots.map(([x, y, z]) => new THREE.Vector3(x, y, z)), false, 'centripetal')
  const last = knots.length - 1
  const dots = Array.from({ length: pieces + 1 }, (_, i) => {
    const t = i / pieces
    const k = Math.min(Math.floor(t * last), last - 1)
    const { x, y, z } = curve.getPoint(t)
    return [x, y, z, knots[k][3] + (knots[k + 1][3] - knots[k][3]) * smooth(0, 1, t * last - k)]
  })
  // Nine numbers for each piece, one after the other: this is asked millions of times.
  const list = Float64Array.from(dots.slice(1).flatMap((b, i) => {
    const a = dots[i]
    const u = sub(b, a)
    return [...a, ...u, b[3] - a[3], dot(u, u) || 1e-9]
  }))
  const least = (axis, way) => dots.reduce((v, p) => (way < 0 ? Math.min(v, p[axis] - p[3]) : Math.max(v, p[axis] + p[3])), way < 0 ? Infinity : -Infinity)
  return bounded((x, y, z) => {
    let d = Infinity
    for (let i = 0; i < list.length; i += 9) {
      const px = x - list[i]
      const py = y - list[i + 1]
      const pz = z - list[i + 2]
      const t = clamp((px * list[i + 4] + py * list[i + 5] + pz * list[i + 6]) / list[i + 8])
      const qx = px - list[i + 4] * t
      const qy = py - list[i + 5] * t
      const qz = pz - list[i + 6] * t
      const e = Math.sqrt(qx * qx + qy * qy + qz * qz) - list[i + 3] - list[i + 7] * t
      if (e < d) d = e
    }
    return d
  }, [0, 1, 2].map((i) => least(i, -1)), [0, 1, 2].map((i) => least(i, 1)))
}

/** The distance from a closed line of `[x, y]`, less than zero inside. */
function outline(points) {
  const sides = Float64Array.from(points.flatMap((a, i) => {
    const b = points[(i + 1) % points.length]
    const [ux, uy] = [b[0] - a[0], b[1] - a[1]]
    return [a[0], a[1], ux, uy, ux * ux + uy * uy || 1e-9]
  }))
  return (x, y) => {
    let d = Infinity
    let isIn = false
    for (let i = 0; i < sides.length; i += 5) {
      const ux = sides[i + 2]
      const uy = sides[i + 3]
      const px = x - sides[i]
      const py = y - sides[i + 1]
      const t = clamp((px * ux + py * uy) / sides[i + 4])
      const e = (px - ux * t) ** 2 + (py - uy * t) ** 2
      if (e < d) d = e
      if (py < 0 !== py < uy && px < (ux * py) / uy) isIn = !isIn
    }
    return isIn ? -Math.sqrt(d) : Math.sqrt(d)
  }
}
/** Turned on a lathe around y: `profile` is its side from the bottom, as `[radius, y]`. */
export function lathe(profile, round = 0.012, [cx, cz] = [0, 0]) {
  const [first, last] = [profile[0], profile.at(-1)]
  const line = outline([[-1, first[1]], ...profile, [-1, last[1]]])
  const r = Math.max(...profile.map(([x]) => x))
  const ys = profile.map(([, y]) => y)
  return bounded((x, y, z) => line(Math.sqrt((x - cx) ** 2 + (z - cz) ** 2), y) - round,
    [cx - r - round, Math.min(...ys) - round, cz - r - round], [cx + r + round, Math.max(...ys) + round, cz + r + round])
}
/** A drawing in x and y, `half` thick on each side of z. */
export function board(points, half, round = 0.012) {
  const line = outline(points)
  const xs = points.map(([x]) => x)
  const ys = points.map(([, y]) => y)
  return bounded((x, y, z) => {
    const [a, b] = [line(x, y) + round, Math.abs(z) - half + round]
    return Math.min(Math.max(a, b), 0) + Math.hypot(Math.max(a, 0), Math.max(b, 0)) - round
  }, [Math.min(...xs), Math.min(...ys), -half], [Math.max(...xs), Math.max(...ys), half])
}

const joined = (shapes) => [0, 1, 2].map((i) => [Math.min(...shapes.map(({ low }) => low[i])), Math.max(...shapes.map(({ high }) => high[i]))])
/** Many shapes in one, melted where they meet. Those too far to matter are not asked. */
export function fuse(k, ...shapes) {
  const room = joined(shapes)
  return bounded((x, y, z) => {
    let d = Infinity
    for (const one of shapes) {
      const { low, high } = one
      if (Math.max(low[0] - x, x - high[0], low[1] - y, y - high[1], low[2] - z, z - high[2]) > d + k) continue
      const e = one(x, y, z)
      d = d === Infinity ? e : k ? melt(d, e, k) : Math.min(d, e)
    }
    return d
  }, room.map(([v]) => v), room.map(([, v]) => v))
}
/** What is left of a shape without the others. */
export const without = (k, from, ...holes) => bounded((x, y, z) => {
  let d = from(x, y, z)
  for (const hole of holes) {
    const { low, high } = hole
    if (low && Math.max(low[0] - x, x - high[0], low[1] - y, y - high[1], low[2] - z, z - high[2]) > k - d) continue
    d = k ? -melt(-d, hole(x, y, z), k) : Math.max(d, -hole(x, y, z))
  }
  return d
}, from.low, from.high)
/** `by(x, y, z)` metres are added on the surface, never more than `most`. */
export const swollen = (from, most, by) => bounded((x, y, z) => {
  const d = from(x, y, z)
  return Math.abs(d) > most * 4 + 0.05 ? d : d - by(x, y, z)
}, from.low.map((v) => v - most), from.high.map((v) => v + most))
/** The same shape at a place made with `put`. */
export function moved(from, at) {
  const corners = [0, 1, 2, 3, 4, 5, 6, 7].map((c) => outside(at, [0, 1, 2].map((i) => ((c >> i) & 1 ? from.high : from.low)[i])))
  const { o, x: a, y: b, z: c } = at
  return bounded((x, y, z) => {
    x -= o[0]; y -= o[1]; z -= o[2]
    return from(x * a[0] + y * a[1] + z * a[2], x * b[0] + y * b[1] + z * b[2], x * c[0] + y * c[1] + z * c[2])
  }, [0, 1, 2].map((i) => Math.min(...corners.map((p) => p[i]))), [0, 1, 2].map((i) => Math.max(...corners.map((p) => p[i]))))
}
/** The same shape on the other side of x too. */
export const both = (from) => bounded((x, y, z) => from(Math.abs(x), y, z), [-from.high[0], from.low[1], from.low[2]], from.high)

/** A place, with its turns in degrees around x, y and z. */
export function put(at = [0, 0, 0], turn = [0, 0, 0]) {
  const euler = new THREE.Euler(...turn.map((v) => (v * Math.PI) / 180), 'YXZ')
  const [x, y, z] = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map((axis) => new THREE.Vector3(...axis).applyEuler(euler).toArray())
  return { o: at, x, y, z }
}
/** A place told from another one. */
export const from = (at, inner) => ({
  o: outside(at, inner.o),
  ...Object.fromEntries(['x', 'y', 'z'].map((axis) => [axis, sub(outside(at, inner[axis]), at.o)])),
})
/** `count` angles around y, in radians, with the way that each looks. */
export const ways = (count, first = 0) => Array.from({ length: count }, (_, i) => {
  const a = first + (i / count) * Math.PI * 2
  return { a, i, x: Math.cos(a), z: Math.sin(a) }
})

// ---------------------------------------------------------------- walls

/**
 * How far a place of a wall is from the joint of the nearest block, and which block it
 * is. Rows are `tall`, blocks `long`, and each row starts elsewhere.
 */
export function masonry(u, y, tall, long) {
  const row = Math.floor(y / tall)
  const shifted = u / long + (row % 2 ? 0.5 : 0) + 0.18 * Math.sin(row * 2.7)
  const column = Math.floor(shifted)
  const [a, b] = [(y / tall - row) * tall, (shifted - column) * long]
  const id = Math.abs(Math.sin(row * 12.9 + column * 78.2) * 437.5) % 1
  return { joint: Math.min(a, tall - a, b, long - b), id }
}
/** Blocks with worn edges, each a little more or less out than the others. */
export const blocks = ({ joint, id }, deep = 0.028) => 0.022 * id - deep + deep * smooth(0.004, 0.042, joint)

/**
 * Half of a wall between two posts, that are at x = 0 and x = 1. The next tile has the
 * same half turned around, so all that crosses x = 0.5 has to be the same there: a shape
 * made with `u` and `Math.abs(z)` is. It ends a little smaller, inside the other one.
 */
export const span = (from) => bounded((x, y, z) => from(x, y, z) + 0.22 * Math.max(0, x - 0.5), from.low, from.high)
export const HALF = [0.14, 0.56]
/** Along the wall from its middle, turned with the side. */
export const along = (x, z) => (z < 0 ? 0.5 - x : x - 0.5)

// ---------------------------------------------------------------- the work

const EDGES = { stone: [0.4, hex(0xd8c0a0)], bone: [0.35, hex(0xfff0cc)], metal: [0.4, hex(0xffc866)], gilt: [0.6, hex(0xffd274)], bronze: [0.4, hex(0xf0c078)], rust: [0.2, hex(0xb87850)], wood: [0.35, hex(0xc09a74)], plain: [0.18, hex(0xffd8b8)] }

export class Work {
  statue = new Statue()

  /** Sculpts a shape with triangles as large as `step`. What is under the ground is left out. */
  add(matter, form, step, color, { at = WORLD, x, deep = -0.03 } = {}) {
    const by = step * 1.6
    const grid = [0, 1, 2].map((i) => [form.low[i] - by, step / (step > 0.0055 * 1.32 ? 1.32 : 1), form.high[i] + by])
    if (x) [grid[0][0], grid[0][2]] = x
    if (at === WORLD) grid[1][0] = Math.max(grid[1][0], deep - step)
    this.statue.sculpt(matter, form, grid, color, at)
    return this
  }

  /**
   * A leaf, a wing, a flame, the end of a cloth: `spine` are its points, `out` where its
   * face looks. `wide(t)` is half its width; its sides rise by `cup(t)`; `ridge(t, u)`
   * moves its face. `color(t, u)`, with u from -1 to 1.
   */
  leaf(matter, spine, out, { wide, cup = () => 0, thick = 0.014, ridge = () => 0, rows = 8, across = 4 }, color) {
    const curve = new THREE.CatmullRomCurve3(spine.map((p) => new THREE.Vector3(...p)), false, 'centripetal')
    const us = Array.from({ length: across + 1 }, (_, i) => (i / across) * 2 - 1)
    const rings = Array.from({ length: rows + 1 }, (_, i) => {
      const t = i / rows
      const [p, go] = [curve.getPoint(t).toArray(), curve.getTangent(t).toArray()]
      const side = unit(cross(go, out))
      const up = cross(side, go)
      const at = (u, back) => {
        const high = cup(t) * u * u + ridge(t, u) - (back ? thick * (1 - 0.7 * u * u) : 0)
        return add(add(p, side, u * wide(t)), up, high)
      }
      return [...us.map((u) => at(u, false)), ...us.slice(1, -1).reverse().map((u) => at(u, true))]
    })
    const list = [...us, ...us.slice(1, -1).reverse()]
    this.statue.loft(matter, rings, (t, v) => color(t, list[Math.round(v * list.length) % list.length]))
    return this
  }

  /** A rope, a chain, a wire: cheaper than a field. `swell(t, angle)` changes its radius. */
  rope(matter, knots, color, { sides = 6, rows = (knots.length - 1) * 3, swell = () => 1 } = {}) {
    const curve = new THREE.CatmullRomCurve3(knots.map(([x, y, z]) => new THREE.Vector3(x, y, z)), false, 'centripetal')
    const last = knots.length - 1
    let up = [0.31, 0.9, 0.3]
    const rings = Array.from({ length: rows + 1 }, (_, i) => {
      const t = i / rows
      const k = Math.min(Math.floor(t * last), last - 1)
      const r = knots[k][3] + (knots[k + 1][3] - knots[k][3]) * smooth(0, 1, t * last - k)
      const [p, go] = [curve.getPoint(t).toArray(), curve.getTangent(t).toArray()]
      const side = unit(cross(up, go))
      up = cross(go, side)
      return Array.from({ length: sides }, (_, j) => {
        const a = (j / sides) * Math.PI * 2
        const far = r * swell(t, a)
        return add(add(p, side, Math.cos(a) * far), up, Math.sin(a) * far)
      })
    })
    this.statue.loft(matter, rings, (t, a, p) => color(p, [0, 0.4, 0], t))
    return this
  }

  /** Paints hollows, worn edges and what the ground hides, and gives the sculpture to the game. */
  done(name) {
    for (const [matter, bag] of Object.entries(this.statue.bags)) if (matter !== 'glow') this.age(matter, bag)
    const group = new THREE.Group()
    group.name = name
    for (const [matter, bag] of Object.entries(this.statue.bags)) {
      const material = new (matter === 'glow' ? THREE.MeshBasicMaterial : THREE.MeshStandardMaterial)({ vertexColors: true })
      const mesh = new THREE.Mesh(shape(bag), material)
      mesh.name = matter
      group.add(mesh)
    }
    return group
  }

  age(matter, bag) {
    const { statue } = this
    const [worn, light] = EDGES[matter] ?? EDGES.plain
    const count = bag.p.length / 3
    const at = (list, i) => [list[i * 3], list[i * 3 + 1], list[i * 3 + 2]]
    const [bend, links] = [new Float32Array(count), new Uint16Array(count)]
    for (let f = 0; f < bag.i.length; f += 3) for (let e = 0; e < 3; e++) {
      const [i, j] = [bag.i[f + e], bag.i[f + ((e + 1) % 3)]]
      const d = sub(at(bag.p, j), at(bag.p, i))
      const long = dot(d, d) + 1e-7
      bend[i] += dot(d, at(bag.n, i)) / long
      bend[j] -= dot(d, at(bag.n, j)) / long
      links[i]++
      links[j]++
    }
    const isHidden = new Uint8Array(count)
    for (let i = 0; i < count; i++) {
      const [p, n] = [at(bag.p, i), at(bag.n, i)]
      if (statue.near(p, 0.02) < -0.012) {
        isHidden[i] = 1
        continue
      }
      const curve = bend[i] / Math.max(links[i], 1)
      let c = mix(at(bag.c, i), light, worn * smooth(9, 30, -curve) * (0.35 + 0.65 * noise(p[0] * 21, p[1] * 21, p[2] * 21)))
      c = mul(c, 1 - 0.5 * smooth(6, 26, curve))
      let dim = 1
      for (const [reach, weight] of [[0.035, 0.3], [0.1, 0.36], [0.26, 0.34]]) dim -= weight * clamp(statue.near(add(p, n, reach), reach) / reach)
      const low = 0.66 + 0.34 * smooth(-0.05, 0.6, p[1])
      const warm = 0.5 + 0.5 * n[1]
      bag.c[i * 3] = clamp(c[0] * (1 - 0.62 * dim) * low * (0.86 + 0.2 * warm))
      bag.c[i * 3 + 1] = clamp(c[1] * (1 - 0.76 * dim) * low * (0.82 + 0.22 * warm))
      bag.c[i * 3 + 2] = clamp(c[2] * (1 - 0.64 * dim) * low * (0.94 + 0.04 * warm))
    }
    const kept = []
    for (let f = 0; f < bag.i.length; f += 3) {
      const face = [bag.i[f], bag.i[f + 1], bag.i[f + 2]]
      if (!face.every((i) => isHidden[i])) kept.push(...face)
    }
    bag.i = kept
  }
}

/** The place on a shape nearest to `p`, that looks away from it. */
export { onto } from '../sculpt.js'
export { add, clamp, hex, mix, noise, outside, smooth }
