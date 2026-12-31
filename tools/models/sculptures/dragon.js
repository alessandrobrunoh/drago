/**
 * Vharok: the ivory and red drake of `docs/designs/reference.png`, with wings. Plates,
 * spines, horns, claws and teeth lie on the flesh of `dragon-flesh.js`, and it is all
 * sculpted where its skeleton stands at rest: `dragon()` also says, in `userData.follow`,
 * which bones hold each point.
 */
import * as THREE from 'three'
import { Statue, across, add, clamp, cross, dot, finish, hash, hex, mix, mul, noise, place, shape, smooth, sub, unit, way } from '../sculpt.js'
import { BIG, EYE, FORE, HIND, LIMBS, follow, followTrunk, headIn, headOut, headWay, jawIn, jawOut, jawWide, muzzleWide, onToe, skull, trunk, whole } from './dragon-flesh.js'
import { FINGERS, KNUCKLE, WING, WING_UP, onFinger } from './dragon-pose.js'

const lerp = (a, b, t) => a + (b - a) * t

// ---------------------------------------------------------------- colours

const [IVORY, CREAM, BONE, MAUVE, HIDE, DUSK] = [0xf0d9b2, 0xfff1cf, 0xcfad90, 0x9a6c68, 0x74454a, 0x3a222e].map(hex)
const [RED, BLOOD, CORAL, GUM, PITCH, EMBER, FLAME] = [0xc0322a, 0x74191f, 0xe8683c, 0x8a2632, 0x1c0f16, 0xff7d1c, 0xffdc7a].map(hex)
const ramp = (stops, t) => {
  for (let i = 1; i < stops.length; i++) if (t <= stops[i][0]) return mix(stops[i - 1][1], stops[i][1], smooth(stops[i - 1][0], stops[i][0], t))
  return stops.at(-1)[1]
}
const HORN = [[0, mul(HIDE, 0.6)], [0.3, mix(HIDE, BONE, 0.5)], [0.65, IVORY], [1, CREAM]]
const FIN = [[0, mul(BLOOD, 0.7)], [0.2, RED], [0.65, CORAL], [1, CREAM]]
const CLAW = [[0, mul(BLOOD, 0.8)], [0.25, mix(BONE, RED, 0.4)], [0.65, IVORY], [1, CREAM]]
const TOOTH = [[0, mix(BONE, GUM, 0.5)], [0.3, IVORY], [1, CREAM]]

const bodyPaint = ([x, y, z], n) => {
  const up = n[1] * 0.5 + 0.5
  const outer = smooth(-0.35, 0.7, n[0] * Math.sign(x))
  const patch = noise(x * 4.6 + 4, y * 4.6, z * 4.6)
  let color = mix(HIDE, MAUVE, clamp(up * 0.9 + patch * 0.35 - 0.1))
  // The front is pale, the belly and what is under the tail are in dusk.
  const pale = smooth(-0.5, 0.2, z) * Math.max(outer, up) * smooth(0.2, 0.42, y)
  color = mix(color, BONE, clamp(pale * 0.75 + (patch - 0.5) * 0.4, 0, 0.9))
  color = mix(color, IVORY, pale * smooth(0.5, 0.95, up) * 0.4)
  color = mix(color, mul(HIDE, 0.75), smooth(0.25, 0.85, -n[1]) * smooth(0.3, 0.5, y))
  const tail = smooth(-0.62, -0.9, z)
  if (tail) color = mix(color, mix(mix(mul(BLOOD, 0.9), MAUVE, smooth(0.2, 0.7, up)), RED, smooth(-1.1, -2, z) * 0.9), tail)
  // Red paws, as if dipped in blood, with an uneven border.
  const dip = smooth(0.31, 0.15, y + (patch - 0.5) * 0.17) * (1 - tail)
  color = mix(color, mix(BLOOD, RED, clamp(up + 0.15)), dip * 0.92)
  color = mix(color, CORAL, dip * smooth(0.5, 1, n[1]) * 0.45)
  return mul(color, 0.84 + 0.32 * noise(x * 14, y * 5, z * 14))
}

const headPaint = (p, n) => {
  const [lx, ly, lz] = headIn(Math.abs(p[0]), p[1], p[2])
  const [, jy, jz] = jawIn(lx, ly, lz)
  const patch = noise(p[0] * 9, p[1] * 9, p[2] * 9)
  let color = mix(mix(MAUVE, BONE, 0.6), IVORY, clamp(smooth(-0.25, 0.5, n[1]) + (patch - 0.5) * 0.5))
  color = mix(color, CREAM, smooth(0.5, 1, n[1]) * 0.55)
  color = mix(color, mix(BONE, CORAL, 0.4), smooth(0.58, 0.85, lz) * smooth(0.5, -0.2, n[1]) * 0.6)
  color = mix(color, mix(HIDE, MAUVE, 0.4), smooth(0.2, 0.8, -n[1]) * 0.8)
  // The dark ring that makes the eye burn.
  const ring = Math.hypot(lx - 0.215, ly - 0.09, (lz - 0.38) * 0.72)
  color = mix(color, mix(BLOOD, PITCH, 0.65), smooth(0.085, 0.04, ring) * 0.9)
  color = mix(color, PITCH, smooth(0.045, 0.025, Math.hypot(lx - 0.09, ly - 0.04, lz - 0.845)))
  // Palate, floor of the mouth and lips.
  if (lz > 0) {
    const inside = smooth(-0.03, 0.01, jy) * smooth(-0.05, -0.085, ly) * smooth(-0.2, 0.05, 0.25 - lx)
    const inward = Math.max(smooth(0.15, 0.6, -n[1]), smooth(0.3, 0.7, n[1]), smooth(0.34, 0.24, lz))
    color = mix(color, mix(PITCH, GUM, smooth(0.16, 0.5, lz)), inside * inward)
    const lip = Math.max(smooth(0.03, 0.008, Math.abs(ly + 0.09)), jz > 0.2 ? smooth(0.026, 0.006, Math.abs(jy)) : 0)
    color = mix(color, BLOOD, lip * smooth(0.04, 0.09, lx) * smooth(0.22, 0.34, lz) * 0.75)
  }
  return mul(color, 0.88 + 0.24 * noise(p[0] * 20, p[1] * 8, p[2] * 20))
}

const skinPaint = (p, n) => {
  if (p[1] + p[2] < 2) return bodyPaint(p, n)
  const head = smooth(-0.24, -0.06, headIn(...p)[2])
  return head === 0 ? bodyPaint(p, n) : head === 1 ? headPaint(p, n) : mix(bodyPaint(p, n), headPaint(p, n), head)
}

// ---------------------------------------------------------------- what is laid on the flesh

const key = (p) => p.map(Math.fround).join()

/** A statue that remembers which bones hold the points that do not simply follow the flesh under them. */
class Dragon extends Statue {
  pins = new Map()

  pin(points, bones) {
    for (const p of points) this.pins.set(key(p), typeof bones === 'function' ? bones(p) : bones)
  }

  /** Rows of points, smooth from one to the next; `out` says, for a point, which way is outside. */
  sheet(name, rows, colors, out) {
    const wide = rows[0].length
    const points = rows.flat()
    const normals = points.map(() => [0, 0, 0])
    const faces = []
    for (let i = 0; i + 1 < rows.length; i++) for (let j = 0; j + 1 < wide; j++) {
      const a = i * wide + j
      const n = cross(sub(points[a + wide + 1], points[a]), sub(points[a + wide], points[a + 1]))
      for (const k of [a, a + 1, a + wide, a + wide + 1]) normals[k] = add(normals[k], n)
      faces.push([a, a + 1, a + wide + 1], [a, a + wide + 1, a + wide])
    }
    const side = normals.reduce((sum, n, k) => sum + dot(n, out(Math.floor(k / wide), k % wide)), 0) < 0 ? -1 : 1
    this.put(name, points, normals.map((n) => mul(unit(n), side)), colors.flat(), faces)
  }

  /** Closed rings, one after the other, all held by the same bones. */
  tube(name, rings, color, bones) {
    this.loft(name, rings, color)
    this.pin([...rings.flat(), ...[rings[0], rings.at(-1)].map((ring) => mul(ring.reduce((a, b) => add(a, b)), 1 / ring.length))], bones)
  }

  /**
   * A horn, a claw or a spine: from `at` towards `go`, bent towards `bend`. It is `flat`
   * times wider along `keel`. It never bends: all of it follows the bones of its root.
   */
  horn(name, { at, go, long, r, bend = [0, 0, 0], keel = [0, 0, 1], flat = 1, colors = HORN, steps = 4, round = 6, taper = 0.85, rings = 0, floor = false, bones }) {
    const dir = unit(go)
    const [a, b, c] = [add(at, dir, -r * 0.7), add(at, dir, long * 0.55), add(add(at, dir, long * 0.9), bend, long)]
    const list = Array.from({ length: steps + 1 }, (_, i) => {
      const t = i / steps
      const o = mix(mix(a, b, t), mix(b, c, t), t)
      const along = unit(mix(sub(b, a), sub(c, b), t))
      const u = across(keel, along)
      const v = cross(along, u)
      const thick = r * Math.max((1 - t) ** taper, 0.02) * (rings ? 1 + 0.09 * Math.sin(t * rings * Math.PI * 2) * (1 - t) : 1)
      return Array.from({ length: round }, (_, j) => {
        const turn = (j / round) * Math.PI * 2
        const p = add(add(o, u, Math.cos(turn) * flat * thick), v, Math.sin(turn) * thick)
        return floor ? [p[0], Math.max(p[1], 0.001), p[2]] : p
      })
    })
    this.tube(name, list, (t, v) => {
      const groove = rings ? 0.84 + 0.16 * Math.sin(t * rings * Math.PI * 2 + 0.6) * (1 - t) : 1
      // Lighter along the ridges.
      return mul(mix(ramp(colors, t), CREAM, Math.abs(Math.cos(v * Math.PI * 2)) ** 6 * 0.3 * smooth(0.1, 0.4, t)), groove * (0.9 + 0.2 * hash(v * 9, at[0], at[2])))
    }, bones ?? follow(at))
  }
}

/** The left one, then the right one: `x` is mirrored by `flip`. */
const both = (draw) => {
  for (const side of [1, -1]) draw((p) => [p[0] * side, p[1], p[2]], side)
}
const mirrored = (bones, side) => (side > 0 ? bones : bones.map(([name, pull]) => [name.replace(/\.L$/, '.R'), pull]))

/** A line inside the body, from which its surface is looked for all around: `turn` 0 is towards `zero`, 90° towards `quarter`. */
function axis(points, field, far, zero, quarter) {
  const curve = new THREE.CatmullRomCurve3(points.map((p) => new THREE.Vector3(...p)), false, 'centripetal')
  return (s, turn) => {
    const o = curve.getPointAt(clamp(s)).toArray()
    const t = curve.getTangentAt(clamp(s)).toArray()
    const u = across(zero, t)
    const v = cross(t, u)
    const out = add(mul(u, Math.cos(turn)), v, Math.sin(turn) * Math.sign(dot(v, quarter)))
    let at = 0.01
    for (let i = 0; i < 40 && at < far; i++) {
      const d = field(...add(o, out, at))
      if (d > -0.002) break
      at -= d * 0.9
    }
    return { o, t, out, depth: Math.min(at, far), on: (lift = 0) => add(o, out, Math.min(at, far) + lift) }
  }
}

const US = [0, 0.32, 0.66, 0.9, 1]
const VS = [-1, -0.62, 0, 0.62, 1]
/**
 * A plate of armour. It begins under the one before it, rises towards its free edge and
 * ends in a chipped point. `s` and `turn` are its limits on the axis `line`. A `soft` one
 * follows all that is under it, until it is that many times as far as usual.
 */
function plate(statue, line, { s, turn, point = 0.45, lift = 0.04, seed = 0, color, bend = 0, first = false, soft = 0, flip = (p) => p, bones }) {
  const chip = VS.map((v, j) => (Math.abs(v) > 0.93 ? 0 : (hash(seed, j, 7) - 0.6) * 0.2))
  const rays = US.map((u) => VS.map((v, j) => {
    const end = 1 + point * (0.5 - Math.abs(v) ** 1.25) + chip[j]
    const at = lerp(s[0], s[1], u * lerp(1, end, u)) + bend * v * u * (s[1] - s[0])
    return line(at, (turn[0] + turn[1]) / 2 + (v * lerp(1, 0.84, u * u) * (turn[1] - turn[0])) / 2)
  }))
  // Where a ray slips into a limb it goes too far: the plate stays on the body.
  const usual = rays.flat().map((ray) => ray.depth).sort((a, b) => a - b)[12]
  const depths = rays.map((row) => row.map(({ depth }) => Math.min(depth, usual * (soft || 1.25))))
  // Bone does not follow every muscle under it: it stays stiff.
  const stiff = depths.map((row, i) => row.map((d, j) => {
    const near = [depths[i - 1]?.[j], depths[i + 1]?.[j], row[j - 1], row[j + 1]].filter((x) => x !== undefined)
    return soft ? d : Math.max(d, near.reduce((a, b) => a + b) / near.length)
  }))
  const rows = rays.map((row, i) => row.map(({ o, out }, j) => {
    const [u, v] = [US[i], Math.abs(VS[j])]
    const rise = first ? smooth(0, 0.32, u) * 1.2 - 0.2 : 1
    const bevel = Math.max(u === 1 ? 1 : 0, v === 1 ? 1 : 0)
    return flip(add(o, out, stiff[i][j] + rise * lift * (0.2 + 0.8 * u ** 0.8 + (v === 0 ? 0.3 * u : 0)) - lift * 0.45 * bevel))
  }))
  const tone = 0.88 + 0.24 * hash(seed, 3, 1)
  const paint = rows.map((row, i) => row.map((p, j) => {
    const [u, v] = [US[i], Math.abs(VS[j])]
    let c = mix(color(u, VS[j]), CREAM, u === 1 || v === 1 ? 0.45 : 0)
    if (!first) c = mix(mul(mix(c, HIDE, 0.75), 0.42), c, smooth(0.05, 0.85, u))
    return mul(c, tone * (0.86 + 0.28 * noise(p[0] * 16, p[1] * 6, p[2] * 16)))
  }))
  const ways = rays.map((row) => row.map(({ out }) => flip(out)))
  statue.sheet('plates', rows, paint, (i, j) => ways[i][j])
  // The thickness of the border, dark as what is under it.
  const border = [[0, 0], [1, 0], [2, 0], [3, 0], [4, 0], [4, 1], [4, 2], [4, 3], [4, 4], [3, 4], [2, 4], [1, 4], [0, 4]]
  const rim = border.map(([i, j]) => rows[i][j])
  const root = border.map(([i, j]) => flip(rays[i][j].on(-0.02)))
  statue.sheet('plates', [rim, root], [border.map(([i, j]) => mix(mul(paint[i][j], 0.6), BLOOD, 0.35)), root.map(() => PITCH)], (_, k) => sub(rim[k], rows[2][2]))
  statue.pin([...rows.flat(), ...root], bones ?? follow)
}

// ---------------------------------------------------------------- back, belly and tail

const SPINE = [
  [0, 1.44, 0.84], [0, 1.3, 0.74], [0, 1.14, 0.58], [0, 1.0, 0.38], [0, 0.93, 0.12], [0, 0.9, -0.15], [0, 0.87, -0.45], [0, 0.8, -0.66],
  [0, 0.66, -0.88], [0, 0.45, -1.15], [0, 0.3, -1.44], [0, 0.24, -1.73], [0, 0.29, -2.02], [0, 0.48, -2.33],
]

function dressBody(statue) {
  const line = axis(SPINE, trunk, 0.5, [0, 1, 0], [1, 0, 0])
  const coat = (s, low) => (u, v) => {
    const red = smooth(0.4, 0.78, s)
    let c = mix(IVORY, CREAM, smooth(0.3, 0.9, u) * 0.5 * (1 - low))
    c = mix(c, BONE, low * 0.55 + 0.25 * Math.abs(v))
    c = mix(c, RED, clamp(red * (0.4 + 0.75 * (1 - u)), 0, 0.95))
    return mix(c, CORAL, red * smooth(0.45, 0.95, u) * 0.5)
  }
  const bones = followTrunk
  for (let s = 0.02, step = 0.04, i = 0; s < 0.93; s += step, i++) {
    step = lerp(lerp(0.036, 0.047, smooth(0.05, 0.2, s)), 0.027, smooth(0.45, 0.95, s))
    const tail = smooth(0.44, 0.58, s)
    const lift = lerp(lerp(0.03, 0.046, smooth(0.05, 0.2, s)), 0.017, smooth(0.42, 0.9, s))
    const span = [s - step * 0.3, s + step * 1.25]
    plate(statue, line, { s: span, turn: [-0.5, 0.5].map((t) => t * lerp(1, 1.4, tail)), lift: lift * 1.1, seed: i * 10 + 1, color: coat(s, 0), bones })
    for (const side of [1, -1]) {
      const seed = i * 10 + (side > 0 ? 2 : 3)
      plate(statue, line, { s: span.map((x) => x + step * 0.3), turn: [lerp(0.42, 0.6, tail) * side, lerp(1.14, 1.6, tail) * side], lift, seed, point: 0.6, color: coat(s, 0.25), bend: 0.25 * side, bones })
      // The big plates that hang on the ribs.
      if (s < 0.45) plate(statue, line, { s: span.map((x) => x + step * 0.5), turn: [1.02 * side, lerp(1.75, 1.45, smooth(0.2, 0.4, s)) * side], lift: lift * 0.85, seed: seed + 4, point: 0.7, color: coat(s, 0.65), bend: 0.4 * side, bones })
    }
  }
  // Wide scutes from the throat to between the legs.
  const under = axis([[0, 1.4, 0.86], [0, 1.2, 0.7], [0, 1.0, 0.5], [0, 0.88, 0.24], [0, 0.85, -0.1], [0, 0.86, -0.5]], trunk, 0.5, [0, -0.6, 0.8], [1, 0, 0])
  for (let i = 0; i < 11; i++) {
    const s = 0.02 + i * 0.088
    const wide = lerp(0.72, 0.62, s)
    plate(statue, under, { s: [s - 0.03, s + 0.108], turn: [-wide, wide], lift: 0.026, point: 0.25, soft: 2, seed: 400 + i, color: (u, v) => mix(mix(BONE, IVORY, 0.35 + 0.4 * u), MAUVE, 0.45 * Math.abs(v)), bones })
  }

  const spine = (s, turn, long, more) => {
    const { t, out, on } = line(s, turn)
    const at = on(0.012)
    statue.horn('horns', { at, go: add(mul(out, more.up ?? 1), t, more.back ?? 0.55), bend: mul(t, 0.24), long, r: long * 0.18, flat: 2.1, keel: t, colors: s < 0.1 ? HORN : FIN, bones: bones(at), ...more })
  }
  // The crest: one huge spine on the shoulders, then smaller and smaller ones.
  const crest = [
    [0.03, 0.13], [0.07, 0.17], [0.115, 0.22], [0.165, 0.28], [0.222, 0.4], [0.28, 0.3], [0.335, 0.23], [0.385, 0.2], [0.435, 0.22],
    [0.485, 0.2], [0.535, 0.19], [0.585, 0.17], [0.635, 0.16], [0.685, 0.14], [0.735, 0.125], [0.785, 0.11], [0.835, 0.095], [0.88, 0.09], [0.925, 0.085],
  ]
  crest.forEach(([s, long], i) => spine(s, i % 2 ? 0.07 : -0.05, long, {}))
  for (const side of [1, -1]) {
    // Red blades on the flanks, behind the wings, and on the end of the tail.
    for (const [s, turn, long] of [[0.485, 0.92, 0.21],[0.545, 1, 0.16], [0.605, 1.05, 0.13]]) spine(s, turn * side, long, { back: 1.15, r: long * 0.14, flat: 2.4 })
    for (const [s, long] of [[0.83, 0.15], [0.88, 0.2], [0.925, 0.17]]) spine(s, 1.35 * side, long, { back: 0.9, r: long * 0.15, flat: 2.2 })
    // The collar behind the head.
    for (const [s, turn, long] of [[0.045, 0.75, 0.19], [0.05, 1.35, 0.16], [0.105, 0.72, 0.17], [0.11, 1.3, 0.15]]) spine(s, turn * side, long, { back: 0.75, flat: 1.4, bend: [0, 0.2, 0] })
  }
}

// ---------------------------------------------------------------- legs

function dressLeg(statue, name) {
  const [leg, field, isFore] = [name === 'fore' ? FORE : HIND, LIMBS[name], name === 'fore']
  const { root, knee, ankle, palm } = leg
  // `turn` 0 is in front, 90° outside. The upper one begins over the shoulder.
  const upper = axis([add(root, sub(root, knee), 0.35), knee], field, 0.34, [0, 0, 1], [1, 0, 0])
  const lower = axis([knee, ankle], field, 0.26, [0, 0, 1], [1, 0, 0])
  const shell = (pale) => (u, v) => mix(mix(mix(IVORY, CREAM, 0.4 * u), BONE, 0.15 + 0.35 * Math.abs(v)), mix(HIDE, RED, 0.5), clamp(1 - pale + 0.2 * (1 - u)))
  const pale = isFore ? 0.98 : 0.72
  const [thighs, shins] = isFore
    ? [[[0.02, 0.42], [0.3, 0.62], [0.52, 0.82], [0.72, 1]], [[0.04, 0.36], [0.3, 0.6], [0.54, 0.8]]]
    : [[[0.12, 0.5], [0.4, 0.72], [0.62, 0.95]], [[0.02, 0.36], [0.3, 0.62]]]
  both((flip, side) => {
    const bones = (p) => mirrored(follow([Math.abs(p[0]), p[1], p[2]]), side)
    const seeds = 700 + side * 40 + (isFore ? 0 : 100)
    thighs.forEach((s, i) => plate(statue, upper, { s, turn: [0.1 + i * 0.08, 2.4 - i * 0.14], lift: 0.04 - i * 0.004, first: i === 0, seed: seeds + i, point: 0.5, color: shell(pale), flip, bones }))
    shins.forEach((s, i) => plate(statue, lower, { s, turn: [-0.5, 1.4 - i * 0.12], lift: 0.022, seed: seeds + 10 + i, point: 0.55, color: shell(pale - 0.15 - i * 0.22), flip, bones }))
    const horn = (more) => statue.horn('horns', { ...more, at: flip(more.at), go: flip(more.go), keel: flip(more.keel ?? [0, 1, 0]), bones: bones(more.at) })
    // Spurs behind the elbow, or on the heel.
    for (const [s, turn, long] of isFore ? [[0.05, 2.8, 0.2], [0.32, 2.65, 0.13]] : [[0.9, 2.95, 0.16], [0.6, 2.85, 0.1]]) {
      const { t, out, on } = lower(s, turn)
      horn({ at: on(), go: add(out, t, -0.6), bend: [0, 0.18, 0], long, r: long * 0.2, flat: 1.6, keel: t, colors: FIN })
    }
    const hold = [[isFore ? 'fore.3.L' : 'hind.4.L', 1]]
    for (const toe of leg.toes) {
      const [knuckle, tip] = [onToe(leg, toe, 0.145, 0.11), onToe(leg, toe, 0.24, 0.055)]
      const go = unit(sub([tip[0], 0, tip[2]], [knuckle[0], 0, knuckle[2]]))
      statue.horn('horns', { at: flip(tip), go: flip(add(go, [0, 0.2, 0])), bend: [0, -0.36, 0], long: (isFore ? 0.19 : 0.155) * toe[1], r: isFore ? 0.038 : 0.034, flat: 1.3, keel: [0, 1, 0], colors: CLAW, floor: true, taper: 0.7, bones: mirrored(hold, side) })
    }
    if (isFore) statue.horn('horns', { at: flip([palm[0] - 0.1, 0.1, palm[2] - 0.02]), go: flip([-0.8, 0, 0.5]), bend: [0, -0.35, 0.1], long: 0.12, r: 0.032, colors: CLAW, keel: [0, 1, 0], floor: true, bones: mirrored(hold, side) })
  })
}

// ---------------------------------------------------------------- head

function dressHead(statue) {
  const [onHead, onJaw] = [[['head', 1]], [['jaw', 1]]]
  const line = axis([headOut([0, 0, 0.84]), headOut([0, 0, -0.16])], skull, 0.4, [0, 1, 0], [1, 0, 0])
  const bony = (u, v) => mix(mix(IVORY, CREAM, 0.5 * u), BONE, 0.3 * Math.abs(v))
  // The bridge of the nose, the forehead, the crown.
  ;[[0.08, 0.32, 0.72], [0.25, 0.5, 0.7], [0.42, 0.72, 0.62], [0.62, 0.98, 0.62]].forEach(([a, b, wide], i) =>
    plate(statue, line, { s: [a, b], turn: [-wide, wide], lift: 0.017 + i * 0.004, point: 0.4, first: i === 0, seed: 900 + i, color: bony, bones: onHead }))
  // The nape, down to the first plates of the neck.
  const nape = axis([[0, 0, 0.12], [0, -0.03, 0], [0, -0.12, -0.08], [0, -0.26, -0.13]].map(headOut), skull, 0.4, [0, 1, 0.3], [1, 0, 0])
  ;[[0.1, 0.62], [0.42, 1]].forEach((s, i) => {
    for (const turn of [[-0.6, 0.6], [0.45, 1.3], [-1.3, -0.45]]) plate(statue, nape, { s, turn, lift: 0.026, point: 0.5, seed: 930 + i * 3 + turn[0], color: bony, bones: onHead })
  })
  both((flip, side) => {
    plate(statue, line, { s: [0.64, 0.98], turn: [0.58 * side, 1.25 * side], lift: 0.024, point: 0.6, seed: 910 + side, color: bony, bones: onHead })
    plate(statue, line, { s: [0.7, 1], turn: [1.2 * side, 1.95 * side], lift: 0.024, point: 0.6, seed: 915 + side, color: (u, v) => mix(bony(u, v), BONE, 0.45), bones: onHead })
    const horn = (name, at, go, bend, more) => statue.horn(name, {
      ...more, at: headOut(flip(at)), go: headWay(flip(go)), bend: headWay(flip(bend)), long: more.long * BIG, r: more.r * BIG, bones: more.bones ?? onHead,
    })
    // The two great horns, the ones under them, those of the brow, of the cheek and of the jaw.
    horn('horns', [0.15, 0.2, 0.08], [0.95, 0.3, -0.6], [-0.36, 0.34, -0.42], { long: 0.74,r: 0.092, rings: 6, flat: 1.15, steps: 12, round: 8 })
    horn('horns', [0.23, 0.11, -0.06], [0.75, 0.25, -0.9], [0.02, 0.4, -0.05], { long: 0.46, r: 0.062, rings: 4, flat: 1.15, steps: 8 })
    horn('horns', [0.2, 0.215, 0.3], [0.4, 0.7, -0.65], [0, 0.2, -0.1], { long: 0.2, r: 0.045, flat: 1.4 })
    horn('horns', [0.115, 0.17, 0.5], [0.25, 0.8, -0.55], [0, 0.1, -0.15], { long: 0.11, r: 0.03, flat: 1.4 })
    horn('horns', [0.3, -0.03, 0.06], [0.9, 0.05, -0.75], [0, 0.2, -0.1], { long: 0.28, r: 0.05 })
    horn('horns', [0.275, -0.17, 0.02], [0.8, -0.3, -0.75], [0, 0.18, -0.1], { long: 0.2, r: 0.04 })
    for (const [x, z, long] of [[0.15, 0.28, 0.12], [0.12, 0.48, 0.1], [0.07, 0.67, 0.11]]) horn('horns', jawOut([x, -0.1, z]), [0.5, -0.75, -0.55], [0, 0, -0.25], { long, r: long * 0.22, flat: 1.4, colors: FIN, bones: onJaw })

    // The long teeth are at the front.
    for (const [z, long] of [[0.33, 0.07], [0.42, 0.065], [0.51, 0.08], [0.6, 0.085], [0.69, 0.15], [0.765, 0.08]]) {
      const t = (z - 0.02) / 0.82
      horn('teeth', [muzzleWide(t) - 0.026, -0.09 - 0.02 * Math.sin(t * 7), z], [0.12, -1, 0.05], [-0.05, 0, -0.18], { long, r: 0.016 + long * 0.11, colors: TOOTH, flat: 1.25, steps: 3, round: 5 })
    }
    for (const [z, long] of [[0.36, 0.06], [0.45, 0.065], [0.54, 0.075], [0.63, 0.14], [0.695, 0.07]]) {
      const t = (z + 0.05) / 0.78
      horn('teeth', jawOut([jawWide(t) - 0.026, -0.006, z]), [0.14, 1, 0.25], [-0.05, 0, -0.15], { long, r: 0.015 + long * 0.11, colors: TOOTH, flat: 1.2, steps: 3, round: 5, bones: onJaw })
    }

    // The eye: embers around a slit.
    const look = unit(headWay(flip([0.84, 0.18, 0.46])))
    const eye = place(headOut(flip(EYE)), look, [0, 1, 0])
    const [ball, slit] = [0.056 * BIG, place(add(eye.o, look, 0.0015), look, [0, 1, 0])]
    const before = statue.bag('glow').p.length
    statue.dome('glow', eye, ball, ball, (r) => ramp([[0, FLAME], [0.4, hex(0xffa92e)], [0.75, hex(0xff4a1c)], [1, RED]], r), { sides: 10, rows: 3 })
    statue.dome('glow', slit, ball * 0.17, ball * 1.02, () => PITCH, { sides: 6, rows: 3, tall: 4 })
    pinned(statue, 'glow', before, onHead)
  })
  // The horns on the nose.
  for (const [y, z, long] of [[0.1, 0.71, 0.2], [0.14, 0.54, 0.12]]) {
    statue.horn('horns', { at: headOut([0, y, z]), go: headWay([0, 0.9, -0.45]), bend: headWay([0, 0.05, -0.3]), long: long * BIG, r: long * 0.2, flat: 1.7, colors: FIN, bones: onHead })
  }
  // The crest begins on the crown.
  for (const [y, z, long] of [[0.215, 0.12, 0.13], [0.2, -0.06, 0.16], [0.11, -0.2, 0.17]]) {
    statue.horn('horns', { at: headOut([0, y, z]), go: headWay([0, 0.75, -0.75]), bend: headWay([0, 0, -0.2]), long: long * BIG, r: long * 0.2, flat: 1.9, colors: FIN, bones: onHead })
  }
  // Embers deep in the throat.
  const before = statue.bag('glow').p.length
  statue.dome('glow', place(headOut([0, -0.1, 0.12]), headWay([0, -0.5, 1]), [0, 1, 0]), 0.12, 0.07,(r) => ramp([[0, FLAME], [0.45, EMBER], [1, BLOOD]], r), { sides: 10, rows: 3, tall: 0.55 })
  pinned(statue, 'glow', before, onHead)
  // The tongue, with a groove along its middle.
  const rings = Array.from({ length: 7 }, (_, i) => {
    const t = i / 6
    const wide = 0.088 * Math.sqrt(Math.max(1 - t ** 4, 0.01)) * lerp(1, 0.7, t)
    return Array.from({ length: 8 }, (_, j) => {
      const a = (j / 8) * Math.PI * 2
      return headOut(jawOut([Math.cos(a) * wide, 0.016 + 0.024 * Math.sin(t * 2.6) + Math.sin(a) * wide * 0.32 * (j === 2 ? 0.5 : 1), 0.1 + t * 0.48]))
    })
  })
  statue.tube('teeth', rings, (t) => mul(mix(GUM, CORAL, 0.3 * t), lerp(0.4, 1, t)), onJaw)
}

/** Everything put in a bag since `before` is held by `bones`. */
function pinned(statue, name, before, bones) {
  const { p } = statue.bag(name)
  for (let i = before; i < p.length; i += 3) statue.pin([p.slice(i, i + 3)], bones)
}

// ---------------------------------------------------------------- wings

/** The bones of a place along a finger. */
const fingerBones = (i, t) => {
  const tip = smooth(KNUCKLE - 0.09, KNUCKLE + 0.09, t)
  return [[`finger.${i + 1}.L`, 1 - tip], [`tip.${i + 1}.L`, tip]]
}
const mixed = (a, b, t) => [...a.map(([name, pull]) => [name, pull * (1 - t)]), ...b.map(([name, pull]) => [name, pull * t])]

/** Where the skin of the wing ends on the flank. */
const FLANK = [0.15, 0.97, -0.4]
const [COLUMNS, ROWS] = [9, 7]
/** Tears of the border, for each column between two fingers. */
const TEARS = [
  [0, 0.02, 0.05, 0.25, 0.04, 0, 0.03, 0.12, 0.02], [0, 0.03, 0, 0.04, 0.03, 0.3, 0.06, 0, 0.02],
  [0, 0.02, 0.16, 0.03, 0, 0.05, 0.02, 0.2, 0.02], [0, 0.04, 0.02, 0.22, 0.05, 0.02, 0.17, 0.03, 0],
]

/** A place on the skin of the wing: `part` is the finger it begins from, `v` goes to the next one, or to the body. */
function membrane(part, v, t) {
  const next = part + 1 < FINGERS
  const { shoulder, elbow, wrist } = WING
  // It begins from the wrist, and after the last finger from all the arm.
  const start = next ? wrist : v < 0.5 ? mix(wrist, elbow, v * 2) : mix(elbow, shoulder, v * 2 - 1)
  const one = sub(onFinger(part, t, 0), wrist)
  const two = next ? sub(onFinger(part + 1, t, 0), wrist) : mul(sub(FLANK, shoulder), t)
  const p = add(add(start, one, 1 - v), two, v)
  // It hangs between two bones, with folds that go from the arm to the border.
  const free = Math.sin(v * Math.PI)
  const fold = Math.cos(v * Math.PI * 6 + part) * 0.5 + 0.5
  const low = free * t * (0.075 + 0.028 * fold)
  const bones = next
    ? mixed(fingerBones(part, t), fingerBones(part + 1, t), v)
    : mixed([[v < 0.5 ? 'wing.2.L' : 'wing.1.L', 1]], mixed(fingerBones(part, t), followTrunk(p), smooth(0, 0.94, v) * 0.35 + v * 0.65), smooth(0, 0.4, t + smooth(0.8, 1, v)))
  return { p: add(p, WING_UP, -low), fold: free * (fold - 0.5), bones }
}

function wings(statue) {
  const wide = FINGERS * COLUMNS + 1
  const grid = Array.from({ length: ROWS + 1 }, (_, i) => Array.from({ length: wide }, (_, k) => {
    const part = Math.min(Math.floor(k / COLUMNS), FINGERS - 1)
    const j = k - part * COLUMNS
    const v = j / COLUMNS
    // A deep arc between each finger and the next.
    const end = 1 - (part + 1 < FINGERS ? 0.2 : 0.17) * Math.sin(v * Math.PI) ** 0.8 - (TEARS[part][j] ?? 0)
    const t = lerp(part + 1 < FINGERS ? 0.05 : 0, end, i / ROWS)
    return { ...membrane(part, v, t), t, v, edge: i / ROWS, vein: Math.min(j, COLUMNS - j) / COLUMNS }
  }))
  const points = grid.map((row) => row.map(({ p }) => p))
  const normal = (i, k) => {
    const at = (a, b) => points[clamp(a, 0, ROWS)][clamp(b, 0, wide - 1)]
    const n = cross(sub(at(i + 1, k), at(i - 1, k)), sub(at(i, k + 1), at(i, k - 1)))
    return dot(n, WING_UP) < 0 ? mul(unit(n), -1) : unit(n)
  }
  const normals = points.map((row, i) => row.map((_, k) => normal(i, k)))
  // Two holes, where something went through.
  const holes = new Set([[4, 13], [5, 13], [4, 14], [3, 23], [4, 23]].map(([i, k]) => i * wide + k))
  const isSkin = (i, k) => i >= 0 && i < ROWS && k >= 0 && k < wide - 1 && !holes.has(i * wide + k)
  const paint = ({ edge, fold, vein, p }, isTop) => {
    let c = ramp([[0, mul(BLOOD, 0.6)], [0.3, BLOOD], [0.7, mix(BLOOD, RED, 0.75)], [0.93, mix(RED, CORAL, 0.35)], [1, mix(CORAL, CREAM, 0.25)]],edge + (noise(p[0] * 7, p[1] * 7, p[2] * 7) - 0.5) * 0.22)
    c = mul(c, 1 + fold * 0.5)
    // Darker along the bones that hold it.
    c = mix(mix(c, DUSK, 0.45), c, smooth(0, 0.2, vein))
    return isTop ? c : mul(mix(c, HIDE, 0.45), 0.8)
  }
  const { shoulder, elbow, wrist } = WING
  const arms = [
    [axis([shoulder, elbow], LIMBS.wing, 0.2, WING_UP, [0, 0, 1]), [[0.3, 0.66], [0.56, 0.98]]],
    [axis([elbow, wrist], LIMBS.wing, 0.2, WING_UP, [0, 0, 1]), [[0.06, 0.4], [0.32, 0.64], [0.56, 0.88]]],
  ]
  both((flip, side) => {
    const [top, under] = [1, -1].map((way) => points.map((row, i) => row.map((p, k) => flip(add(p, normals[i][k], way * 0.007)))))
    for (const [rows, way] of [[top, 1], [under, -1]]) {
      const faces = []
      for (let i = 0; i < ROWS; i++) for (let k = 0; k < wide - 1; k++) {
        const a = i * wide + k
        if (isSkin(i, k)) faces.push([a, a + 1, a + wide + 1], [a, a + wide + 1, a + wide])
      }
      statue.put('membrane', rows.flat(), normals.flat().map((n) => flip(mul(n, way))), grid.flat().map((one) => paint(one, way > 0)), faces)
      rows.forEach((row, i) => row.forEach((p, k) => statue.pin([p], mirrored(grid[i][k].bones, side))))
    }
    // The thickness, along the border and in the holes.
    for (let i = 0; i < ROWS; i++) for (let k = 0; k < wide - 1; k++) {
      if (!isSkin(i, k)) continue
      for (const [di, dk, a, b] of [[1, 0, [i + 1, k], [i + 1, k + 1]], [-1, 0, [i, k], [i, k + 1]], [0, 1, [i, k + 1], [i + 1, k + 1]], [0, -1, [i, k], [i + 1, k]]]) {
        if (isSkin(i + di, k + dk)) continue
        const four = [top[a[0]][a[1]], top[b[0]][b[1]], under[b[0]][b[1]], under[a[0]][a[1]]]
        const middle = mul(four.reduce((x, y) => add(x, y)), 0.25)
        const inside = mul([top[i][k], top[i + 1][k + 1]].reduce((x, y) => add(x, y)), 0.5)
        const out = unit(sub(middle, inside))
        statue.put('membrane', four, four.map(() => out), four.map(() => mix(CORAL, CREAM, 0.3)), [[0, 1, 2], [0, 2, 3]])
      }
    }

    for (let f = 0; f < FINGERS; f++) {
      const thick = 0.04 - f * 0.003
      const steps = 9
      const line = way(Array.from({ length: 7 }, (_, i) => onFinger(f, lerp(-0.02, 1.07, i / 6), 0.008)), steps)
      const rings = line.map(({ u, p, t }) => {
        const knuckle = Math.exp(-(((u - 0.5) / 0.07) ** 2)) * 0.35
        const r = thick * Math.max(0.03, (1 - u) ** 0.55 * (1 + knuckle))
        const out = across(WING_UP, t)
        const aside = cross(t, out)
        return Array.from({ length: 6 }, (_, j) => add(add(p, out, Math.sin((j / 6) * Math.PI * 2) * r * 1.15), aside, Math.cos((j / 6) * Math.PI * 2) * r))
      })
      const colors = [[0, BONE], [0.4, mix(MAUVE, RED, 0.4)], [0.5, BONE], [0.6, mix(BLOOD, MAUVE, 0.4)], [0.86, BLOOD], [0.95, BONE], [1, CREAM]]
      statue.loft('horns', rings.map((ring) => ring.map(flip)), (u, v) => mul(ramp(colors, u), 0.92 + 0.16 * hash(f, Math.round(v * 6), Math.round(u * 9))))
      rings.forEach((ring, i) => statue.pin([...ring, mul(ring.reduce((a, b) => add(a, b)), 1 / 6)].map(flip), mirrored(fingerBones(f, lerp(-0.02, 1.07, i / steps)), side)))
    }
    // Plates over the arm; `turn` 0 is its upper side.
    for (const [line, spans] of arms) {
      spans.forEach((s, i) => plate(statue, line, {
        s, turn: [-1.2, 1.05], lift: 0.015, point: 0.45, soft: 1.15, first: i === 0, seed: 1000 + i + side * 7 + spans.length * 20,color: (u, v) => mix(mix(IVORY, CREAM, 0.4 * u), BONE, 0.2 + 0.4 * Math.abs(v)), flip,
        bones: (p) => mirrored(follow([Math.abs(p[0]), p[1], p[2]]), side),
      }))
    }
    // The hooks on the wrist, the highest point of the wing, and on the elbow.
    const hook = (more) => statue.horn('horns', { ...more, at: flip(more.at), go: flip(more.go), bend: flip(more.bend), keel: flip([0, 0, 1]), bones: [[side > 0 ? 'wing.2.L' : 'wing.2.R', 1]] })
    hook({ at: add(WING.wrist, [0, 0.03, 0.03]), go: [0.2, 0.75, 0.8], bend: [0.1, 0.1, -0.35], long: 0.26, r: 0.05, flat: 1.2, steps: 6 })
    hook({ at: add(WING.wrist, [0.05, 0.02, 0.03]), go: [0.8, 0.45, 0.7], bend: [0, 0, -0.3], long: 0.15, r: 0.034, flat: 1.2 })
    hook({ at: add(WING.elbow, [0, 0.03, -0.05]), go: [0.1, 0.5, -0.9], bend: [0, 0.2, 0], long: 0.15, r: 0.036, flat: 1.4, colors: FIN })
  })
}

// ---------------------------------------------------------------- all of it

/** The skin is sculpted in two pieces, finer on the head. They are one where they meet, across the neck. */
const SEAM = 2.09
const LAP = 0.03

function skin(statue) {
  const [rough, fine] = [0.028, 0.0135]
  statue.sculpt('hide', (x, y, z) => Math.max(whole(x, y, z), (y + z - SEAM) * 0.7071), [
    [-0.98, rough * 1.25, -0.5, rough, 0.5, rough * 1.25, 0.98],
    [-0.04, rough * 0.8, 0.2, rough, 1.72],
    [-2.4, rough, 0.95],
  ], skinPaint)
  statue.sculpt('hide', (x, y, z) => Math.max(whole(x, y, z), (SEAM - LAP - y - z) * 0.7071), [
    [-0.36, fine, 0.36], [1.12, fine, 1.88], [0.48, fine * 1.25, 1.1, fine, 1.8],
  ], skinPaint)
}

export function dragon() {
  const statue = new Dragon()
  skin(statue)
  dressBody(statue)
  dressLeg(statue, 'fore')
  dressLeg(statue, 'hind')
  dressHead(statue)
  wings(statue)
  finish(statue)
  const group = new THREE.Group()
  group.name = 'dragon'
  for (const [name, bag] of Object.entries(statue.bags)) {
    const mesh = new THREE.Mesh(shape(bag), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.75, side: THREE.DoubleSide }))
    mesh.name = name
    group.add(mesh)
  }
  group.userData.follow = (p) => statue.pins.get(key(p)) ?? follow(p)
  return group
}
