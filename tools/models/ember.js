/**
 * The molten spider of `docs/designs/reference.png`: a furnace on eight legs, its core
 * open between plates of slag with glowing edges. Looks at +Z, 1.75 wide, feet at y 0.
 *
 * The colours have four numbers, as `look.js` wants them: the alpha is the paint
 * (0.5 light, 0.9 stone, 1 brush). Without `look.js` it wears a material of its own.
 */
import * as THREE from 'three'

const WIDTH = 1.75
const [GLOW, STONE, BRUSH] = [0.5, 0.9, 1]

const { clamp, lerp, smoothstep, degToRad } = THREE.MathUtils
const vec = (x, y, z) => new THREE.Vector3(x, y, z)
const hex = (value) => new THREE.Color(value)
const mix = (a, b, t) => a.clone().lerp(b, clamp(t, 0, 1))

const INK = hex(0x21151b)
const DUSK = hex(0x3b2636)
const FLESH = hex(0x4e1b19)
const BLOOD = hex(0x8e2a1c)
const RIM = hex(0xd04a22)
const HOT = hex(0xff7a20)
const FIRE = hex(0xff9d1e)
const SUN = hex(0xffdc58)
const SLAG = hex(0x57433f)
const ASH = hex(0x8c7266)
const BONE = hex(0xf0c49a)

// ---------------------------------------------------------------- noise

function hash(x, y, z) {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2147483647 - 1274126177)
  h = Math.imul(h ^ (h >>> 13), 1274126177)
  return ((h ^ (h >>> 16)) >>> 0) / 4294967295
}

/** Smooth noise from -1 to 1. */
function noise(x, y, z) {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  const ease = (t) => t * t * (3 - 2 * t)
  const [u, v, w] = [ease(x - i), ease(y - j), ease(z - k)]
  const row = (b, c) => lerp(hash(i, j + b, k + c), hash(i + 1, j + b, k + c), u)
  return lerp(lerp(row(0, 0), row(1, 0), v), lerp(row(0, 1), row(1, 1), v), w) * 2 - 1
}

// ---------------------------------------------------------------- the body

const CENTRE = vec(0, 0.5, -0.06)
const RADII = vec(0.38, 0.29, 0.45)
/** The core, on the map of the back: its middle and its half sizes. */
const CORE = { v: 0.2, wide: 0.38, long: 0.45 }

/** The map of the back: (0, 0) is its top, v goes to the front, 1 away is the side. */
function back(u, v, lift = 0) {
  const far = Math.hypot(u, v)
  const angle = (far * Math.PI) / 2
  const flat = far < 1e-6 ? 0 : Math.sin(angle) / far
  const way = vec(u * flat, Math.cos(angle), v * flat)
  const normal = way.clone().divide(RADII).normalize()
  return { place: way.multiply(RADII).add(CENTRE).addScaledVector(normal, lift), normal }
}

/** The same map, but around the core: angle 0 is the front, s from its edge (0) to the belly (1). */
function around(angle, s, lift = 0) {
  const [x, z] = [Math.sin(angle), Math.cos(angle)]
  return back(lerp(x * CORE.wide, x * 1.24, s), lerp(CORE.v + z * CORE.long, z * 1.24, s), lift)
}

const HEART = back(0, CORE.v, 0.05).place

// ---------------------------------------------------------------- the pieces

/** Collects triangles, then gives them normals, chips and paint. */
class Piece {
  constructor(kind, { chips = 0.004, crease = 38 } = {}) {
    Object.assign(this, { kind, chips, crease, places: [], colors: [] })
  }

  corner({ place, color }) {
    this.places.push(place)
    this.colors.push(color)
  }

  /** Closes the space between rings of as many points, and both of the ends. */
  rings(rings) {
    const middle = (ring) => ({
      place: ring.reduce((sum, { place }) => sum.add(place), vec(0, 0, 0)).divideScalar(ring.length),
      color: ring.reduce((sum, { color }) => sum.add(color), hex(0)).multiplyScalar(1 / ring.length),
    })
    const count = rings[0].length
    const [first, last] = [rings[0], rings.at(-1)]
    const [start, end] = [first.middle ?? middle(first), last.middle ?? middle(last)]
    for (let k = 0; k < count; k++) {
      const next = (k + 1) % count
      for (const one of [start, first[next], first[k], end, last[k], last[next]]) this.corner(one)
      for (let i = 0; i + 1 < rings.length; i++) {
        const [a, b, c, d] = [rings[i][k], rings[i + 1][k], rings[i + 1][next], rings[i][next]]
        for (const one of [a, d, b, b, d, c]) this.corner(one)
      }
    }
    return this
  }

  /** Adds itself to the lists of a mesh. */
  into({ position, normal, color, heat }) {
    const { chips, kind } = this
    const places = this.places.map(({ x, y, z }) => vec(
      x + noise(x * 19, y * 19, z * 19 + 7) * chips,
      y + noise(x * 19 + 31, y * 19, z * 19) * chips,
      z + noise(x * 19, y * 19 + 53, z * 19) * chips,
    ))
    const colors = this.colors.slice()
    // Every piece is closed: where its volume is negative it is inside out.
    const volume = places.reduce((sum, a, i) => (i % 3 ? sum : sum + a.dot(places[i + 1].clone().cross(places[i + 2]))), 0)
    if (volume < 0) {
      for (let i = 0; i < places.length; i += 3) {
        ;[places[i + 1], places[i + 2]] = [places[i + 2], places[i + 1]]
        ;[colors[i + 1], colors[i + 2]] = [colors[i + 2], colors[i + 1]]
      }
    }

    // Smooth where the faces nearly agree, sharp elsewhere.
    const faces = []
    const meeting = new Map()
    const key = ({ x, y, z }) => `${Math.round(x * 2e4)},${Math.round(y * 2e4)},${Math.round(z * 2e4)}`
    for (let i = 0; i < places.length; i += 3) {
      const [a, b, c] = places.slice(i, i + 3)
      const area = b.clone().sub(a).cross(c.clone().sub(a))
      const size = area.length()
      if (size < 1e-9) continue
      const face = { i, area, way: area.clone().divideScalar(size), keys: [a, b, c].map(key) }
      faces.push(face)
      for (const at of face.keys) meeting.get(at)?.push(face) ?? meeting.set(at, [face])
    }
    const limit = Math.cos(degToRad(this.crease))
    for (const { i, way, keys } of faces) {
      keys.forEach((at, n) => {
        const sum = vec(0, 0, 0)
        for (const other of meeting.get(at)) if (other.way.dot(way) >= limit) sum.add(other.area)
        sum.normalize()
        const place = places[i + n]
        const { paint, warmth } = kind === GLOW ? { paint: colors[i + n], warmth: 1 } : shade(colors[i + n], place, sum)
        position.push(place.x, place.y, place.z)
        normal.push(sum.x, sum.y, sum.z)
        color.push(paint.r, paint.g, paint.b, kind)
        heat.push(warmth)
      })
    }
  }
}

/** What a painter adds by hand: warm lights, violet shadows, the fire on what is near. */
function shade(color, place, normal) {
  const { x, y, z } = place
  const paint = color.clone()
  const patch = noise(x * 9, y * 9, z * 9) * 0.6 + noise(x * 27, y * 27, z * 27) * 0.4
  paint.multiplyScalar(1 + patch * 0.24)
  paint.lerp(DUSK, clamp(-normal.y, 0, 1) * 0.45)
  paint.multiplyScalar(lerp(0.66, 1.1, smoothstep(y, 0, 0.62)) * (1 + 0.16 * normal.y))
  const way = HEART.clone().sub(place)
  const far = way.length()
  const near = Math.exp(-((far / 0.3) ** 2)) * (0.35 + 0.65 * clamp(way.dot(normal) / Math.max(far, 1e-4) + 0.35, 0, 1))
  paint.add(HOT.clone().multiplyScalar(near * 0.34))
  // Only what is already red shines by itself.
  const red = clamp((color.r - color.b * 2.2 - 0.12) * 1.5, 0, 1)
  return { paint, warmth: clamp(red * 0.55 + near * 0.2, 0, 1) }
}

/** A value along a list of them. */
function along(list, t) {
  const at = clamp(t, 0, 1) * (list.length - 1)
  const i = Math.min(Math.floor(at), list.length - 2)
  return lerp(list[i], list[i + 1], at - i)
}

/**
 * A shape that runs along a curve. `side` is where the first number of the section
 * goes; the second goes to `side` x the curve.
 */
function loft({ path, side, section, wide, high, steps = 8, paint, kind = BRUSH, ...rest }) {
  const curve = new THREE.CatmullRomCurve3(path, false, 'centripetal')
  const at = (t, a, b) => {
    const way = curve.getTangent(t)
    const across = side.clone().addScaledVector(way, -side.dot(way)).normalize()
    const up = across.clone().cross(way)
    return curve.getPoint(t).addScaledVector(across, a * along(wide, t)).addScaledVector(up, b * along(high, t))
  }
  const rings = Array.from({ length: steps + 1 }, (_, i) => {
    const t = i / steps
    return section.map(([a, b], k) => ({ place: at(t, a, b), color: paint(t, k, a, b) }))
  })
  return { piece: new Piece(kind, rest).rings(rings), at }
}

function ball(place, size, paint, kind = GLOW) {
  const rings = []
  for (let i = 1; i < 6; i++) {
    const [y, r] = [Math.cos((i / 6) * Math.PI), Math.sin((i / 6) * Math.PI)]
    rings.push(Array.from({ length: 10 }, (_, k) => {
      const angle = (k / 10) * Math.PI * 2
      return { place: vec(Math.cos(angle) * r, y, Math.sin(angle) * r).multiplyScalar(size).add(place), color: paint(y) }
    }))
  }
  rings[0].middle = { place: place.clone().add(vec(0, size, 0)), color: paint(1) }
  rings.at(-1).middle = { place: place.clone().add(vec(0, -size, 0)), color: paint(-1) }
  return new Piece(kind, { chips: size * 0.08, crease: 60 }).rings(rings)
}

/** Limbs: eight sides, a little taller than wide. */
const LIMB = [[1, 0], [0.7, 0.7], [0, 1], [-0.7, 0.7], [-1, 0], [-0.7, -0.75], [0, -1], [0.7, -0.75]]
/** A shell over a limb: its lips are the first two and the last two outer points. */
const SHELL = [[-1, -0.5], [-1.02, -0.3], [-0.94, -0.08], [-0.76, 0.5], [-0.12, 0.94], [0.12, 0.94], [0.76, 0.5], [0.94, -0.08], [1.02, -0.3], [1, -0.5], [0.72, -0.34], [0, 0.3], [-0.72, -0.34]]
/** A blade: two edges, a keel on each face. */
const BLADE = [[-1, 0], [-0.8, 0.16], [-0.14, 0.92], [0.14, 0.92], [0.8, 0.16], [1, 0], [0.75, -0.2], [0, -0.7], [-0.75, -0.2]]

/** The paint of a shell: slag on the back, embers on the lips and at the ends. */
function shellPaint(tone, glow = 0) {
  return (t, k) => {
    if (k > 9) return INK
    const lip = mix(RIM, HOT, glow)
    if (k < 2 || k > 7) return k === 0 || k === 9 ? mix(BLOOD, lip, 0.35) : lip
    const end = Math.max(smoothstep(t, 0.84, 1), 1 - smoothstep(t, 0, 0.12))
    const face = k === 4 || k === 5 ? mix(SLAG, ASH, 0.8) : mix(INK, SLAG, k === 2 || k === 7 ? 0.45 : 0.85)
    // Worn in steps along the limb, with an ember where the slag has split.
    const worn = noise(t * 9 + tone * 31, k * 0.55, glow * 17)
    const split = k > 2 && k < 7 ? smoothstep(worn, 0.42, 0.7) * 0.55 : 0
    face.multiplyScalar(tone * (1 + Math.min(0, worn) * 0.6))
    return mix(mix(face, BLOOD, split), lip, end * 0.85)
  }
}

// ---------------------------------------------------------------- the plates

const OUTLINE = [[-1, -0.66], [-0.74, -1], [0, -0.92], [0.74, -1], [1, -0.66], [1.02, 0], [0.94, 0.56], [0.56, 0.86], [0, 1.1], [-0.56, 0.86], [-0.94, 0.56], [-1.02, 0]]

/** Size, height and paint of a plate, from below to its middle. */
const STEPS = [
  [0.9, -0.05, INK],
  [1, -0.02, BLOOD],
  [1.01, 0.012, RIM],
  [0.94, 0.031, HOT],
  [0.875, 0.034, ASH],
  [0.8, 0.036, SLAG],
  [0.42, 0.044, SLAG],
]

/** A plate of the back, from `from` to `to` around the core and from `near` to `end` away from it. */
function plate({ from, to, near, end, lift, seed }) {
  const outline = OUTLINE.flatMap(([p, q], i) => {
    const [r, s] = OUTLINE[(i + 1) % OUTLINE.length]
    return [[p, q], [(p + r) / 2, (q + s) / 2]]
  }).map(([p, q], i) => {
    const chip = 1 - Math.max(0, noise(i * 0.83, seed * 5.1, 3)) * 0.13
    return [p * chip, q * chip]
  })
  const tone = 0.86 + (noise(seed * 3.7, 1, 9) + 1) * 0.16
  const spot = (p, q, height) => around(lerp(from, to, (p + 1) / 2), lerp(near, end, (q + 1) / 2), lift + height)
  const rings = STEPS.map(([size, height, color], n) => outline.map(([p, q]) => {
    // A keel along the plate, and an end that lifts from the body.
    const keel = n > 2 ? (1 - Math.min(1, Math.abs(p * size))) * 0.02 : 0
    const flare = Math.max(0, q) ** 2 * 0.024
    const cold = smoothstep(lerp(near, end, (q + 1) / 2), 0.1, 1)
    let paint = color
    if (color === HOT) paint = mix(HOT, RIM, cold * 0.9)
    else if (color === RIM) paint = mix(RIM, BLOOD, cold * 0.45)
    else if (color === SLAG) paint = mix(mix(SLAG, ASH, 0.3 - q * 0.3), FLESH, cold * 0.22).multiplyScalar(tone)
    else if (color === ASH) paint = ASH.clone().multiplyScalar(tone)
    return { place: spot(p * size, q * size, height + keel + flare).place, color: paint }
  }))
  rings[0].middle = { place: spot(0, 0, -0.05).place, color: INK }
  rings.at(-1).middle = { place: spot(0, 0, 0.069).place, color: mix(SLAG, ASH, 0.6).multiplyScalar(tone) }
  return new Piece(STONE, { chips: 0.006, crease: 26 }).rings(rings)
}

function plates() {
  const made = []
  const row = (count, turn, near, end, lift, gap) => {
    const joints = Array.from({ length: count }, (_, i) => turn + ((i + noise(i * 1.7, count, 4) * 0.1) / count) * Math.PI * 2)
    joints.forEach((from, i) => {
      const to = i + 1 < count ? joints[i + 1] : joints[0] + Math.PI * 2
      made.push(plate({ from: from + gap, to: to - gap, near, end: end + noise(i, count, 8) * 0.03, lift, seed: i + count * 10 }))
    })
  }
  row(9, Math.PI / 9, 0.5, 1, 0.004, 0.035)
  row(7, Math.PI / 7, 0.01, 0.56, 0.03, 0.04)
  return made
}

// ---------------------------------------------------------------- the rest of the body

/** What is under the plates: flesh of embers, that shines in the gaps close to the core. */
function flesh() {
  const rings = []
  for (let i = 1; i < 14; i++) {
    const far = (i / 14) * 2
    rings.push(Array.from({ length: 28 }, (_, k) => {
      const angle = (k / 28) * Math.PI * 2
      const { place } = back(Math.sin(angle) * far, Math.cos(angle) * far, -0.012)
      const near = 1 - smoothstep(place.distanceTo(HEART), 0.2, 0.52)
      const vein = Math.max(0, 1 - Math.abs(noise(place.x * 11, place.y * 11, place.z * 11)) * 5)
      const color = mix(mix(FLESH, BLOOD, vein * 0.8), HOT, near * 0.75)
      return { place, color: mix(color, INK, smoothstep(far, 1.2, 1.8) * 0.75) }
    }))
  }
  return new Piece(BRUSH, { chips: 0.014, crease: 30 }).rings(rings)
}

/** The core: lumps of melted rock, white where they are thick, red where the plates hold them. */
function core() {
  const rings = []
  for (let i = 1; i <= 9; i++) {
    const s = i / 9
    rings.push(Array.from({ length: 30 }, (_, k) => {
      const angle = (k / 30) * Math.PI * 2
      const [u, v] = [Math.sin(angle) * s * CORE.wide * 1.06, CORE.v + Math.cos(angle) * s * CORE.long * 1.06]
      const lump = noise(u * 9 + 3, v * 7, 2.5)
      const { place } = back(u, v, 0.074 * (1 - s ** 2.4) + lump * 0.013 * (1 - s))
      return { place, color: molten(s, u, v) }
    }))
  }
  rings[0].middle = { place: back(0, CORE.v, 0.076).place, color: molten(0, 0, CORE.v) }
  rings.at(-1).middle = { place: back(0, CORE.v, -0.1).place, color: BLOOD }
  return new Piece(GLOW, { chips: 0.005, crease: 24 }).rings(rings)
}

function molten(s, u, v) {
  const pool = noise(u * 8 + 1.3, v * 6 + 4.1, 6.2) * 0.75 + noise(u * 19, v * 17, 1.7) * 0.25
  const warm = clamp(1.02 - s * 0.95 + pool * 0.55, 0, 1)
  const deep = mix(hex(0xb8320f), hex(0xf2650f), warm / 0.45)
  return mix(mix(deep, FIRE, (warm - 0.4) / 0.3), SUN, (warm - 0.72) / 0.26)
}

/** Slivers of crust that still float on the core. */
function crust() {
  return [[-0.55, 0.62, 0.1], [2.3, 0.68, 0.12], [3.9, 0.6, 0.09], [1.0, 0.76, 0.08]].map(([angle, far, long], n) => {
    const spot = (s) => back(Math.sin(angle) * s * CORE.wide, CORE.v + Math.cos(angle) * s * CORE.long, 0.074 * (1 - s ** 2.4) + 0.008).place
    const [from, to] = [spot(far + 0.32), spot(far - long * 2)]
    const { normal } = back(Math.sin(angle) * CORE.wide, CORE.v + Math.cos(angle) * CORE.long)
    const way = to.clone().sub(from)
    return loft({
      path: [from, from.clone().lerp(to, 0.5).addScaledVector(normal, 0.012), to],
      side: way.cross(normal).normalize(),
      section: BLADE,
      wide: [0.05, 0.042, 0.004],
      high: [0.026, 0.024, 0.004],
      steps: 5,
      kind: STONE,
      paint: (t, k) => (k === 2 || k === 3 ? mix(ASH, SLAG, t) : k > 5 ? BLOOD : mix(RIM, HOT, t)),
    }).piece
  })
}

/** Angle in degrees, distance from the core, length, width: they are on both sides. */
const THORNS = [
  [48, 0.5, 0.13, 0.036],
  [78, 0.48, 0.2, 0.046],
  [108, 0.46, 0.28, 0.056],
  [138, 0.42, 0.33, 0.06],
  [160, 0.66, 0.27, 0.052],
  [94, 0.86, 0.17, 0.042],
  [126, 0.84, 0.21, 0.048],
]

function thorn(angle, s, long, wide, seed) {
  const { place, normal } = around(degToRad(angle), s, 0.012)
  const out = vec(normal.x, 0, normal.z).normalize()
  const way = normal.clone().multiplyScalar(0.85).add(vec(0, 0.42, -0.3)).normalize()
  way.x += noise(seed, 2, 2) * 0.12
  way.z += noise(seed, 5, 2) * 0.12
  const size = long * (1 + noise(seed, 8, 1) * 0.12)
  const bend = vec(0, 0.2, -0.16).addScaledVector(out, -0.1).multiplyScalar(size)
  const side = way.clone().cross(out).normalize()
  if (side.lengthSq() < 0.5) side.set(1, 0, 0)
  return loft({
    path: [
      place.clone().addScaledVector(way, -0.05),
      place.clone().addScaledVector(way, size * 0.3).addScaledVector(out, size * 0.05),
      place.clone().addScaledVector(way, size * 0.68).addScaledVector(bend, 0.4),
      place.clone().addScaledVector(way, size).add(bend),
    ],
    side,
    section: BLADE,
    wide: [wide * 1.05, wide * 1.18, wide * 0.95, wide * 0.52, 0.002],
    high: [wide * 0.95, wide * 0.9, wide * 0.68, wide * 0.38, 0.002],
    steps: 9,
    kind: STONE,
    crease: 30,
    paint: (t, k) => {
      const tip = smoothstep(t, 0.55, 1)
      if (k === 0 || k === 5) return mix(mix(RIM, HOT, t), BONE, tip * 0.7)
      const face = k === 2 || k === 3 || k === 7 ? mix(SLAG, ASH, 0.85) : mix(SLAG, BLOOD, 0.35)
      return mix(mix(face, RIM, (1 - smoothstep(t, 0.05, 0.28)) * 0.7), BONE, tip)
    },
  }).piece
}

function thorns() {
  const sides = THORNS.flatMap(([angle, ...rest], i) => [thorn(angle, ...rest, i), thorn(-angle, ...rest, i + 20)])
  return [...sides, thorn(180, 0.3, 0.36, 0.064, 41), thorn(180, 0.82, 0.24, 0.054, 42)]
}

// ---------------------------------------------------------------- the head

function head() {
  const made = []
  const skull = loft({
    path: [vec(0, 0.44, 0.26), vec(0, 0.43, 0.42), vec(0, 0.36, 0.58), vec(0, 0.25, 0.7), vec(0, 0.16, 0.755)],
    side: vec(-1, 0, 0),
    section: [[0, 1], [0.42, 0.86], [0.86, 0.42], [1, 0.1], [0.96, -0.08], [0.66, -0.6], [0, -0.76], [-0.66, -0.6], [-0.96, -0.08], [-1, 0.1], [-0.86, 0.42], [-0.42, 0.86]],
    wide: [0.16, 0.2, 0.17, 0.1, 0.03],
    high: [0.12, 0.14, 0.12, 0.075, 0.025],
    steps: 10,
    kind: STONE,
    crease: 28,
    chips: 0.006,
    paint: (t, k) => {
      if (k > 4 && k < 8) return mix(FLESH, INK, 0.4)
      if (k === 3 || k === 4 || k === 8 || k === 9) return mix(BLOOD, RIM, 0.3 + t * 0.7)
      return mix(k === 0 ? ASH : SLAG, HOT, smoothstep(t, 0.8, 1) * 0.75)
    },
  })
  made.push(skull.piece)

  // The crown: a hot plate from the core to the beak.
  made.push(loft({
    path: [skull.at(0.24, 0, 0.86), skull.at(0.45, 0, 1), skull.at(0.66, 0, 1.02), skull.at(0.9, 0, 1.15)],
    side: vec(-1, 0, 0),
    section: SHELL,
    wide: [0.1, 0.125, 0.09, 0.012],
    high: [0.04, 0.05, 0.045, 0.012],
    steps: 14,
    kind: STONE,
    crease: 22,
    chips: 0.009,
    paint: (t, k) => mix(shellPaint(0.9, 0.7)(t, k), RIM, k > 9 ? 0 : 0.6 * (1 - smoothstep(t, 0.05, 0.5))),
  }).piece)

  // Scales down the middle of the crown, one over the other.
  for (const [t, wide] of [[0.62, 0.048], [0.47, 0.066], [0.32, 0.076]]) {
    made.push(loft({
      path: [skull.at(t - 0.1, 0, 1.18), skull.at(t + 0.03, 0, 1.4), skull.at(t + 0.17, 0, 1.52)],
      side: vec(-1, 0, 0),
      section: SHELL,
      wide: [wide * 0.8, wide, wide * 0.7, 0.004],
      high: [0.022, 0.036, 0.028, 0.004],
      steps: 7,
      kind: STONE,
      crease: 24,
      chips: 0.006,
      paint: shellPaint(1.05, 0.6),
    }).piece)
  }

  for (const x of [-1, 1]) {
    // A cheek along each side of the beak.
    made.push(loft({
      path: [vec(x * 0.17, 0.42, 0.36), vec(x * 0.195, 0.385, 0.5), vec(x * 0.14, 0.29, 0.65), vec(x * 0.055, 0.17, 0.765)],
      side: vec(0, 1, 0),
      section: SHELL.map(([a, b]) => [a, b * x]),
      wide: [0.05, 0.068, 0.05, 0.008],
      high: [0.03, 0.036, 0.03, 0.008],
      kind: STONE,
      crease: 28,
      paint: shellPaint(1, 0.35),
    }).piece)

    // Horns over the eyes.
    made.push(loft({
      path: [skull.at(0.36, -x * 0.62, 0.62), skull.at(0.36, -x * 0.9, 1.05), skull.at(0.28, -x * 1.08, 1.75)],
      side: vec(0, 0, 1),
      section: BLADE,
      wide: [0.034, 0.026, 0.002],
      high: [0.024, 0.02, 0.002],
      steps: 5,
      kind: STONE,
      paint: (t, k) => mix(k === 0 || k === 5 ? HOT : mix(BLOOD, SLAG, 0.5), BONE, smoothstep(t, 0.4, 1)),
    }).piece)

    for (const [t, a, b, size] of [[0.52, 0.8, 0.62, 0.023], [0.63, 0.72, 0.74, 0.017], [0.43, 0.98, 0.42, 0.015], [0.72, 0.7, 0.78, 0.012]]) {
      made.push(ball(skull.at(t, -x * a, b), size, (y) => mix(HOT, SUN, 0.5 + y * 0.5)))
    }

    // Fangs that close in front of the beak.
    const root = vec(x * 0.12, 0.31, 0.53)
    made.push(ball(root, 0.052, (y) => mix(BLOOD, RIM, 0.4 + y * 0.4), BRUSH))
    made.push(loft({
      path: [root, vec(x * 0.215, 0.255, 0.63), vec(x * 0.205, 0.155, 0.755), vec(x * 0.12, 0.085, 0.84), vec(x * 0.035, 0.07, 0.865)],
      side: vec(0, 1, 0),
      section: BLADE.map(([a, b]) => [a, b * x]),
      wide: [0.038, 0.056, 0.047, 0.028, 0.002],
      high: [0.034, 0.04, 0.034, 0.02, 0.002],
      steps: 11,
      kind: STONE,
      crease: 30,
      paint: (t, k) => {
        const tip = smoothstep(t, 0.6, 1)
        if (k === 0 || k === 5) return mix(RIM, HOT, tip)
        return mix(k > 5 ? BLOOD : k === 2 || k === 3 ? ASH : SLAG, mix(RIM, BONE, tip), tip * 0.85)
      },
    }).piece)
  }
  return made
}

// ---------------------------------------------------------------- the legs

/** Degrees from the front, how far the foot is, how high the knee, how thick. */
const LEGS = {
  1: [[37, 0.98, 0.66, 1.08], [70, 0.9, 0.62, 1], [106, 0.9, 0.64, 1], [143, 1.02, 0.69, 1.1]],
  '-1': [[42, 0.94, 0.63, 1.08], [76, 0.91, 0.65, 1], [111, 0.91, 0.61, 1], [147, 1, 0.67, 1.1]],
}

function leg(x, [angle, reach, knee, thick]) {
  const [sin, cos] = [Math.sin(degToRad(angle)) * x, Math.cos(degToRad(angle))]
  const hip = vec(sin * 0.27, 0.4, cos * 0.33 + CENTRE.z)
  const way = vec(sin * reach - hip.x, 0, cos * reach + CENTRE.z - hip.z)
  const spot = (far, y) => vec(hip.x + way.x * far, y, hip.z + way.z * far)
  const side = way.clone().cross(vec(0, 1, 0)).normalize()
  const size = (...list) => list.map((one) => one * thick)
  const limb = (_, k, __, b) => mix(FLESH, b > 0 ? BLOOD : INK, Math.abs(b) * 0.65)
  const made = []
  const add = (options) => made.push(loft({ side, ...options }).piece)

  // What moves: hip, thigh and shin, dark and red as cooling iron.
  add({ path: [spot(-0.05, 0.41), spot(0.12, 0.42), spot(0.28, knee * 0.8)], section: LIMB, wide: size(0.066, 0.07, 0.044), high: size(0.066, 0.064, 0.044), steps: 5, paint: limb })
  add({ path: [spot(0.16, knee * 0.7), spot(0.34, knee * 0.9), spot(0.52, knee - 0.02)], section: LIMB, wide: size(0.04, 0.048, 0.042), high: size(0.044, 0.05, 0.042), steps: 5, paint: limb })
  add({ path: [spot(0.5, knee - 0.02), spot(0.72, knee * 0.86), spot(0.88, knee * 0.55), spot(0.925, 0.2)], section: LIMB, wide: size(0.04, 0.04, 0.032, 0.026), high: size(0.04, 0.04, 0.032, 0.026), paint: limb })

  // The armour: a collar on the hip, a shell with a spur on the thigh, a long blade on the shin.
  add({ path: [spot(0.02, 0.475), spot(0.15, 0.49), spot(0.27, knee * 0.86)], section: SHELL, wide: size(0.066, 0.086, 0.05), high: size(0.045, 0.055, 0.035), steps: 6, kind: STONE, crease: 28, paint: shellPaint(0.82, 0.3) })
  add({ path: [spot(0.17, knee * 0.8), spot(0.34, knee * 0.97), spot(0.5, knee + 0.035), spot(0.63, knee + 0.105)], section: SHELL, wide: size(0.05, 0.082, 0.078, 0.004), high: size(0.05, 0.07, 0.056, 0.005), steps: 12, kind: STONE, crease: 20, chips: 0.01, paint: shellPaint(1.06, 0.45) })
  add({ path: [spot(0.55, knee + 0.012), spot(0.74, knee * 0.9), spot(0.905, knee * 0.6), spot(0.97, 0.25), spot(0.985, 0.13)], section: SHELL, wide: size(0.046, 0.082, 0.062, 0.068, 0.044, 0.005), high: size(0.04, 0.066, 0.046, 0.054, 0.036, 0.005), steps: 16, kind: STONE, crease: 20, chips: 0.011, paint: shellPaint(0.98, 0.2) })

  // A thorn on the shin, and the claw that holds the ground.
  add({
    path: [spot(0.84, knee * 0.7), spot(0.93, knee * 0.74), spot(1.0, knee * 0.86)],
    section: BLADE, wide: size(0.026, 0.02, 0.002), high: size(0.03, 0.02, 0.002), steps: 5, kind: STONE,
    paint: (t, k) => mix(k === 0 || k === 5 ? RIM : SLAG, BONE, smoothstep(t, 0.35, 1) * 0.9),
  })
  add({
    path: [spot(0.915, 0.25), spot(0.965, 0.15), spot(0.985, 0.06), spot(0.965, 0)],
    section: BLADE, wide: size(0.034, 0.036, 0.024, 0.003), high: size(0.032, 0.034, 0.022, 0.003), steps: 7, kind: STONE,
    paint: (t, k) => mix(k === 0 || k === 5 ? RIM : k === 2 || k === 3 ? SLAG : BLOOD, INK, smoothstep(t, 0.6, 1) * 0.7),
  })

  // Embers in the joints.
  for (const end of [-1, 1]) made.push(ball(spot(0.52, knee - 0.022).addScaledVector(side, end * 0.03 * thick), 0.027 * thick, (y) => mix(RIM, FIRE, 0.45 + y * 0.45)))
  return made
}

// ---------------------------------------------------------------- the material

/** Strokes of a brush over the painted colours, a warm edge, and the heat of what is red. */
function painted() {
  const material = new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.78, metalness: 0.06 })
  material.name = 'ember-shell'
  material.onBeforeCompile = (shader) => {
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', '#include <common>\nattribute float _heat;\nvarying float vHeat;\nvarying vec3 vRest;')
      .replace('#include <begin_vertex>', '#include <begin_vertex>\nvHeat = _heat;\nvRest = position;')
    shader.fragmentShader = shader.fragmentShader
      .replace('#include <common>', `#include <common>
        varying float vHeat;
        varying vec3 vRest;
        float emberHash(vec3 p) {
          p = fract(p * 0.3183099 + 0.1);
          p *= 17.0;
          return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
        }
        float emberNoise(vec3 p) {
          vec3 i = floor(p);
          vec3 f = fract(p);
          f = f * f * (3.0 - 2.0 * f);
          return mix(
            mix(mix(emberHash(i), emberHash(i + vec3(1, 0, 0)), f.x), mix(emberHash(i + vec3(0, 1, 0)), emberHash(i + vec3(1, 1, 0)), f.x), f.y),
            mix(mix(emberHash(i + vec3(0, 0, 1)), emberHash(i + vec3(1, 0, 1)), f.x), mix(emberHash(i + vec3(0, 1, 1)), emberHash(i + vec3(1, 1, 1)), f.x), f.y),
            f.z);
        }`)
      .replace('#include <color_fragment>', `#include <color_fragment>
        // Long across the body and short along it, as a flat brush leaves them.
        vec3 emberAt = vRest + 0.03 * emberNoise(vRest * 14.0);
        float emberWide = emberNoise(vec3(emberAt.x + emberAt.y, emberAt.y - emberAt.x, emberAt.z) * vec3(16.0, 48.0, 22.0) + 40.0);
        float emberFine = emberNoise(vec3(emberAt.x - emberAt.z, emberAt.y, emberAt.z + emberAt.x) * vec3(110.0, 38.0, 46.0) + 80.0);
        float emberStroke = smoothstep(0.3, 0.7, emberWide) * 0.65 + emberFine * 0.35 - 0.5;
        diffuseColor.rgb *= 1.0 + emberStroke * 0.5;
        diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(0.84, 0.82, 1.16), clamp(-emberStroke, 0.0, 1.0) * 0.8);`)
      .replace('#include <emissivemap_fragment>', `#include <emissivemap_fragment>
        totalEmissiveRadiance += diffuseColor.rgb * vHeat * 0.75;
        float emberEdge = pow(1.0 - clamp(dot(normal, normalize(vViewPosition)), 0.0, 1.0), 3.5);
        totalEmissiveRadiance += emberEdge * (diffuseColor.rgb * 0.5 + vec3(0.05, 0.025, 0.03));`)
  }
  material.customProgramCacheKey = () => 'ember-shell'
  return material
}

function mesh(name, pieces, material) {
  const lists = { position: [], normal: [], color: [], heat: [] }
  for (const piece of pieces) piece.into(lists)
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(lists.position, 3))
  geometry.setAttribute('normal', new THREE.Float32BufferAttribute(lists.normal, 3))
  geometry.setAttribute('color', new THREE.Float32BufferAttribute(lists.color.map((one) => clamp(one, 0, 1)), 4))
  if (material.isMeshStandardMaterial) geometry.setAttribute('_heat', new THREE.Float32BufferAttribute(lists.heat, 1))
  const made = new THREE.Mesh(geometry, material)
  made.name = name
  return made
}

/** The spider, in a still pose. */
export function ember() {
  const legs = [1, -1].flatMap((x) => LEGS[x].flatMap((one) => leg(x, one)))
  const pieces = [flesh(), core(), ...plates(), ...crust(), ...thorns(), ...head(), ...legs]

  const shell = mesh('ember-shell', pieces.filter(({ kind }) => kind !== GLOW), painted())
  shell.castShadow = shell.receiveShadow = true
  const light = new THREE.MeshBasicMaterial({ vertexColors: true, toneMapped: false })
  light.name = 'ember-core'
  const glow = mesh('ember-core', pieces.filter(({ kind }) => kind === GLOW), light)

  // Exactly as wide as asked, in the middle, with the feet on the ground.
  const box = new THREE.Box3()
  for (const { geometry } of [shell, glow]) {
    geometry.computeBoundingBox()
    box.union(geometry.boundingBox)
  }
  const scale = WIDTH / (box.max.x - box.min.x)
  for (const { geometry } of [shell, glow]) {
    geometry.translate(-(box.min.x + box.max.x) / 2, -box.min.y, 0).scale(scale, scale, scale)
    geometry.computeBoundingBox()
    geometry.computeBoundingSphere()
  }

  const group = new THREE.Group()
  group.name = 'ember'
  group.add(shell, glow)
  return group
}
