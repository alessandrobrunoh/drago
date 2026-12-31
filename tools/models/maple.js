/**
 * The red maple of `docs/designs/reference.png`: a dark twisted trunk on gripping roots,
 * and a crown of overlapping pads, coral where the sun falls and crimson underneath.
 *
 * Every leaf is a real one, with lobes, a fold and a droop: no textures, no transparency.
 * The tree is two meshes, wood and leaves. `color` is RGBA, where alpha is the kind of
 * paint of `look.js` (0.7 wood, 1 brush).
 *
 * It stands on y = 0 around the origin, 4.2 tall and 4 at its widest.
 */
import * as THREE from 'three'

const TALL = 4.2
const WIDE = 4
const [WOOD, BRUSH] = [0.7, 1]

const { clamp, lerp, smoothstep } = THREE.MathUtils
const V = (x, y, z) => new THREE.Vector3(x, y, z)
const UP = V(0, 1, 0)

// ---------------------------------------------------------------- chance and noise

function dice(seed) {
  let s = Math.imul(seed + 1, 2654435761) >>> 0
  return (from = 0, to = 1) => {
    s = (s + 0x6d2b79f5) >>> 0
    let h = Math.imul(s ^ (s >>> 15), s | 1)
    h ^= h + Math.imul(h ^ (h >>> 7), h | 61)
    return lerp(from, to, ((h ^ (h >>> 14)) >>> 0) / 4294967296)
  }
}

const hash = (x, y, z) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 873012887)
  h = Math.imul(h ^ (h >>> 13), 1274126177)
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296
}

/** Smooth noise from 0 to 1. */
const noise = (x, y, z) => {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  const ease = (t) => t * t * (3 - 2 * t)
  const [u, v, w] = [ease(x - i), ease(y - j), ease(z - k)]
  const row = (b, c) => lerp(hash(i, j + b, k + c), hash(i + 1, j + b, k + c), u)
  return lerp(lerp(row(0, 0), row(1, 0), v), lerp(row(0, 1), row(1, 1), v), w)
}

// ---------------------------------------------------------------- paint

const tint = (hex) => new THREE.Color(hex).toArray()
const mix = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
/** Colours one after the other: `[at, colour]`. */
const ramp = (stops, t) => {
  for (let i = 1; i < stops.length; i++) {
    const [from, a] = stops[i - 1]
    const [to, b] = stops[i]
    if (t <= to) return mix(a, b, clamp((t - from) / (to - from), 0, 1))
  }
  return stops.at(-1)[1]
}

const BARK = [[0, tint(0x1c1019)], [0.35, tint(0x3d2630)], [0.7, tint(0x68454a)], [1, tint(0xa87362)]]
const LEAF = [
  [0, tint(0x3c0b20)], [0.22, tint(0x6d1029)], [0.42, tint(0xa3192f)],
  [0.62, tint(0xd62f2f)], [0.82, tint(0xf44e38)], [1, tint(0xff7a52)],
]
const GOLD = tint(0xffa24e)

/** The lists of one mesh. */
class Sculpt {
  position = []
  normal = []
  color = []
  index = []

  get count() {
    return this.position.length / 3
  }

  mesh(name, material) {
    const geometry = new THREE.BufferGeometry()
    geometry.setAttribute('position', new THREE.Float32BufferAttribute(this.position, 3))
    geometry.setAttribute('color', new THREE.Float32BufferAttribute(this.color, 4))
    geometry.setIndex(this.index)
    if (this.normal.length) geometry.setAttribute('normal', new THREE.Float32BufferAttribute(this.normal, 3))
    else geometry.computeVertexNormals()
    const made = new THREE.Mesh(geometry, material)
    made.name = name
    made.castShadow = made.receiveShadow = true
    return made
  }
}

// ---------------------------------------------------------------- wood

/**
 * A piece of wood along `points`, closed at its end. Its bark has `ridges` cords that wind
 * `twist` radians around it. `shape(angle, place)` gives how much the outline swells, and
 * how much light its hollows lose.
 */
function limb(wood, points, radius, { sides, rings, ridges, depth = 0.16, twist = 2, light = 0, shape }) {
  const curve = new THREE.CatmullRomCurve3(points, false, 'centripetal')
  const first = wood.count
  const side = V(1, 0, 0)
  const [across, out, at, way] = [V(0, 0, 0), V(0, 0, 0), V(0, 0, 0), V(0, 0, 0)]
  for (let i = 0; i <= rings; i++) {
    const t = i / rings
    curve.getPoint(t, at)
    curve.getTangent(t, way)
    // The frame of the ring before, turned as little as possible.
    side.addScaledVector(way, -side.dot(way))
    if (side.lengthSq() < 1e-4) side.set(0, 0, 1).addScaledVector(way, -way.z)
    side.normalize()
    across.crossVectors(way, side)
    for (let j = 0; j < sides; j++) {
      const angle = (j / sides) * Math.PI * 2
      out.copy(side).multiplyScalar(Math.cos(angle)).addScaledVector(across, Math.sin(angle))
      const r = radius(t)
      const p = out.clone().multiplyScalar(r).add(at)
      const wander = noise(p.x * 5 + 9, p.y * 3, p.z * 5) - 0.5
      // Rounded cords with sharp cracks between them.
      const cord = Math.abs(Math.sin((ridges * angle + twist * t * ridges) / 2 + wander * 2.4))
      const stroke = noise(p.x * 24, p.y * 7, p.z * 24) - 0.5
      const { swell = 0, dark = 0 } = shape?.(angle, p) ?? {}
      p.addScaledVector(out, r * (depth * (Math.sqrt(cord) - 0.7) + wander * 0.3 + stroke * 0.09 + swell))
      // Black cracks, broad planes, and a worn light on the crest of the cords.
      const tone = 0.02 + 0.48 * smoothstep(cord, 0.15, 0.6) + 0.3 * smoothstep(cord, 0.8, 1) + stroke * 0.5 + out.y * 0.18 - out.x * 0.07 + light - dark
      wood.position.push(p.x, Math.max(p.y, 0), p.z)
      wood.color.push(...ramp(BARK, clamp(tone, 0, 1)), WOOD)
      if (i === rings) continue
      const a = first + i * sides + j
      const b = first + i * sides + ((j + 1) % sides)
      wood.index.push(a, b, a + sides, b, b + sides, a + sides)
    }
  }
  const tip = wood.count
  curve.getPoint(1, at).addScaledVector(way, radius(1))
  wood.position.push(at.x, Math.max(at.y, 0), at.z)
  wood.color.push(...BARK[1][1], WOOD)
  for (let j = 0; j < sides; j++) wood.index.push(tip - sides + j, tip - sides + ((j + 1) % sides), tip)
}

/** The trunk goes on as the leader of the crown. Gives back its curve. */
function trunk(wood, random, roots) {
  const sway = () => random(-0.035, 0.035)
  const points = [
    V(0, -0.06, 0), V(0.05, 0.36, 0.03), V(-0.12, 0.82, 0.07), V(0.05, 1.28, -0.05), V(0.15, 1.72, -0.08),
    V(-0.03, 2.3, 0.05), V(0.06, 2.95, 0), V(0, 3.55, 0),
  ].map((p, i) => (i ? p.add(V(sway(), 0, sway())) : p))
  // Knots: how far around, how high and how big.
  const knots = [[random(3.9, 4.9), 0.78, 0.13], [random(1.1, 2.2), 1.12, 0.1], [random(5.6, 6.4), 1.36, 0.09]]
  limb(wood, points, (t) => lerp(0.27, 0.045, t ** 0.72) + 0.03, {
    sides: 60, rings: 52, ridges: 11, depth: 0.27, twist: 3,
    shape: (angle, p) => {
      const low = Math.exp(-Math.max(p.y, 0) / 0.2)
      let swell = low * 0.22
      for (const root of roots) swell += low * 0.6 * Math.max(0, Math.cos(angle - root)) ** 9
      let dark = low * 0.1 + smoothstep(p.y, 1.35, 2.1) * 0.28
      for (const [around, high, big] of knots) {
        const turn = Math.atan2(Math.sin(angle - around), Math.cos(angle - around)) * 0.24
        const far = (turn * turn + (p.y - high) ** 2 * 0.7) / (big * big)
        swell += 0.34 * Math.exp(-far) - 0.52 * Math.exp(-far * 6)
        dark += 0.6 * Math.exp(-far * 5) - 0.16 * Math.exp(-((far - 0.8) ** 2) * 4)
      }
      return { swell, dark }
    },
  })
  return new THREE.CatmullRomCurve3(points, false, 'centripetal')
}

/** A root leaves the trunk, creeps over the ground and sinks in it. Some of them fork. */
function root(wood, random, angle) {
  const reach = random(0.82, 1.18)
  const bend = random(0.09, 0.2) * (random() < 0.5 ? -1 : 1)
  // The outline of the trunk is measured from +X towards -Z.
  const spot = (far, high, aside) => {
    const [c, s] = [Math.cos(angle), -Math.sin(angle)]
    return V(c * far - s * aside, high, s * far + c * aside)
  }
  const points = [
    spot(0.1, 0.5, 0), spot(0.24, 0.24, bend * 0.2), spot(reach * 0.45, 0.1, bend),
    spot(reach * 0.72, 0.07, bend * 0.1), spot(reach, -0.07, -bend * 0.8),
  ]
  const thick = random(0.105, 0.14)
  limb(wood, points, (t) => lerp(thick, 0.022, t ** 0.85), {
    sides: 12, rings: 16, ridges: 4, depth: 0.2, twist: random(1.5, 3), light: 0.04,
  })
  if (random() < 0.6) {
    const fork = [points[2], spot(reach * 0.62, 0.065, bend * 2), spot(reach * 0.85, -0.05, bend * 3.1)]
    limb(wood, fork, (t) => lerp(thick * 0.55, 0.015, t), { sides: 8, rings: 8, ridges: 3, twist: 2, light: 0.04 })
  }
}

/** The branch that carries a pad, and its twigs. */
function branch(wood, random, leader, pad) {
  const far = Math.hypot(pad.at.x, pad.at.z)
  const start = clamp((pad.at.y - 0.42 - far * 0.42) / 3.61, 0.31, 0.93)
  const from = leader.getPoint(start)
  const to = pad.at.clone().addScaledVector(UP, -0.06)
  const aside = V(-pad.at.z, 0, pad.at.x).normalize().multiplyScalar(random(-0.2, 0.2) * far)
  const points = [
    from,
    from.clone().lerp(to, 0.3).add(aside).add(V(0, 0.02, 0)),
    from.clone().lerp(to, 0.66).addScaledVector(aside, -0.6).add(V(0, 0.07 * far, 0)),
    to,
  ]
  const thick = 0.04 + 0.05 * far
  limb(wood, points, (t) => lerp(thick, 0.02, t ** 0.8) * (1 + 0.55 * Math.exp(-t * 10)), {
    sides: 9, rings: 11, ridges: 3, twist: random(2, 4), light: -0.12,
  })
  for (let i = 0; i < 3; i++) {
    const angle = random(0, 0.8) + (i * Math.PI * 2) / 3
    const end = to.clone().add(V(Math.cos(angle) * pad.r * 0.7, random(0.02, 0.12), Math.sin(angle) * pad.r * 0.7))
    const base = points[2].clone().lerp(to, 0.5)
    limb(wood, [base, base.clone().lerp(end, 0.5).add(V(0, 0.06, 0)), end], (t) => lerp(0.022, 0.007, t), {
      sides: 5, rings: 4, ridges: 2, light: -0.15,
    })
  }
}

// ---------------------------------------------------------------- leaves

/** The right half of a leaf one long: x is across, y goes from the stalk to the tip. */
const HALF = [[0.22, 0.02], [0.18, 0.15], [0.42, 0.25], [0.56, 0.52], [0.3, 0.5], [0.31, 0.72], [0.14, 0.74]]
/** Stalk, two points on the middle vein, tip; then the two halves. */
const OUTLINE = [[0, 0], [0, 0.28], [0, 0.56], [0, 1], ...HALF, ...HALF.map(([x, y]) => [-x, y])]
const FACES = [
  [0, 4, 5], [0, 5, 1], [5, 6, 1], [6, 7, 8], [6, 8, 1], [1, 8, 2], [8, 9, 10], [8, 10, 2], [10, 3, 2],
].flatMap(([a, b, c]) => {
  const other = (i) => (i < 4 ? i : i + HALF.length)
  return [a, b, c, other(a), other(c), other(b)]
})

/**
 * One leaf from its stalk `at`, along `way`, with its face to `face`. `dome` is where the
 * foliage around it looks: the light falls on the clump more than on the single leaf.
 */
function leaf(leaves, random, { at, way, face, dome, long, tone, gold = 0 }) {
  const along = way.clone().normalize()
  const side = V(0, 0, 0).crossVectors(along, face).normalize()
  const top = V(0, 0, 0).crossVectors(side, along)
  const fold = random(0.12, 0.42)
  const droop = random(0.1, 0.36)
  const lean = random(-0.12, 0.12)
  const wide = random(0.88, 1.12)
  const first = leaves.count
  const [p, n] = [V(0, 0, 0), V(0, 0, 0)]
  OUTLINE.forEach(([x, y], i) => {
    const across = x * wide + lean * y * y
    p.copy(at)
      .addScaledVector(side, across * long)
      .addScaledVector(along, y * long)
      .addScaledVector(top, (-fold * Math.abs(x) - droop * y * y) * long)
    n.copy(top).addScaledVector(side, fold * Math.sign(x)).addScaledVector(along, 2 * droop * y).normalize()
    n.multiplyScalar(0.6).addScaledVector(dome, 0.55).normalize()
    // Dark at the stalk, where the others cover it, and light on the points.
    const point = i === 3 || i === 7 || i === 14
    const paint = tone - 0.3 * (1 - smoothstep(y, 0, 0.5)) + (point ? 0.07 : 0) + (x < 0 ? 0.035 : -0.035)
    leaves.position.push(p.x, Math.max(p.y, 0.01), p.z)
    leaves.normal.push(n.x, n.y, n.z)
    leaves.color.push(...mix(ramp(LEAF, clamp(paint, 0, 1)), GOLD, gold * (0.4 + 0.6 * y)), BRUSH)
  })
  for (const i of FACES) leaves.index.push(first + i)
}

/** The pads of the crown, from the top down: `[how many, how high, how far, how big]`. */
const TIERS = [[1, 3.75, 0.08, 0.44], [4, 3.2, 0.72, 0.5], [6, 2.58, 1.3, 0.54], [5, 1.96, 1.08, 0.5]]

function crown(random) {
  const pads = []
  const turn = random(0, Math.PI * 2)
  TIERS.forEach(([many, high, far, r], tier) => {
    for (let i = 0; i < many; i++) {
      const angle = turn + tier * 0.55 + ((i + random(-0.17, 0.17)) / many) * Math.PI * 2
      const out = far * random(0.88, 1.12)
      const at = V(Math.cos(angle) * out, high + random(-0.24, 0.24) * Math.min(1, tier), Math.sin(angle) * out)
      pads.push({ at, r: r * random(0.9, 1.1), out: V(Math.cos(angle), 0, Math.sin(angle)).multiplyScalar(Math.min(far, 1)) })
    }
  })
  return pads
}

/** How much the pads above hide a place from the sky, from 0 to 1. */
function cover(pads, p) {
  let open = 1
  for (const { at, r } of pads) {
    const above = smoothstep(at.y - p.y, 0.1, 0.5)
    if (above) open *= 1 - 0.62 * above * (1 - smoothstep(Math.hypot(at.x - p.x, at.z - p.z), r * 0.5, r * 1.25))
  }
  return 1 - open
}

/** A pad: a low dome of rosettes that leans outwards, and dark leaves hanging under it. */
function foliage(leaves, random, pads, pad) {
  const ring = Math.round(11 * (pad.r / 0.52) ** 2)
  const start = random(0, Math.PI * 2)
  for (let i = 0; i < ring; i++) {
    const f = Math.sqrt((i + 0.25) / ring)
    const angle = start + i * 2.39996
    const flat = V(Math.cos(angle) * f, 0, Math.sin(angle) * f)
    const lean = flat.dot(pad.out)
    const at = flat.clone().multiplyScalar(pad.r * random(0.92, 1.08)).add(pad.at)
    at.y += pad.r * (0.5 * (1 - f * f) - 0.24 * lean) + random(-0.09, 0.11)
    const dome = flat.clone().multiplyScalar(0.75).addScaledVector(pad.out, 0.3).add(UP).normalize()
    const tone = 0.88 - 0.34 * f * f - 0.55 * cover(pads, at) + 0.1 * smoothstep(at.y, 2, 3.9) + random(-0.07, 0.07)

    // A rosette: its leaves go around, those that look outwards hang more.
    const many = random() < 0.45 ? 6 : 5
    const spin = random(0, Math.PI * 2)
    const x = V(1, 0, 0).addScaledVector(dome, -dome.x).normalize()
    const z = V(0, 0, 0).crossVectors(x, dome)
    for (let k = 0; k < many; k++) {
      const turn = spin + ((k + random(-0.16, 0.16)) / many) * Math.PI * 2
      const round = x.clone().multiplyScalar(Math.cos(turn)).addScaledVector(z, Math.sin(turn))
      const outward = Math.max(0, round.dot(flat))
      const way = round.clone().addScaledVector(dome, random(-0.3, 0.24) - outward * 0.2)
      leaf(leaves, random, {
        at: at.clone().addScaledVector(round, 0.03).addScaledVector(dome, k * 0.008),
        way, face: dome, dome,
        long: random(0.3, 0.42) * (1 - 0.08 * (many - 5)),
        tone: tone + random(-0.13, 0.1) - (round.y < -0.3 ? 0.06 : 0),
        gold: random() < 0.035 ? 0.55 : 0,
      })
    }
  }
  // The shade under the pad.
  const under = Math.round(ring * 1.1)
  for (let i = 0; i < under; i++) {
    const angle = start + 1 + i * 2.39996
    const f = Math.sqrt((i + 0.5) / under)
    const round = V(Math.cos(angle), 0, Math.sin(angle))
    const at = round.clone().multiplyScalar(pad.r * f * 0.88).add(pad.at)
    at.y += pad.r * (0.12 - 0.24 * f * round.dot(pad.out)) - random(0.02, 0.16)
    leaf(leaves, random, {
      at,
      way: round.clone().add(V(random(-0.4, 0.4), random(-0.95, -0.25), random(-0.4, 0.4))),
      face: round.clone().multiplyScalar(0.5).add(UP),
      dome: round.clone().multiplyScalar(0.8).add(V(0, 0.45, 0)).normalize(),
      long: random(0.32, 0.45),
      tone: 0.33 + 0.1 * f - 0.22 * cover(pads, at) + random(-0.08, 0.08),
    })
  }
}

// ---------------------------------------------------------------- the tree

/** A maple. The same `seed` gives always the same tree. */
export function maple(seed = 1) {
  const random = dice(seed)
  const [wood, leaves] = [new Sculpt(), new Sculpt()]

  const roots = Array.from({ length: 7 }, (_, i) => ((i + random(-0.25, 0.25)) / 7) * Math.PI * 2)
  const leader = trunk(wood, random, roots)
  for (const angle of roots) root(wood, random, angle)
  const pads = crown(random)
  for (const pad of pads) {
    branch(wood, random, leader, pad)
    foliage(leaves, random, pads, pad)
  }

  const group = new THREE.Group()
  group.name = 'maple'
  group.add(
    wood.mesh('maple-wood', new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.88 })),
    leaves.mesh('maple-leaves', new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.72, side: THREE.DoubleSide })),
  )

  // Exactly as big as asked, with the crown over the origin and the roots on the ground.
  const box = new THREE.Box3().setFromObject(group, true)
  const size = box.getSize(V(0, 0, 0))
  const middle = box.getCenter(V(0, 0, 0))
  const wide = WIDE / Math.max(size.x, size.z)
  const place = new THREE.Matrix4()
    .makeScale(wide, TALL / size.y, wide)
    .multiply(new THREE.Matrix4().makeTranslation(-middle.x, -box.min.y, -middle.z))
  for (const { geometry } of group.children) {
    geometry.applyMatrix4(place)
    geometry.computeBoundingBox()
    geometry.computeBoundingSphere()
  }
  return group
}
