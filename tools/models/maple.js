/**
 * The maple of `docs/designs/reference-tree.png`, painted like the ones of `reference.png`.
 *
 * The trunk is made of thick cords wound around each other. Down they part and become the
 * roots, up they part and become the branches: one sculpture, with no joints. The crown is
 * made of separate clumps, each a few rosettes of large, puffed leaves that hang down.
 *
 * It stands on y = 0, 4.2 tall, with the foot of the trunk near the origin.
 */
import * as THREE from 'three'
import { Statue, clamp, dice, hex, melt, mix, noise, shape, smooth } from './sculpt.js'
import { stone } from './stone.js'

const TALL = 4.2

const { lerp } = THREE.MathUtils
const V = (x, y, z) => new THREE.Vector3(x, y, z)
const UP = V(0, 1, 0)

// ---------------------------------------------------------------- paint

/** Colours one after the other: `[at, colour]`. */
const ramp = (stops, t) => {
  for (let i = 1; i < stops.length; i++) {
    const [from, a] = stops[i - 1]
    const [to, b] = stops[i]
    if (t <= to) return mix(a, b, clamp((t - from) / (to - from)))
  }
  return stops.at(-1)[1]
}
const BARK = [[0, hex(0x1c1019)], [0.35, hex(0x3d2630)], [0.7, hex(0x6d4a4c)], [1, hex(0xb07d68)]]
const LEAF = [
  [0, hex(0x3c0b20)], [0.22, hex(0x6d1029)], [0.42, hex(0xa3192f)],
  [0.62, hex(0xd62f2f)], [0.82, hex(0xf44e38)], [1, hex(0xff7a52)],
]
const GOLD = hex(0xffa24e)

// ---------------------------------------------------------------- wood

/** The middle of the trunk: it leans to a side, then comes back. */
const TRUNK = [V(-0.12, 0.05, 0), V(-0.06, 0.36, 0.02), V(0.17, 0.74, 0.05), V(0.27, 1.06, 0.02), V(0.17, 1.38, -0.02), V(0, 1.62, -0.02)]
/** How much the cords turn around the trunk from the ground to the fork. */
const TWIST = 3.2

/**
 * The cords. `turn` is the side where one stands on the ground, `root` how far it goes
 * there; `branch` are the points after the trunk, up to the clumps that it carries.
 */
const CORDS = [
  { turn: 6.2, thick: 0.125, root: 1.05, branch: [[-0.34, 1.84, 0.1], [-0.78, 1.96, 0.18], [-1.22, 2.1, 0.2]] },
  { turn: 4.9, thick: 0.1, root: 0.9, branch: [[-0.02, 1.94, 0.26], [-0.14, 2.14, 0.66], [-0.1, 2.34, 1.06]] },
  { turn: 3.64, thick: 0.12, root: 1.1, branch: [[0.42, 1.7, 0.1], [0.84, 1.84, 0.24], [1.24, 2.08, 0.2]] },
  { turn: 2.38, thick: 0.13, root: 0.95, branch: [[0.22, 2.0, -0.06], [0.44, 2.42, -0.08], [0.4, 2.98, -0.02]] },
  { turn: 1.12, thick: 0.105, root: 0.85, branch: [[-0.12, 1.92, -0.3], [-0.2, 2.2, -0.7], [-0.12, 2.42, -1.08]] },
]

/** Where the clumps are, and how large; `from` is the cord whose branch goes there. */
const CLUMPS = [
  { at: [0.3, 3.76, 0], r: 0.5, from: 3 },
  { at: [1.0, 3.34, 0.05], r: 0.44, from: 3 },
  { at: [-0.5, 3.26, 0.1], r: 0.5, from: 3 },
  { at: [0.3, 3.08, -0.7], r: 0.48, from: 3 },
  { at: [-1.12, 2.8, -0.15], r: 0.48, from: 0 },
  { at: [-0.12, 2.7, 0.9], r: 0.5, from: 1 },
  { at: [1.42, 2.8, -0.35], r: 0.48, from: 3 },
  { at: [-0.3, 2.6, -1.25], r: 0.5, from: 4 },
  { at: [-1.76, 2.3, 0.1], r: 0.5, from: 0 },
  { at: [-1.0, 2.18, 0.95], r: 0.44, from: 0 },
  { at: [1.02, 2.3, 1.0], r: 0.47, from: 2 },
  { at: [1.96, 2.28, 0.1], r: 0.48, from: 2 },
  { at: [0.95, 2.42, -1.15], r: 0.48, from: 4 },
  { at: [-1.2, 2.28, -0.98], r: 0.46, from: 4 },
  { at: [0.62, 2.9, 0.62], r: 0.42, from: 3 },
]

/** A tapering chain of rounded pieces: its curve and the balls at the joints. */
function chain(points, radius, pieces) {
  const curve = new THREE.CatmullRomCurve3(points, false, 'centripetal')
  const dots = Array.from({ length: pieces + 1 }, (_, i) => {
    const { x, y, z } = curve.getPoint(i / pieces)
    return [x, y, z, radius(i / pieces)]
  })
  return { curve, dots }
}

/**
 * How far a point is from each chain. Space is cut in cells, and each remembers the
 * pieces that can matter inside it: a point asks only those.
 */
function thicket(chains) {
  const CELL = 0.16
  const pieces = chains.flatMap(({ dots }, owner) => dots.slice(1).map((b, i) => {
    const a = dots[i]
    const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
    return { owner, a, u, grow: b[3] - a[3], square: u[0] ** 2 + u[1] ** 2 + u[2] ** 2 }
  }))
  const far = ({ a, u, grow, square }, x, y, z) => {
    const [px, py, pz] = [x - a[0], y - a[1], z - a[2]]
    const t = clamp((px * u[0] + py * u[1] + pz * u[2]) / square)
    return Math.hypot(px - u[0] * t, py - u[1] * t, pz - u[2] * t) - a[3] - grow * t
  }
  const cells = new Map()
  const found = new Float64Array(chains.length)
  return (x, y, z) => {
    const [i, j, k] = [Math.floor(x / CELL), Math.floor(y / CELL), Math.floor(z / CELL)]
    const key = (i + 64) * 16384 + (j + 64) * 128 + k + 64
    let near = cells.get(key)
    if (!near) {
      const all = pieces.map((one) => far(one, (i + 0.5) * CELL, (j + 0.5) * CELL, (k + 0.5) * CELL))
      const least = Math.min(...all) + CELL * 1.74 + 0.08
      cells.set(key, near = pieces.filter((_, n) => all[n] < least))
    }
    found.fill(9)
    for (const one of near) {
      const d = far(one, x, y, z)
      if (d < found[one.owner]) found[one.owner] = d
    }
    return found
  }
}

/** The cords of the trunk, and all that grows from them: toes, boughs and twigs. */
function timber(random, clumps) {
  const trunk = new THREE.CatmullRomCurve3(TRUNK, false, 'centripetal')
  const cords = CORDS.map(({ turn, thick, root, branch }) => {
    const wound = [0.17, 0.36, 0.55, 0.74, 0.92].map((t) => {
      const angle = turn - TWIST * t
      const off = lerp(0.2, 0.15, smooth(0, 0.6, t)) * random(0.86, 1.16)
      return trunk.getPoint(t).add(V(Math.cos(angle) * off, 0, Math.sin(angle) * off))
    })
    // The root arches out of the trunk before it touches the ground: light passes under it.
    const reach = (far, swing, y) => V(TRUNK[0].x + Math.cos(turn + swing) * far * root, y, Math.sin(turn + swing) * far * root)
    const swing = random(0.25, 0.5)
    const foot = [reach(1, swing, -0.04), reach(0.76, swing * 0.4, 0.05), reach(0.52, swing * 0.5, 0.12), reach(0.31, 0, 0.26)]
    const points = [...foot, ...wound, ...branch.map((p) => V(...p))]
    const knots = random(0, 6)
    return chain(points, (t) => {
      const body = thick * lerp(0.3, 1, smooth(0, 0.16, t)) * lerp(1, 0.8, smooth(0.2, 0.36, t)) * lerp(1, 0.62, smooth(0.6, 1, t))
      return body * (1 + 0.12 * Math.sin(t * 31 + knots) * smooth(0.05, 0.2, t))
    }, 38)
  })
  const core = chain(TRUNK, (t) => lerp(0.13, 0.08, t), 10)
  // Thinner ones climb over the others, with a turn of their own.
  const vines = [0.4, 2.3, 4.3].map((turn) => {
    const spots = [0.02, 0.2, 0.4, 0.6, 0.8, 1].map((t) => {
      const angle = turn - 1.5 * t + random(-0.25, 0.25)
      const off = lerp(0.36, 0.2, smooth(0, 0.35, t)) - 0.08 * smooth(0.8, 1, t)
      return trunk.getPoint(t).add(V(Math.cos(angle) * off, t < 0.1 ? -0.06 : 0, Math.sin(angle) * off))
    })
    return chain(spots, (t) => lerp(0.06, 0.036, t), 22)
  })

  // The roots end in two or three toes.
  const toes = cords.flatMap(({ curve }, i) => [1, -1].slice(0, i % 2 ? 1 : 2).map((side) => {
    const at = curve.getPoint(random(0.08, 0.13))
    const way = curve.getTangent(0.05).multiplyScalar(-1).setY(0).normalize()
    const out = V(-way.z * side, 0, way.x * side).multiplyScalar(0.6).add(way).normalize()
    const reach = random(0.2, 0.34)
    return chain([at, at.clone().addScaledVector(out, reach * 0.5).setY(0.04), at.clone().addScaledVector(out, reach).addScaledVector(way, 0.05).setY(-0.03)],
      (t) => lerp(0.058, 0.02, t), 6)
  }))

  // Each clump has its bough, which leaves the cord where it is nearest and bends upwards.
  const boughs = clumps.map(({ at, from }) => {
    const { curve } = cords[from]
    let [start, least] = [1, Infinity]
    for (let t = 0.72; t <= 1; t += 0.02) {
      const p = curve.getPoint(t)
      const far = p.distanceTo(at) + (p.y > at.y - 0.3 ? 1 : 0)
      if (far < least) [start, least] = [t, far]
    }
    const base = curve.getPoint(start)
    const end = at.clone().addScaledVector(UP, -0.02)
    const knee = base.clone().lerp(end, 0.4).add(V(random(-0.1, 0.1), -0.09, random(-0.1, 0.1)))
    const wrist = base.clone().lerp(end, 0.72).add(V(random(-0.06, 0.06), 0.03, random(-0.06, 0.06)))
    return chain([base, knee, wrist, end], (t) => lerp(0.07, 0.032, t) * (1 + 0.1 * Math.sin(t * 17)), 10)
  })
  return { cords: [...cords, ...vines], limbs: [core, ...toes, ...boughs] }
}

function wood(statue, random, clumps) {
  const { cords, limbs } = timber(random, clumps)
  const near = thicket([...cords, ...limbs])
  const field = (x, y, z) => near(x, y, z).reduce((d, one, i) => (one > d + 0.08 ? d : melt(d, one, i < cords.length ? 0.022 : 0.06)), 9)
  /** How deep a place is between two cords, from 0 on a crest to 1 in a groove. */
  const groove = (x, y, z) => {
    let [a, b] = [Infinity, Infinity]
    for (const d of near(x, y, z).subarray(0, cords.length)) {
      if (d < a) [a, b] = [d, a]
      else if (d < b) b = d
    }
    return smooth(0.06, 0.004, b - a)
  }
  const paint = ([x, y, z], n) => {
    const stroke = noise(x * 16, y * 5, z * 16) - 0.5
    const shade = 0.24 * smooth(1.6, 2.3, y) + 0.12 * smooth(0.12, 0, y)
    return ramp(BARK, clamp(0.6 + 0.22 * n[1] - 0.08 * n[0] + 0.3 * stroke - 0.55 * groove(x, y, z) - shade))
  }
  const [fine, rough] = [0.017, 0.027]
  statue.sculpt('wood', field, [
    [-1.95, rough, -0.45, fine, 0.55, rough, 2.0],
    [-0.02, fine, 1.75, rough, 3.8],
    [-1.35, rough, -0.42, fine, 0.45, rough, 1.45],
  ], paint)
}

// ---------------------------------------------------------------- leaves

/**
 * The right edge of a leaf one long: how far along the vein, how wide, and how much the
 * point is swept towards the tip. Points and hollows alternate.
 */
const EDGE = [
  [0.0, 0.03, 0], [0.1, 0.2, -0.02], [0.27, 0.39, 0.13], [0.36, 0.26, 0.02], [0.52, 0.35, 0.17],
  [0.62, 0.19, 0.03], [0.76, 0.19, 0.13], [0.86, 0.1, 0.02], [1, 0.0, 0],
]
/** Across the leaf: how far from the vein, and how much it is puffed there. */
const ACROSS = [[-1, 0], [-0.52, 1], [0, 0.15], [0.52, 1], [1, 0]]

class Leaves {
  p = []
  n = []
  c = []
  i = []

  /**
   * A leaf from its stalk `at`. It starts `rise` above the horizon of `up` and ends `fall`
   * under it, `long` in all. `dome` is where the clump around it looks.
   */
  add(random, { at, way, up, dome, rise, fall, long, tone, gold = 0 }) {
    const side = V(0, 0, 0).crossVectors(way, up).normalize()
    const first = this.p.length / 3
    const [wide, twist, puff] = [random(0.74, 0.9), random(-0.22, 0.22), random(0.09, 0.125)]
    // The vein is an arc: where it is and which way it goes, station after station.
    const vein = []
    const p = at.clone()
    let last = 0
    for (const [along] of EDGE) {
      const angle = lerp(rise, -fall, smooth(0, 1, (along + last) / 2) * 0.6 + ((along + last) / 2) * 0.4)
      const go = way.clone().multiplyScalar(Math.cos(angle)).addScaledVector(up, Math.sin(angle))
      p.addScaledVector(go, (along - last) * long)
      vein.push({ p: p.clone(), go, top: V(0, 0, 0).crossVectors(side, go).normalize() })
      last = along
    }
    const spots = EDGE.flatMap(([along, width, sweep], i) => ACROSS.map(([u, swell]) => {
      const { p, go, top } = vein[i]
      const aside = u * width * wide * long
      const height = puff * swell * Math.sin(Math.PI * clamp(along * 0.92 + 0.06)) - 0.3 * width * u * u + twist * u * width * along
      return p.clone().addScaledVector(side, aside).addScaledVector(go, sweep * Math.abs(u) * long).addScaledVector(top, height * long)
    }))
    const [rows, m] = [EDGE.length, ACROSS.length]
    const [a, b, n] = [V(0, 0, 0), V(0, 0, 0), V(0, 0, 0)]
    spots.forEach((spot, k) => {
      const [i, j] = [Math.floor(k / m), k % m]
      a.copy(spots[Math.min(i + 1, rows - 1) * m + j]).sub(spots[Math.max(i - 1, 0) * m + j])
      b.copy(spots[i * m + Math.min(j + 1, m - 1)]).sub(spots[i * m + Math.max(j - 1, 0)])
      n.crossVectors(b, a)
      if (n.lengthSq() < 1e-12) n.copy(vein[i].top)
      n.normalize()
      if (n.dot(vein[i].top) < 0) n.negate()
      // The clump catches the light as a whole, a little more than each leaf by itself.
      n.addScaledVector(dome, 0.16).normalize()
      const [along] = EDGE[i]
      const u = Math.abs(ACROSS[j][0])
      const paint = tone - 0.34 * (1 - smooth(0, 0.45, along)) + 0.1 * smooth(0.7, 1, along) - (j === 2 ? 0.13 : 0) + (u === 1 ? 0.07 : 0)
      this.p.push(spot.x, Math.max(spot.y, 0.012), spot.z)
      this.n.push(n.x, n.y, n.z)
      this.c.push(...mix(ramp(LEAF, clamp(paint)), GOLD, gold * (0.35 + 0.65 * along)))
      if (i + 1 < rows && j + 1 < m) {
        const q = first + k
        this.i.push(q, q + 1, q + m, q + 1, q + m + 1, q + m)
      }
    })
  }
}

/** Leaves all around a point, those of the heart shorter and more upright. */
function rosette(leaves, random, { at, dome, tone, size, heart = 4, ring = 8 }) {
  const x = V(1, 0, 0).addScaledVector(dome, -dome.x).normalize()
  const z = V(0, 0, 0).crossVectors(x, dome)
  for (const [many, long, rise, fall, high, light] of [[ring, 1, 0.42, 0.78, 0, 0], [heart, 0.62, 0.85, 0.4, 0.04, 0.1]]) {
    const spin = random(0, Math.PI * 2)
    for (let k = 0; k < many; k++) {
      const turn = spin + ((k + random(-0.14, 0.14)) / many) * Math.PI * 2
      const way = x.clone().multiplyScalar(Math.cos(turn)).addScaledVector(z, Math.sin(turn))
      leaves.add(random, {
        at: at.clone().addScaledVector(way, 0.02).addScaledVector(dome, high + (k % 2) * 0.022),
        way, up: dome, dome,
        rise: rise + random(-0.12, 0.12) - (k % 2) * 0.12,
        fall: fall + random(-0.15, 0.25),
        long: size * long * random(0.88, 1.12),
        tone: tone + light + random(-0.09, 0.09),
        gold: random() < 0.04 ? 0.5 : 0,
      })
    }
  }
}

/** How much the clumps above hide a place from the sky, from 0 to 1. */
function cover(clumps, p) {
  let open = 1
  for (const { at, r } of clumps) {
    const above = smooth(0.15, 0.6, at.y - p.y)
    if (above) open *= 1 - 0.6 * above * smooth(r * 1.3, r * 0.5, Math.hypot(at.x - p.x, at.z - p.z))
  }
  return 1 - open
}

/** A clump: a rosette on top and others around it, lower and turned outwards. */
function clump(leaves, random, clumps, { at, r }) {
  const away = V(at.x, 0, at.z).multiplyScalar(0.28)
  const light = (p) => 0.68 - 0.42 * cover(clumps, p) + 0.08 * smooth(2, 3.8, p.y)
  rosette(leaves, random, { at: at.clone().addScaledVector(UP, r * 0.36), dome: away.clone().multiplyScalar(0.6).add(UP).normalize(), tone: light(at), size: r * 1.38 })
  const [around, spin] = [3, random(0, Math.PI * 2)]
  for (let i = 0; i < around; i++) {
    const turn = spin + ((i + random(-0.15, 0.15)) / around) * Math.PI * 2
    const out = V(Math.cos(turn), 0, Math.sin(turn))
    const spot = at.clone().addScaledVector(out, r * random(0.55, 0.75)).addScaledVector(UP, r * random(-0.4, -0.12))
    const dome = out.clone().multiplyScalar(0.5).add(away).add(UP).normalize()
    rosette(leaves, random, { at: spot, dome, tone: light(spot) - 0.12, size: r * random(0.95, 1.12), heart: 2, ring: 7 })
  }
}

// ---------------------------------------------------------------- the foot

/** The stones that the roots hold: where they are, and their radius. */
const STONES = [[-0.12, 0.42, 0.15], [-0.42, 0.46, 0.1], [0.5, 0.52, 0.11], [0.42, -0.3, 0.13]]

// ---------------------------------------------------------------- the tree

/** A maple. The same `seed` gives always the same tree. */
export function maple(seed = 1) {
  const random = dice(seed * 7919 + 13)
  for (let i = 0; i < 5; i++) random()
  const jitter = () => random(-0.09, 0.09)
  const clumps = CLUMPS.map(({ at, r, from }) => ({ at: V(...at).add(V(jitter(), jitter(), jitter())), r: r * random(0.94, 1.08), from }))

  const statue = new Statue()
  wood(statue, random, clumps)
  for (const [x, z, r] of STONES) stone(statue, random, x, z, r)
  const leaves = new Leaves()
  for (const one of clumps) clump(leaves, random, clumps, one)
  // Young shoots at the foot.
  for (const [x, z, size] of [[-0.5, 0.2, 0.3], [0.42, 0.18, 0.26], [0.18, -0.5, 0.3], [-0.72, -0.25, 0.24]]) {
    rosette(leaves, random, { at: V(x + jitter(), 0.17, z + jitter()), dome: V(x, 1.6, z).normalize(), tone: 0.5, size, heart: 4, ring: 7 })
  }

  const group = new THREE.Group()
  group.name = 'maple'
  const parts = [
    ['maple-leaves', leaves, { roughness: 0.72, side: THREE.DoubleSide }],
    ['maple-wood', statue.bags.wood, { roughness: 0.88 }],
    ['rocks', statue.bags.rocks, { roughness: 0.88 }],
  ]
  for (const [name, lists, options] of parts) {
    const mesh = new THREE.Mesh(shape(lists), new THREE.MeshStandardMaterial({ vertexColors: true, ...options }))
    mesh.name = name
    mesh.castShadow = mesh.receiveShadow = true
    group.add(mesh)
  }
  const { max } = new THREE.Box3().setFromObject(group, true)
  const size = TALL / max.y
  for (const { geometry } of group.children) geometry.scale(size, size, size)
  return group
}
