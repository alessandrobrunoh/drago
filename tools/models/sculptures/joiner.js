/**
 * The tools of who builds: hewn timber, split shingles, broken stones, forged iron. A
 * building is made of many separate pieces, each with its own chips and its own tone.
 * `finish` then paints on all of them the shade of the corners and the light of the lamps.
 *
 * +Z is the side of the door, +Y up, metres of the game. The ground is at y = 0.
 */
import * as THREE from 'three'
import { Statue, add, clamp, cross, dice, dot, hex, mix, mul, noise, shape, size, smooth, sub, uniform, unit } from '../sculpt.js'

const { Matrix4, Vector3 } = THREE

// ---------------------------------------------------------------- paints

const dye = (matter, dark, base, light) => ({ matter, dark: hex(dark), base: hex(base), light: hex(light) })
export const TIMBER = dye('wood', 0x35202a, 0x6f4636, 0xb67d52)
export const PLANK = dye('wood', 0x4a2c2c, 0x91603f, 0xd09a62)
export const FRESH = dye('wood', 0x7a4a36, 0xc08a56, 0xecc48a)
export const LOG = dye('wood', 0x3a242a, 0x7a4e3c, 0xb98058)
export const STONE = dye('stone', 0x4b3d4c, 0x877478, 0xc9ae9c)
export const PALE = dye('stone', 0x65525a, 0xa8928a, 0xe0c8ae)
export const DARK = dye('stone', 0x32283a, 0x5f5160, 0x9a8482)
export const PLASTER = dye('stone', 0x8c6654, 0xd0a878, 0xf0d6a4)
/** Its light side is not very light: in the game it also shines. */
export const IRON = dye('metal', 0x1c1724, 0x3d3442, 0x7a686c)
// These do not shine as metal does: from above they would be white.
export const BRONZE = dye('bronze', 0x5c2e16, 0xa4622a, 0xe2a052)
export const GOLD = dye('bronze', 0x8a4210, 0xe0962a, 0xffdc6a)
export const LINEN = dye('cloth', 0x8a6a5c, 0xd8bf98, 0xf6e6c4)
export const ROPE = dye('cloth', 0x6a4430, 0xb8894f, 0xe6c184)
export const CANVAS = dye('cloth', 0x5f3f34, 0xa87848, 0xd8ab70)
export const COAL = dye('stone', 0x140e18, 0x2b2230, 0x5a4a52)
/** Light greys: the game gives them the colour of the side. */
export const SIDE = dye('team', 0x6c6874, 0xc0bec4, 0xffffff)
/** Where no light goes. */
export const NIGHT = dye('stone', 0x0c0812, 0x140e1c, 0x1c1424)
export const shingles = (dark, base, light) => dye('wood', dark, base, light)
export const cloth = (dark, base, light) => dye('cloth', dark, base, light)
/** Its own light, from the middle to the border. */
export const GLOW = { matter: 'glow', dark: hex(0xe8641a), base: hex(0xffa02e), light: hex(0xffd970) }
export const glowing = (dark, base, light) => dye('glow', dark, base, light)
/** How a lamp changes the colours near it. */
const FIRE = [2.2, 0.95, 0.25]

/** `t` from 0, dark, to 1, light; the middle is the colour itself. */
export const tone = ({ dark, base, light }, t) => (t < 0.5 ? mix(dark, base, clamp(t * 2)) : mix(base, light, clamp(t * 2 - 1)))

// ---------------------------------------------------------------- places

/** Moves, then turns (degrees, around y, then x, then z) and makes larger. */
export function put(at = [0, 0, 0], [x, y, z] = [0, 0, 0], large = 1) {
  const k = Math.PI / 180
  const turn = new THREE.Quaternion().setFromEuler(new THREE.Euler(x * k, y * k, z * k, 'YXZ'))
  const by = typeof large === 'number' ? [large, large, large] : large
  return new Matrix4().compose(new Vector3(...at), turn, new Vector3(...by))
}
/** A place with its own axes. */
export const axes = (o, x, y, z) => new Matrix4().makeBasis(new Vector3(...x), new Vector3(...y), new Vector3(...z)).setPosition(...o)
/** Turns what stands along y towards z. */
export const FLAT = put([0, 0, 0], [90, 0, 0])

// ---------------------------------------------------------------- shapes

const cubes = new Map()
/** The points and faces of a cube from -1 to 1, cut along some lines on each axis. */
function cube(lines) {
  const key = JSON.stringify(lines)
  const known = cubes.get(key)
  if (known) return known
  const [points, faces, seen] = [[], [], new Map()]
  const point = (p) => {
    const name = p.join()
    if (!seen.has(name)) seen.set(name, points.push(p) - 1)
    return seen.get(name)
  }
  for (let axis = 0; axis < 3; axis++) for (const side of [-1, 1]) {
    const [u, v] = [(axis + 1) % 3, (axis + 2) % 3]
    const at = (a, b) => {
      const p = [0, 0, 0]
      p[axis] = side
      p[u] = lines[u][a]
      p[v] = lines[v][b]
      return point(p)
    }
    for (let a = 0; a + 1 < lines[u].length; a++) for (let b = 0; b + 1 < lines[v].length; b++) {
      faces.push([at(a, b), at(a + 1, b), at(a + 1, b + 1)], [at(a, b), at(a + 1, b + 1), at(a, b + 1)])
    }
  }
  const made = { points, faces }
  cubes.set(key, made)
  return made
}
const FEW = [-1, -0.8, 0.8, 1]
/** Lines for a side cut in `n` parts, with its edges. */
export const cutIn = (n) => [-1, -0.86, ...Array.from({ length: n - 1 }, (_, i) => -0.86 + (1.72 * (i + 1)) / n), 0.86, 1]

export class Works {
  statue = new Statue()
  lamps = []
  isKept = false
  frame = new Matrix4()
  random

  /** `bend` moves each point after all the rest: nothing here is quite straight. */
  constructor(seed = 1, bend) {
    this.random = dice(seed * 7919 + 13)
    // The first numbers of near seeds are too alike.
    for (let i = 0; i < 8; i++) this.random()
    this.bend = bend
  }

  /** All that `draw` makes is moved by `frame`. */
  from(frame, draw) {
    const before = this.frame
    this.frame = before.clone().multiply(frame)
    draw()
    this.frame = before
    return this
  }

  /** What `draw` makes keeps all its triangles: round things, and ends that have to meet. */
  keep(draw) {
    const before = this.isKept
    this.isKept = true
    draw()
    this.isKept = before
    return this
  }

  put(matter, points, normals, colors, faces) {
    const v = new Vector3()
    const to = points.map((p) => {
      v.set(...p).applyMatrix4(this.frame)
      this.bend?.(v)
      return v.toArray()
    })
    const turn = new THREE.Matrix3().getNormalMatrix(this.frame)
    this.statue.put(this.isKept ? `${matter}!` : matter, to, normals.map((n) => v.set(...n).applyMatrix3(turn).normalize().toArray()), colors, faces)
  }

  /** Points without normals: their faces give them. The faces all turn the same way, and what they close is inside. */
  shell(matter, points, colors, faces, isOpen = false) {
    const normals = points.map(() => [0, 0, 0])
    let volume = 0
    for (const [i, j, k] of faces) {
      const [a, b, c] = [points[i], points[j], points[k]]
      const way = cross(sub(b, a), sub(c, a))
      volume += dot(sub(a, points[0]), way)
      for (const at of [i, j, k]) normals[at] = add(normals[at], way)
    }
    const side = volume < 0 && !isOpen ? -1 : 1
    this.put(matter, points, normals.map((n) => mul(unit(n), side)), colors, faces)
  }

  /**
   * A block with rounded edges, `half` large on each axis, and some corners broken off.
   * `sharp` is how sharp its edges are; `cuts` are planes, `[normal, distance]`.
   */
  chunk([x, y, z], dye, { at = put(), chips = 3, deep = 0.35, sharp = 14, cuts = [], lines = [FEW, FEW, FEW], light = 0, wear = 1, rough = 0 } = {}) {
    const { random } = this
    const half = [x, y, z]
    const planes = [...cuts]
    const least = Math.min(x, y, z)
    for (let i = 0; i < chips; i++) {
      const corner = half.map((h) => (random() < 0.5 ? -h : h))
      // An edge rather than a corner: along one of the axes the cut goes on.
      const along = Math.floor(random(0, 3.6))
      const n = unit(corner.map((c, axis) => Math.sign(c) * (axis === along ? random(0, 0.15) : random(0.35, 1))))
      planes.push([n, dot(n, corner) - least * deep * random(0.3, 1)])
    }
    const { points, faces } = cube(lines)
    const isWood = dye.matter === 'wood' || dye.matter === 'team'
    const own = random(-0.12, 0.12) + light
    const shift = random(0, 50)
    const [to, normals, colors] = [[], [], []]
    for (const [u, v, w] of points) {
      const p = [u * x, v * y, w * z]
      const parts = [[Math.sign(u), 0, 0, Math.abs(u)], [0, Math.sign(v), 0, Math.abs(v)], [0, 0, Math.sign(w), Math.abs(w)]]
      let [sum, most, n] = [0, 0, [0, 0, 0]]
      const share = (way, by, far) => {
        if (by <= 0) return
        const power = by ** sharp
        sum += power
        if (power > most) most = power
        n = add(n, way, power / by / far)
      }
      parts.forEach(([a, b, c, by], axis) => share([a, b, c], by, half[axis]))
      for (const [way, far] of planes) share(way, dot(way, p) / far, far)
      const k = 1 / sum ** (1 / sharp)
      const wave = rough ? 1 + rough * (noise(u * 1.7 + shift, v * 1.7, w * 1.7) - 0.5) : 1
      const q = mul(p, k * wave)
      const edge = smooth(0.04, 0.5, 1 - most / sum)
      // Along the fibres of wood little changes.
      const [a, b, c] = [q[0] * (isWood ? 13 : 6) + shift, q[1] * (isWood ? 2.5 : 6), q[2] * 6]
      const t = 0.5 + own + (isWood ? 0.6 : 0.5) * (noise(a, b, c) - 0.5) + edge * wear * (0.12 + 0.34 * noise(a * 3, b * 3, c * 3))
      to.push(q)
      normals.push(unit(add(n, [noise(a, b, c + 9) - 0.5, noise(a, b + 9, c) - 0.5, noise(a + 9, b, c) - 0.5], (dye.matter === 'stone' ? 0.42 : 0.22) * size(n))))
      colors.push(tone(dye, t))
    }
    this.from(at, () => this.put(dye.matter, to, normals, colors, faces))
    return this
  }

  /**
   * Squared timber from `a` to `b`: cut by hand, so never quite even, with splits along
   * its fibres and pale ends. `deep` is towards `face`, `thin` the size of its end.
   */
  beam(a, b, wide, deep, dye, { face = [0, 0, 1], thin = 1, splits = 2, bow = 0, ends = dye === TIMBER || dye === LOG ? PLANK : FRESH, light = 0, step = 0.42, even = false } = {}) {
    const { random } = this
    const long = size(sub(b, a))
    const y = unit(sub(b, a))
    const x = unit(cross(y, face))
    const z = cross(x, y)
    const cut = Math.min(wide, deep) * 0.17
    // The outline: a corner, the splits of a side, the next corner.
    const outline = []
    const own = random(-0.1, 0.1) + light
    for (let side = 0; side < 4; side++) {
      const [n, t] = [[[0, 1], [-1, 0]], [[-1, 0], [0, -1]], [[0, -1], [1, 0]], [[1, 0], [0, 1]]][side]
      const stop = (u, dip = 0) => outline.push({ n, t, u, dip, tone: own + random(-0.13, 0.13) + (Math.abs(u) === 1 ? 0.2 : 0) - (dip ? 0.42 : 0), from: random(-0.4, 0.35), to: random(0.65, 1.4) })
      stop(-1)
      const count = side === 2 ? 0 : Math.round(splits * random(0.5, 1.2))
      for (let i = 0; i < count; i++) {
        const [u, w] = [-0.7 + (1.4 * (i + random(0.25, 0.75))) / count, random(0.1, 0.16)]
        stop(u - w)
        const dip = Math.min(wide, deep) * random(0.08, 0.15)
        stop(u, dip)
        Object.assign(outline.at(-1), { from: random(-0.3, 0.4), to: random(0.6, 1.3) })
        stop(u + w)
      }
      stop(1)
    }
    const count = Math.max(2, Math.ceil(long / step))
    const spots = [0, Math.min(cut, long * 0.2), ...Array.from({ length: count - 1 }, (_, i) => (long * (i + 1)) / count), long - Math.min(cut, long * 0.2), long]
    const swing = random(0, 9)
    const rings = spots.map((far, i) => {
      const t = far / long
      const isEnd = i === 0 || i === spots.length - 1
      const large = (1 + (thin - 1) * t) * (even ? 1 : 1 + 0.07 * Math.sin(swing + far * 4.1))
      const [ox, oz] = [even ? 0 : wide * 0.05 * Math.sin(swing * 2 + far * 3.3), bow * 4 * t * (1 - t)]
      return outline.map(({ n, t: along, u, dip, from, to }) => {
        const [hx, hz] = [(wide / 2) * large - (isEnd ? cut * 0.7 : 0), (deep / 2) * large - (isEnd ? cut * 0.7 : 0)]
        const env = smooth(from - 0.12, from + 0.12, t) * (1 - smooth(to - 0.12, to + 0.12, t))
        const [hn, ht] = n[0] ? [hx, hz] : [hz, hx]
        const [px, pz] = [n[0] * (hn - dip * env) + along[0] * u * (ht - cut), n[1] * (hn - dip * env) + along[1] * u * (ht - cut)]
        const saw = isEnd && !even ? (noise(u * 2 + swing, n[0] + 4, n[1] + i) - 0.5) * cut * 1.1 : 0
        return add(add(add(a, y, far + saw), x, px + ox), z, pz + oz)
      })
    })
    const m = outline.length
    const [points, colors, faces] = [rings.flat(), [], []]
    rings.forEach((ring, i) => ring.forEach((p, j) => {
      const { tone: mine, dip, from, to } = outline[j]
      const t = spots[i] / long
      const env = dip ? smooth(from - 0.12, from + 0.12, t) * (1 - smooth(to - 0.12, to + 0.12, t)) : 1
      colors.push(tone(dye, 0.5 + mine * env + 0.34 * (noise(p[0] * 3 + swing, p[1] * 3, p[2] * 3) - 0.5)))
      if (i + 1 === rings.length) return
      const [c, d] = [i * m + j, i * m + ((j + 1) % m)]
      faces.push([c, d, d + m], [c, d + m, c + m])
    }))
    this.shell(dye.matter, points, colors, faces)
    for (const [ring, way] of [[rings[0], mul(y, -1)], [rings.at(-1), y]]) {
      const middle = mul(ring.reduce((p, q) => add(p, q)), 1 / m)
      const inner = ring.map((p) => mix(middle, p, 0.5))
      const all = [...ring, ...inner, middle]
      this.put(ends.matter, all, all.map(() => way), all.map((_, i) => tone(ends, i < m ? 0.62 : i < 2 * m ? 0.4 + random(-0.1, 0.1) : 0.15)),
        ring.flatMap((_, i) => {
          const j = (i + 1) % m
          return [[i, j, j + m], [i, j + m, i + m], [i + m, j + m, 2 * m]]
        }))
    }
    return this
  }

  /** Goes around y through `[radius, y]`, from the bottom up. Sharp corners of the profile stay sharp. */
  turn(profile, dye, { at = put(), sides = 12, uneven = 0, light = 0, top = dye } = {}) {
    const { random } = this
    const skew = Array.from({ length: sides }, () => 1 + uneven * random(-1, 1))
    // What is higher is lighter.
    const shades = skew.map((k) => random(-0.06, 0.06) + light + (uneven ? ((k - 1) / uneven) * 0.14 : 0))
    const [points, normals, colors, faces] = [[], [], [], []]
    const way = (i) => unit([profile[i + 1][1] - profile[i][1], profile[i][0] - profile[i + 1][0], 0])
    for (let i = 0; i + 1 < profile.length; i++) {
      const flat = way(i)
      const soft = (other) => (profile[other] && profile[other + 1] && dot(way(other), flat) > 0.55 ? unit(add(way(other), flat)) : flat)
      const base = points.length
      for (const [row, n] of [[i, soft(i - 1)], [i + 1, soft(i + 1)]]) for (let j = 0; j < sides; j++) {
        const angle = (j / sides) * Math.PI * 2
        const r = profile[row][0] * skew[j]
        points.push([Math.sin(angle) * r, profile[row][1], Math.cos(angle) * r])
        normals.push([Math.sin(angle) * n[0], n[1], Math.cos(angle) * n[0]])
        const isEdge = row > 0 && row + 1 < profile.length && profile[row][0] >= Math.max(profile[row - 1][0], profile[row + 1][0])
        colors.push(tone(dye, 0.5 + shades[j] + (isEdge ? 0.24 : 0)))
      }
      for (let j = 0; j < sides; j++) {
        const [a, b] = [base + j, base + ((j + 1) % sides)]
        faces.push([a, b, b + sides], [a, b + sides, a + sides])
      }
    }
    for (const [row, up] of [[0, -1], [profile.length - 1, 1]]) {
      if (profile[row][0] < 1e-3) continue
      const base = points.length
      points.push([0, profile[row][1], 0])
      normals.push([0, up, 0])
      const cap = up > 0 ? top : dye
      colors.push(tone(cap, (cap === dye ? 0.45 : 0.15) + light))
      for (let j = 0; j < sides; j++) {
        const angle = (j / sides) * Math.PI * 2
        const r = profile[row][0] * skew[j]
        points.push([Math.sin(angle) * r, profile[row][1], Math.cos(angle) * r])
        normals.push([0, up, 0])
        colors.push(tone(cap, 0.55 + light))
        faces.push([base, base + 1 + j, base + 1 + ((j + 1) % sides)])
      }
    }
    this.from(at, () => this.put(dye.matter, points, normals, colors, faces))
    return this
  }

  /** A round thread through `[x, y, z, radius]`: horns, hoops, ropes. `twist` cuts the strands of a rope in it. */
  tube(knots, dye, { sides = 8, steps = 3, isRing = false, twist = 0, light = 0, wide = 1 } = {}) {
    const { random } = this
    const curve = new THREE.CatmullRomCurve3(knots.map(([x, y, z]) => new Vector3(x, y, z)), isRing, 'centripetal')
    const count = (isRing ? knots.length : knots.length - 1) * steps
    const thick = (t) => {
      const at = t * (isRing ? knots.length : knots.length - 1)
      const [i, f] = [Math.floor(at), at - Math.floor(at)]
      return knots[i % knots.length][3] * (1 - f) + knots[Math.min(i + 1, isRing ? Infinity : knots.length - 1) % knots.length][3] * f
    }
    const [points, colors, faces] = [[], [], []]
    let up = [0.1, 0.2, 1]
    const own = random(-0.06, 0.06) + light
    let far = 0
    let before
    for (let i = 0; i <= count; i++) {
      const t = i / count
      const p = curve.getPoint(t).toArray()
      const along = curve.getTangent(t).toArray()
      up = unit(add(up, along, -dot(up, along)))
      const side = cross(along, up)
      if (before) far += size(sub(p, before))
      before = p
      const r = Math.max(thick(t), 1e-3)
      for (let j = 0; j < sides; j++) {
        const angle = (j / sides) * Math.PI * 2
        const strand = twist ? Math.abs(Math.sin(angle * 1.5 + far * twist)) : 1
        const k = r * (twist ? 0.78 + 0.3 * strand : 1)
        points.push(add(add(p, side, Math.cos(angle) * k * wide), up, Math.sin(angle) * k))
        colors.push(tone(dye, 0.5 + own + (twist ? (strand - 0.6) * 1.1 : 0.2 * (noise(p[0] * 6, p[1] * 6 + j, p[2] * 6) - 0.5))))
      }
      if (i === count) break
      for (let j = 0; j < sides; j++) {
        const [a, b] = [i * sides + j, i * sides + ((j + 1) % sides)]
        faces.push([a, b, b + sides], [a, b + sides, a + sides])
      }
    }
    if (!isRing) for (const [first, turn] of [[0, true], [count * sides, false]]) {
      const middle = points.push(mul(points.slice(first, first + sides).reduce((a, b) => add(a, b)), 1 / sides)) - 1
      colors.push(colors[first])
      for (let j = 0; j < sides; j++) {
        const [a, b] = [first + j, first + ((j + 1) % sides)]
        faces.push(turn ? [middle, b, a] : [middle, a, b])
      }
    }
    this.shell(dye.matter, points, colors, faces)
    return this
  }

  /** A hoop around y. */
  hoop(r, thick, dye, { at = put(), sides = 6, count = 14, wide = 1, twist = 0, light = 0 } = {}) {
    return this.from(at, () => this.tube(Array.from({ length: count }, (_, i) => {
      const angle = (i / count) * Math.PI * 2
      return [Math.sin(angle) * r, 0, Math.cos(angle) * r, thick]
    }), dye, { sides, steps: twist ? 3 : 1, isRing: true, wide, twist, light }))
  }

  /** A drawing cut out of a board, in the plane of x and y: its points go around to the left. It looks at z. */
  slab(line, thick, dye, { at = put(), cut = thick * 0.3, light = 0 } = {}) {
    const n = line.length
    const outs = line.map((p, i) => {
      const [a, b] = [line[(i + n - 1) % n], line[(i + 1) % n]]
      const way = ([x, y], [u, v]) => unit([v - y, x - u, 0])
      const [before, after] = [way(a, p), way(p, b)]
      const middle = unit(add(before, after))
      return { way: middle, far: cut / Math.max(0.4, dot(middle, before)) }
    })
    const at3 = (z, by) => line.map(([x, y], i) => add([x, y, z], outs[i].way, -by * outs[i].far))
    const [low, high] = [-thick / 2, thick / 2]
    const rings = [at3(low, 0), at3(high - cut, 0), at3(high, 1)]
    const own = this.random(-0.06, 0.06) + light
    const [points, normals, colors, faces] = [[], [], [], []]
    const push = (ring, normal, t) => ring.forEach((p, i) => {
      points.push(p)
      normals.push(normal(i))
      colors.push(tone(dye, t + own + 0.25 * (noise(p[0] * 7, p[1] * 7, 3) - 0.5)))
    })
    push(rings[0], (i) => outs[i].way, 0.3)
    push(rings[1], (i) => outs[i].way, 0.6)
    push(rings[2], (i) => unit(add(outs[i].way, [0, 0, 1.2])), 0.85)
    push(rings[2], () => [0, 0, 1], 0.55)
    for (let row = 0; row < 2; row++) for (let i = 0; i < n; i++) {
      const [a, b] = [row * n + i, row * n + ((i + 1) % n)]
      faces.push([a, b, b + n], [a, b + n, a + n])
    }
    const flat = THREE.ShapeUtils.triangulateShape(rings[2].map(([x, y]) => new THREE.Vector2(x, y)), [])
    for (const [a, b, c] of flat) faces.push([a + 3 * n, b + 3 * n, c + 3 * n])
    this.from(at, () => this.put(dye.matter, points, normals, colors, faces))
    return this
  }

  /** Cloth or a wall: `at(u, v)` with u from -1, on the left, to 1 and v from 0, up, to 1. `paint(u, v, p)` gives its tone, or a colour. */
  sheet(at, columns, rows, thick, dye, paint = () => 0.5) {
    const [front, colors, faces] = [[], [], []]
    const wide = columns + 1
    for (let i = 0; i <= rows; i++) for (let j = 0; j <= columns; j++) {
      const [u, v] = [(j / columns) * 2 - 1, i / rows]
      const p = at(u, v)
      const c = paint(u, v, p)
      front.push(p)
      colors.push(typeof c === 'number' ? tone(dye, c + 0.24 * (noise(p[0] * 5 + 7, p[1] * 5, p[2] * 5) - 0.5)) : c)
      if (i < rows && j < columns) {
        const a = i * wide + j
        faces.push([a, a + 1, a + wide + 1], [a, a + wide + 1, a + wide])
      }
    }
    const normals = front.map(() => [0, 0, 0])
    for (const [i, j, k] of faces) {
      const way = cross(sub(front[k], front[i]), sub(front[j], front[i]))
      for (const n of [i, j, k]) normals[n] = add(normals[n], way)
    }
    for (let i = 0; i < normals.length; i++) normals[i] = unit(normals[i])
    const back = front.map((p, i) => add(p, normals[i], -thick))
    this.put(dye.matter, front, normals, colors, faces)
    this.put(dye.matter, back, normals.map((n) => mul(n, -1)), colors.map((c) => mul(c, 0.8)), faces)
    const border = [
      ...Array.from({ length: columns }, (_, i) => i), ...Array.from({ length: rows }, (_, i) => i * wide + columns),
      ...Array.from({ length: columns }, (_, i) => rows * wide + columns - i), ...Array.from({ length: rows }, (_, i) => (rows - i) * wide),
    ]
    const middle = mul(front.reduce((a, b) => add(a, b)), 1 / front.length)
    const rim = [...border.map((i) => front[i]), ...border.map((i) => back[i])]
    const light = border.map((i) => mix(colors[i], dye.light, 0.35))
    const n = border.length
    const out = border.map((i, j) => {
      const along = sub(front[border[(j + 1) % n]], front[border[(j + n - 1) % n]])
      const way = unit(cross(along, normals[i]))
      return dot(way, sub(front[i], middle)) < 0 ? mul(way, -1) : way
    })
    this.put(dye.matter, rim, [...out, ...out], [...light, ...light], border.flatMap((_, i) => {
      const j = (i + 1) % n
      return [[i, j, j + n], [i, j + n, i + n]]
    }))
    return this
  }

  /** The head of a nail or of a peg, that looks at `way`. */
  stud(p, way, r, dye = BRONZE, high = 0.6) {
    const z = unit(way)
    const x = unit(cross(Math.abs(z[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0], z))
    const y = cross(z, x)
    const [points, normals, colors, faces] = [[], [], [], []]
    const sides = 7
    for (const [k, h, t] of [[1, -0.3, 0.4], [0.85, high * 0.6, 0.6], [0, high, 0.95]]) for (let j = 0; j < sides; j++) {
      const angle = (j / sides) * Math.PI * 2
      const out = add(mul(x, Math.cos(angle)), y, Math.sin(angle))
      points.push(add(add(p, out, k * r), z, h * r))
      normals.push(unit(add(mul(out, k), z, 1.05 - k * 0.7)))
      colors.push(tone(dye, t))
    }
    for (let i = 0; i < 2; i++) for (let j = 0; j < sides; j++) {
      const [a, b] = [i * sides + j, i * sides + ((j + 1) % sides)]
      faces.push([a, b, b + sides])
      if (i === 0) faces.push([a, b + sides, a + sides])
    }
    this.put(dye.matter, points, normals, colors, faces)
    return this
  }

  /** Something soft or cast in one piece: a distance field, meshed. `paint(p, n)` gives its tone, or a colour. */
  carve(field, low, high, step, dye, paint = () => 0.5) {
    const statue = new Statue()
    statue.sculpt('piece', field, uniform(low, high, step), (p, n) => {
      const c = paint(p, n)
      return typeof c === 'number' ? tone(dye, c + 0.4 * (noise(p[0] * 9, p[1] * 9, p[2] * 9) - 0.5)) : c
    })
    const { p, n, c, i } = statue.bags.piece
    const three = (list) => Array.from({ length: list.length / 3 }, (_, at) => list.slice(at * 3, at * 3 + 3))
    this.put(dye.matter, three(p), three(n), three(c), three(i))
    return this
  }

  /** Its light falls on what is near: `reach` metres. */
  lamp(p, reach, power = 1, tint = FIRE) {
    const at = new Vector3(...p).applyMatrix4(this.frame)
    this.bend?.(at)
    this.lamps.push({ at: at.toArray(), reach, power, tint })
    return this
  }

  /** Paints the corners, the sky, the dust and the lamps, and drops what nobody can see. */
  finish(name, { cell, ground = true, dim = 1, foot = 0.9 } = {}) {
    const { bags } = this.statue
    const open = air(bags, cell, ground)
    const [cold, warm] = [[0.66, 0.6, 0.86], [1.12, 1.04, 0.93]]
    for (const [key, bag] of Object.entries(bags)) {
      const matter = key.replace('!', '')
      const count = bag.p.length / 3
      const seen = new Float32Array(count)
      const colors = [...bag.c]
      for (let i = 0; i < count; i++) {
        const [p, n] = [bag.p.slice(i * 3, i * 3 + 3), bag.n.slice(i * 3, i * 3 + 3)]
        seen[i] = open(p, n)
        if (matter === 'glow') continue
        const dark = (1 - smooth(0.02, 0.8, seen[i])) * dim
        const lit = mix(cold, warm, smooth(-0.6, 0.75, n[1] + 0.3 * n[2] + (noise(p[0] * 5, p[1] * 3, p[2] * 5) - 0.5) * 0.3))
        const low = ground ? 0.78 + 0.22 * smooth(0, foot, p[1]) : 1
        let glow = [0, 0, 0]
        for (const { at, reach, power, tint } of this.lamps) {
          const way = sub(at, p)
          const far = size(way)
          if (far < reach) glow = add(glow, tint, power * (1 - far / reach) ** 2 * (0.35 + 0.65 * clamp(dot(way, n) / (far + 0.02))))
        }
        const c = bag.c.slice(i * 3, i * 3 + 3)
        const shade = [1 - 0.72 * dark, 1 - 0.8 * dark, 1 - 0.68 * dark]
        c.forEach((v, k) => {
          colors[i * 3 + k] = clamp(v * (lit[k] * low * shade[k] + glow[k]) + glow[k] * 0.07)
        })
      }
      const kept = []
      for (let f = 0; f < bag.i.length; f += 3) {
        const face = bag.i.slice(f, f + 3)
        if (face.some((i) => seen[i] > 0.012)) kept.push(...face)
      }
      Object.assign(bag, { c: colors, i: kept })
    }
    return this.cast(name)
  }

  /** What was made, as it is: one mesh for each matter. */
  cast(name) {
    const group = new THREE.Group()
    group.name = name
    for (const [key, bag] of Object.entries(this.statue.bags)) {
      const matter = key.replace('!', '')
      const mesh = new THREE.Mesh(shape(bag), new THREE.MeshStandardMaterial({ name: matter, vertexColors: true, roughness: 0.9 }))
      mesh.name = matter
      mesh.userData.isKept = key !== matter
      mesh.castShadow = mesh.receiveShadow = true
      group.add(mesh)
    }
    return group
  }
}

/**
 * How open the sky is over a point, from 0 to 1. All the pieces are drawn in a grid of
 * small cells, and from each point some rays go through it.
 */
function air(bags, wanted, ground) {
  const [low, high] = [[Infinity, Infinity, Infinity], [-Infinity, -Infinity, -Infinity]]
  for (const { p } of Object.values(bags)) p.forEach((v, i) => {
    low[i % 3] = Math.min(low[i % 3], v)
    high[i % 3] = Math.max(high[i % 3], v)
  })
  const cell = wanted ?? Math.max(...sub(high, low)) / 76
  const [nx, ny, nz] = sub(high, low).map((v) => Math.ceil(v / cell) + 3)
  const at = (x, y, z) => {
    const [i, j, k] = [Math.floor((x - low[0]) / cell) + 1, Math.floor((y - low[1]) / cell) + 1, Math.floor((z - low[2]) / cell) + 1]
    return i < 0 || j < 0 || k < 0 || i >= nx || j >= ny || k >= nz ? -1 : i + nx * (j + ny * k)
  }
  const full = new Uint8Array(nx * ny * nz)
  for (const { p, i: index } of Object.values(bags)) for (let f = 0; f < index.length; f += 3) {
    const [a, b, c] = [0, 1, 2].map((e) => index[f + e] * 3)
    const [ux, uy, uz, vx, vy, vz] = [p[b] - p[a], p[b + 1] - p[a + 1], p[b + 2] - p[a + 2], p[c] - p[a], p[c + 1] - p[a + 1], p[c + 2] - p[a + 2]]
    const n = Math.ceil(Math.max(Math.hypot(ux, uy, uz), Math.hypot(vx, vy, vz), Math.hypot(ux - vx, uy - vy, uz - vz)) / (cell * 0.75))
    for (let i = 0; i <= n; i++) for (let j = 0; i + j <= n; j++) {
      const [s, t] = [i / n, j / n]
      const spot = at(p[a] + ux * s + vx * t, p[a + 1] + uy * s + vy * t, p[a + 2] + uz * s + vz * t)
      if (spot >= 0) full[spot] = 1
    }
  }
  const rays = Array.from({ length: 40 }, (_, i) => {
    const y = 1 - (2 * i + 1) / 40
    const angle = i * 2.39996
    const r = Math.sqrt(1 - y * y)
    return [Math.cos(angle) * r, y, Math.sin(angle) * r]
  })
  const steps = [0.9, 1.9, 3, 4.4, 6.2, 8.4, 11.2, 14.6]
  return (p, n) => {
    const [ox, oy, oz] = add(p, n, cell * 1.25)
    let [sum, all] = [0, 0]
    for (const [x, y, z] of rays) {
      const facing = x * n[0] + y * n[1] + z * n[2]
      if (facing < 0.12) continue
      all += facing
      let free = 1
      for (let s = 0; s < steps.length; s++) {
        const far = steps[s] * cell
        const height = oy + y * far
        const spot = at(ox + x * far, height, oz + z * far)
        const isIn = ground && height < 0
        if (isIn || (spot >= 0 && full[spot])) {
          free = (s / steps.length) ** 1.3 * (isIn ? 1 : 0.85)
          break
        }
        if (spot < 0 && !(ground && y < 0)) break
      }
      sum += free * facing
    }
    return sum / all
  }
}
