/**
 * What the creatures of the dungeons share: vessels and folds of flesh, teeth, fur, light
 * that is seen through a crack. The sizes are those of the game, and nothing is moved: each
 * sculpture already stands where its skeleton has it.
 */
import * as THREE from 'three'
import { Statue, WORLD, add, clamp, cross, finish, melt, mix, mul, noise, onto, shape, sub, unit } from '../sculpt.js'

/** Colours one after the other: `[at, colour]`. */
export const ramp = (stops, t) => {
  for (let i = 1; i < stops.length; i++) {
    const [from, a] = stops[i - 1]
    const [to, b] = stops[i]
    if (t <= to) return mix(a, b, clamp((t - from) / (to - from)))
  }
  return stops.at(-1)[1]
}

/** Patches of the brush, from 0 to 1. `scale` is how many are in a metre. */
export const patches = ([x, y, z], scale) =>
  clamp((noise(x * scale + 7, y * scale + 3, z * scale) * 0.65 + noise(x * scale * 2.7, y * scale * 2.7 + 9, z * scale * 2.7) * 0.35 - 0.5) * 1.5 + 0.5)

/** Goes smoothly through some knots `[x, y, z, r]`, in `count` pieces. */
export function thread(knots, count) {
  const at = (i) => knots[clamp(i, 0, knots.length - 1)]
  return Array.from({ length: count + 1 }, (_, n) => {
    const s = (n / count) * (knots.length - 1)
    const i = Math.min(Math.floor(s), knots.length - 2)
    const t = s - i
    return [0, 1, 2, 3].map((e) => {
      const [p, q, r, u] = [at(i - 1)[e], at(i)[e], at(i + 1)[e], at(i + 2)[e]]
      return 0.5 * (2 * q + (r - p) * t + (2 * p - 5 * q + 4 * r - u) * t * t + (3 * q - p - 3 * r + u) * t ** 3)
    })
  })
}

/** Beyond this nobody asks for the exact distance. */
const FAR = 0.3

/**
 * How far a point is from some lines of `[x, y, z, r]`: vessels, roots, cracks. The lines melt
 * together by `soft`. Space is cut in cells and each remembers which pieces can matter there.
 */
export function tubes(lines, soft = 0, cell = 0.14) {
  const pieces = lines.flatMap((line, owner) => line.slice(1).map((b, i) => {
    const a = line[i]
    const u = sub(b, a)
    return { owner, a, u, grow: b[3] - a[3], square: u[0] ** 2 + u[1] ** 2 + u[2] ** 2 || 1e-9 }
  }))
  const far = ({ a, u, grow, square }, x, y, z) => {
    const [px, py, pz] = [x - a[0], y - a[1], z - a[2]]
    const t = clamp((px * u[0] + py * u[1] + pz * u[2]) / square)
    return Math.sqrt((px - u[0] * t) ** 2 + (py - u[1] * t) ** 2 + (pz - u[2] * t) ** 2) - a[3] - grow * t
  }
  const cells = new Map()
  const half = cell * 0.87
  const found = new Float64Array(lines.length)
  return (x, y, z) => {
    const [i, j, k] = [Math.floor(x / cell), Math.floor(y / cell), Math.floor(z / cell)]
    const key = (i + 512) * 1048576 + (j + 512) * 1024 + k + 512
    let near = cells.get(key)
    if (near === undefined) {
      const all = pieces.map((one) => far(one, (i + 0.5) * cell, (j + 0.5) * cell, (k + 0.5) * cell))
      const least = Math.min(...all)
      near = least > FAR + half ? least - half : pieces.filter((_, n) => all[n] < least + half * 2 + soft)
      cells.set(key, near)
    }
    if (typeof near === 'number') return near
    if (!soft) {
      let d = Infinity
      for (const one of near) d = Math.min(d, far(one, x, y, z))
      return d
    }
    found.fill(9)
    for (const one of near) found[one.owner] = Math.min(found[one.owner], far(one, x, y, z))
    let d = 9
    for (const one of found) if (one < d + soft) d = melt(d, one, soft)
    return d
  }
}

/** One line, that says also how far along it (`t`, 0 to 1) the nearest point is, and which piece that is. */
export function rope(line) {
  const long = line.length - 1
  const told = { d: 0, t: 0, i: 0 }
  return (x, y, z) => {
    told.d = Infinity
    for (let i = 0; i < long; i++) {
      const [a, b] = [line[i], line[i + 1]]
      const [ux, uy, uz] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
      const [px, py, pz] = [x - a[0], y - a[1], z - a[2]]
      const t = clamp((px * ux + py * uy + pz * uz) / (ux * ux + uy * uy + uz * uz || 1e-9))
      const d = Math.sqrt((px - ux * t) ** 2 + (py - uy * t) ** 2 + (pz - uz * t) ** 2) - a[3] - (b[3] - a[3]) * t
      if (d < told.d) [told.d, told.t, told.i] = [d, (i + t) / long, i]
    }
    return told
  }
}

/** Takes some points `[x, y, z, r]` onto a surface, `out` radii above it. */
export const laid = (field, points, out = 0.2) =>
  points.map(([x, y, z, r]) => [...onto(field, [x, y, z], [0, 1, 0], r * out).o, r])

/** A line that breaks to one side and the other, as a crack does. */
export const jagged = (points, random, by) =>
  points.map(([x, y, z, r], i) => (i && i < points.length - 1 ? [x + random(-by, by), y + random(-by, by), z + random(-by, by), r] : [x, y, z, r]))

/** What is thin and has a point: teeth, claws, thorns, barbs. `flat` presses it along `up`. */
export function fang(statue, name, line, color, { sides = 6, up = [0, 1, 0], flat = 1 } = {}) {
  const rings = line.map(([x, y, z, r], i) => {
    const [a, b] = [line[Math.max(0, i - 1)], line[Math.min(line.length - 1, i + 1)]]
    const along = unit(sub(b, a))
    const side = unit(cross(Math.abs(along[0] * up[0] + along[1] * up[1] + along[2] * up[2]) > 0.95 ? [up[2], up[0], up[1]] : up, along))
    const over = cross(along, side)
    return Array.from({ length: sides }, (_, n) => {
      const turn = (n / sides) * Math.PI * 2
      const wide = Math.max(r, 0.0012)
      return add(add([x, y, z], side, Math.cos(turn) * wide), over, Math.sin(turn) * wide * flat)
    })
  })
  statue.loft(name, rings, color)
}

const MIRROR = { o: [0, 0, 0], x: [-1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }
const flip = ([x, y, z]) => [-x, y, z]

/** What `draw` makes on the left, and the same on the right. */
export function pair(statue, draw) {
  const half = new Statue()
  draw(half)
  for (const [name, { p, n, c, i }] of Object.entries(half.bags)) {
    const list = (from, turn) => Array.from({ length: from.length / 3 }, (_, k) => turn(from.slice(k * 3, k * 3 + 3)))
    const faces = list(i, (face) => face)
    statue.put(name, list(p, (v) => v), list(n, (v) => v), list(c, (v) => v), faces)
    statue.put(name, list(p, flip), list(n, flip), list(c, (v) => v), faces)
  }
  for (const solid of half.solids) {
    const { at } = solid
    statue.solids.push(solid, { ...solid, at: at === WORLD ? MIRROR : { o: flip(at.o), x: flip(at.x), y: flip(at.y), z: flip(at.z) } })
  }
}

/** Fur: many flat locks that lie on `field`, from the points of `roots` towards `flow(p)`. */
export function fur(statue, name, field, roots, { flow, long, wide, lift = 0.35, color, random }) {
  for (const root of roots) {
    const at = onto(field, root, [0, 1, 0], -wide * 0.2)
    const way = flow(at.o)
    const along = unit(add(add(way, at.z, -(way[0] * at.z[0] + way[1] * at.z[1] + way[2] * at.z[2])), at.z, lift))
    const far = long * random(0.8, 1.2)
    const bend = [random(-0.12, 0.12), random(-0.12, 0.12) - 0.1, random(-0.12, 0.12)]
    const line = [0, 0.3, 0.65, 1].map((t) => [
      ...add(add(at.o, along, far * t), bend, far * t * t),
      wide * [0.75, 1, 0.68, 0.02][Math.round(t * 3)] * random(0.92, 1.08),
    ])
    const tone = random()
    fang(statue, name, line, (u, v, p) => color(u, tone, p), { sides: 5, up: at.z, flat: 0.5 })
  }
}

/** Points all around a ball of radii `r`, turned a little so that they do not make rows. */
export const scattered = (count, [x, y, z], [rx, ry, rz], keep = () => true) =>
  Array.from({ length: count }, (_, i) => {
    const h = 1 - (2 * (i + 0.5)) / count
    const turn = i * 2.39996
    const flat = Math.sqrt(1 - h * h)
    return [x + Math.cos(turn) * flat * rx, y + h * ry, z + Math.sin(turn) * flat * rz]
  }).filter(keep)

/**
 * The end of the work: what is hidden goes away, cavities and edges are painted, and each bag
 * becomes a mesh. `edges` says for each bag which matter of `finish` its edges are worn as;
 * `by` is how much smaller than the life it is painted, for what is much larger than a person;
 * `warmth(p)` is how much a point is lit by the fire next to it.
 */
export function done(statue, name, { edges = {}, by = 1, warmth, fire = [0.9, 0.2, 0.02] } = {}) {
  const near = by === 1 ? (p, reach) => statue.near(p, reach) : (p, reach) => statue.near(mul(p, 1 / by), reach / by) * by
  const group = new THREE.Group()
  group.name = name
  for (const [part, bag] of Object.entries(statue.bags)) {
    const matter = part.startsWith('glow') ? 'glow' : edges[part] ?? part
    const small = { bags: { [matter]: { ...bag, p: bag.p.map((v) => v * by) } }, near }
    finish(small)
    const made = small.bags[matter]
    made.p = made.p.map((v) => v / by)
    if (warmth && matter !== 'glow') {
      for (let i = 0; i < made.p.length; i += 3) {
        const k = warmth(made.p.slice(i, i + 3), part)
        if (k > 0) for (let e = 0; e < 3; e++) made.c[i + e] = clamp(made.c[i + e] * (1 - k * 0.5) + fire[e] * k)
      }
    }
    const mesh = new THREE.Mesh(shape(made), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.7 }))
    mesh.name = part
    group.add(mesh)
  }
  return group
}

/** The colour of what burns inside: `t` is 0 where it is nearly out and 1 where it is hottest. */
const HEAT = [[0, [0.2, 0.012, 0.006]], [0.3, [0.62, 0.055, 0.008]], [0.6, [1, 0.24, 0.018]], [0.85, [1, 0.5, 0.06]], [1, [1, 0.78, 0.26]]]
export const heat = (t) => ramp(HEAT, clamp(t))
