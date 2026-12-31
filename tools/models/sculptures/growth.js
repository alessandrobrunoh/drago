/**
 * What trees, plants and rocks share: paint that knows cracks from edges, wood made of
 * many cords, and leaves of few triangles, which are not sculpted but folded.
 */
import * as THREE from 'three'
import { add, clamp, hex, melt, mix, noise, shape, smooth } from '../sculpt.js'

const { lerp } = THREE.MathUtils
export const V = (x, y, z) => new THREE.Vector3(x, y, z)
export const UP = V(0, 1, 0)

// ---------------------------------------------------------------- paint

/** Colours one after the other, from the darkest: `[at, 0xrrggbb]`. */
export const stops = (...list) => list.map(([at, color]) => [at, hex(color)])

export const ramp = (list, t) => {
  for (let i = 1; i < list.length; i++) {
    const [from, a] = list[i - 1]
    const [to, b] = list[i]
    if (t <= to) return mix(a, b, clamp((t - from) / (to - from)))
  }
  return list.at(-1)[1]
}

/**
 * A paint for `Statue.sculpt`: lighter where the shape looks up and on its edges, darker in
 * its hollows and under what covers it. `wide` is how large an edge is, in metres; `brush`
 * how many strokes there are in a metre, for each axis.
 */
export function coat(field, colors, { base = 0.5, up = 0.2, wide = 0.03, worn = 0.3, deep = 0.5, brush = [12, 5, 12], stroke = 0.3, foot = 0.2, dim = 0.45 } = {}) {
  return (p, n) => {
    const [x, y, z] = p
    const here = field(x, y, z)
    // Over 0 on an edge, under 0 in a crack.
    const bend = (field(x + wide, y, z) + field(x - wide, y, z) + field(x, y + wide, z) + field(x, y - wide, z)
      + field(x, y, z + wide) + field(x, y, z - wide) - 6 * here) / wide
    let shut = 0
    for (const [far, weight] of [[wide * 1.5, 0.4], [wide * 5, 0.6]]) {
      shut += weight * (1 - clamp(field(...add(p, n, far)) / far))
    }
    const mark = noise(x * brush[0], y * brush[1], z * brush[2]) - 0.5
    const t = base + up * n[1] + stroke * mark + worn * smooth(0.2, 0.9, bend) * (0.7 + mark)
      - deep * smooth(0.12, 1.1, -bend) - dim * shut - foot * smooth(0.22, 0, y)
    return ramp(colors, clamp(t))
  }
}

// ---------------------------------------------------------------- wood

/** A tapering chain of rounded pieces: its curve and the balls at the joints. `soft` is how it melts with the others. */
export function chain(points, radius, pieces, soft = 0.05) {
  const curve = new THREE.CatmullRomCurve3(points, false, 'centripetal')
  const dots = Array.from({ length: pieces + 1 }, (_, i) => {
    const { x, y, z } = curve.getPoint(i / pieces)
    return [x, y, z, radius(i / pieces)]
  })
  return { curve, dots, soft }
}

/**
 * All the chains in one field. Space is cut in cells, and each remembers the pieces that
 * can matter inside it: a point asks only those. The small cells choose among the pieces
 * of the large one around them. It is asked millions of times: hence the plain numbers.
 */
export function thicket(chains) {
  const [LARGE, SMALL] = [0.4, 0.08]
  // For each piece: its start, its way, its radius and how much that grows, 1 / length², how it melts, whose it is.
  const SIZE = 11
  const list = []
  chains.forEach(({ dots, soft }, owner) => dots.slice(1).forEach((b, i) => {
    const a = dots[i]
    const [x, y, z] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
    list.push(a[0], a[1], a[2], x, y, z, a[3], b[3] - a[3], 1 / (x * x + y * y + z * z || 1e-9), soft, owner)
  }))
  const all = Float64Array.from(list)
  const far = (o, n, x, y, z) => {
    const px = x - o[n]
    const py = y - o[n + 1]
    const pz = z - o[n + 2]
    let t = (px * o[n + 3] + py * o[n + 4] + pz * o[n + 5]) * o[n + 8]
    t = t < 0 ? 0 : t > 1 ? 1 : t
    const dx = px - o[n + 3] * t
    const dy = py - o[n + 4] * t
    const dz = pz - o[n + 5] * t
    return Math.sqrt(dx * dx + dy * dy + dz * dz) - o[n + 6] - o[n + 7] * t
  }
  /** The pieces that matter in a cell of size `cell`, that has `x`, `y`, `z` in it. */
  const chosen = (from, cell, x, y, z) => {
    const middle = [x, y, z].map((v) => (Math.floor(v / cell) + 0.5) * cell)
    let least = Infinity
    for (let n = 0; n < from.length; n += SIZE) least = Math.min(least, far(from, n, ...middle))
    const kept = []
    for (let n = 0; n < from.length; n += SIZE) if (far(from, n, ...middle) < least + cell * 1.74 + 0.08) kept.push(...from.subarray(n, n + SIZE))
    return Float64Array.from(kept)
  }
  const key = (cell, x, y, z) => (Math.floor(x / cell) + 512) * 1048576 + (Math.floor(y / cell) + 512) * 1024 + Math.floor(z / cell) + 512
  const [large, small] = [new Map(), new Map()]
  return (x, y, z) => {
    const inner = key(SMALL, x, y, z)
    let near = small.get(inner)
    if (!near) {
      const outer = key(LARGE, x, y, z)
      let some = large.get(outer)
      if (!some) large.set(outer, some = chosen(all, LARGE, x, y, z))
      small.set(inner, near = chosen(some, SMALL, x, y, z))
    }
    let whole = 9
    for (let n = 0; n < near.length;) {
      const soft = near[n + 9]
      const owner = near[n + 10]
      let one = 9
      for (; n < near.length && near[n + 10] === owner; n += SIZE) {
        const d = far(near, n, x, y, z)
        if (d < one) one = d
      }
      if (one < whole + soft) whole = whole === 9 ? one : melt(whole, one, soft)
    }
    return whole
  }
}

/**
 * The cords of a trunk, wound around each other. Down they part and become roots, up they
 * part and become branches: there are no joints.
 *
 * trunk: the points of its middle, from the ground to the fork. twist: how much the cords
 * turn on the way. cords: `to` is the side where one leaves the trunk, `root` how far it goes
 * on the ground, `branch` its points after the fork. clumps: each gets a bough of its own.
 */
export function timber(random, { trunk: middle, twist, off = [0.2, 0.15], cords: list, vines = 3, vine = 0.06, clumps = [], thin = 0.62, core = 0.13, soft = 0.022, arch = 1 }) {
  const trunk = new THREE.CatmullRomCurve3(middle, false, 'centripetal')
  const foot = middle[0]
  const cords = list.map(({ to, thick, root, branch }) => {
    const turn = to + twist * 0.92
    const wound = [0.17, 0.36, 0.55, 0.74, 0.92].map((t) => {
      const angle = turn - twist * t
      const far = lerp(...off, smooth(0, 0.6, t)) * random(0.86, 1.16)
      return trunk.getPoint(t).add(V(Math.cos(angle) * far, 0, Math.sin(angle) * far))
    })
    // The root arches out of the trunk before it touches the ground: light passes under it.
    const reach = (far, swing, y) => V(foot.x + Math.cos(turn + swing) * far * root, y, foot.z + Math.sin(turn + swing) * far * root)
    const swing = random(0.25, 0.5) * Math.sign(twist)
    const down = [reach(1, swing, -0.04), reach(0.76, swing * 0.4, 0.05 * arch), reach(0.52, swing * 0.5, 0.12 * arch), reach(0.31, 0, 0.26 * arch)]
    const knots = random(0, 6)
    return chain([...down, ...wound, ...branch.map((p) => V(...p))], (t) => {
      const body = thick * lerp(0.3, 1, smooth(0, 0.16, t)) * lerp(1, 0.8, smooth(0.2, 0.36, t)) * lerp(1, thin, smooth(0.6, 1, t))
      return body * (1 + 0.12 * Math.sin(t * 31 + knots) * smooth(0.05, 0.2, t))
    }, 38, soft)
  })
  // Thinner ones climb over the others, with a turn of their own.
  const climbing = Array.from({ length: vines }, (_, i) => {
    const turn = 0.4 + (i * Math.PI * 2) / vines
    const spots = [0.02, 0.2, 0.4, 0.6, 0.8, 1].map((t) => {
      const angle = turn - twist * 0.47 * t + random(-0.25, 0.25)
      const far = off[0] * lerp(1.8, 1, smooth(0, 0.35, t)) - off[0] * 0.4 * smooth(0.8, 1, t)
      return trunk.getPoint(t).add(V(Math.cos(angle) * far, t < 0.1 ? -0.06 : 0, Math.sin(angle) * far))
    })
    return chain(spots, (t) => vine * lerp(1, 0.6, t), 22, soft)
  })

  // The roots end in two or three toes.
  const toes = cords.flatMap(({ curve }, i) => [1, -1].slice(0, i % 2 ? 1 : 2).map((side) => {
    const { root, thick } = list[i]
    const at = curve.getPoint(random(0.08, 0.13))
    const way = curve.getTangent(0.05).multiplyScalar(-1).setY(0).normalize()
    const out = V(-way.z * side, 0, way.x * side).multiplyScalar(0.6).add(way).normalize()
    const reach = random(0.2, 0.34) * Math.min(1, root)
    return chain([at, at.clone().addScaledVector(out, reach * 0.5).setY(0.04), at.clone().addScaledVector(out, reach).addScaledVector(way, 0.05).setY(-0.03)],
      (t) => thick * lerp(0.5, 0.17, t), 6, 0.06)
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
    const thick = list[from].thick * 0.6
    return chain([base, knee, wrist, end], (t) => thick * lerp(1, 0.46, t) * (1 + 0.1 * Math.sin(t * 17)), 10, 0.06)
  })
  return { cords, chains: [...cords, ...climbing, chain(middle, (t) => core * lerp(1, 0.6, t), 10, 0.06), ...toes, ...boughs] }
}

/** Where a limb broke: splinters around its end. */
export function splinters(random, end, way, thick, many = 4) {
  const side = V(way.z, way.x, way.y).cross(way).normalize()
  return Array.from({ length: many }, (_, i) => {
    const out = side.clone().applyAxisAngle(way, ((i + random(-0.2, 0.2)) / many) * Math.PI * 2)
    const base = end.clone().addScaledVector(way, -thick).addScaledVector(out, thick * 0.5)
    const tip = end.clone().addScaledVector(way, thick * random(0.7, 2.6)).addScaledVector(out, thick * random(0.5, 0.95))
    return chain([base, tip], (t) => thick * lerp(0.58, 0.1, t), 3, 0.012)
  })
}

/** A box around chains for `Statue.sculpt`, that stops just under the ground. */
export function room(chains, step, ground = -0.06) {
  const dots = chains.flatMap(({ dots }) => dots)
  return [0, 1, 2].map((axis) => {
    const low = Math.min(...dots.map((dot) => dot[axis] - dot[3])) - 0.05
    const high = Math.max(...dots.map((dot) => dot[axis] + dot[3])) + 0.05
    return [axis === 1 ? ground : low, step, high]
  })
}

/** A thin stem of few triangles, for what is too small to be sculpted. */
export function stem(statue, name, points, radius, color, { rows = 4, sides = 5 } = {}) {
  const curve = new THREE.CatmullRomCurve3(points, false, 'centripetal')
  const side = V(0, 0, 0)
  statue.loft(name, Array.from({ length: rows + 1 }, (_, i) => {
    const way = curve.getTangent(i / rows)
    side.set(1, 0, 0).addScaledVector(way, -way.x)
    if (side.lengthSq() < 0.05) side.set(0, 0, 1).addScaledVector(way, -way.z)
    side.normalize()
    return Array.from({ length: sides }, (_, k) => curve.getPoint(i / rows)
      .addScaledVector(side.clone().applyAxisAngle(way, (k / sides) * Math.PI * 2), radius(i / rows)).toArray())
  }), (u) => ramp(color, u))
}

// ---------------------------------------------------------------- leaves

/**
 * The shapes of the leaves, one long. `edge` is the right side from the stalk to the tip,
 * points and hollows one after the other: how far along the vein, how far from it, and how
 * high over it. `vein` has the same, without the width. Few points, each where it is seen.
 */
export const LEAF = {
  maple: { vein: [[0, 0], [0.42, -0.02], [1, 0]], edge: [[0.1, 0.4, -0.03], [0.32, 0.21, 0.07], [0.62, 0.46, -0.02], [0.67, 0.18, 0.06]] },
  /** For the page where the models are judged from near. */
  large: {
    vein: [[0, 0], [0.27, -0.01], [0.52, -0.01], [0.76, 0], [1, 0]],
    edge: [[0.1, 0.14, 0.03], [0.09, 0.36, -0.03], [0.27, 0.22, 0.06], [0.44, 0.44, -0.04], [0.44, 0.21, 0.07], [0.68, 0.4, -0.05], [0.65, 0.17, 0.05], [0.88, 0.2, -0.03], [0.88, 0.08, 0.02]],
  },
  oval: { vein: [[0, 0], [0.5, -0.02], [1, 0]], edge: [[0.22, 0.3, 0.05], [0.58, 0.3, 0.04]] },
  needle: { vein: [[0, 0.02], [1, 0]], edge: [[0, 0.05, 0], [0.4, 0.15, -0.05]] },
  blade: { vein: [[0, 0], [0.55, 0], [1, 0]], edge: [[0, 0.07, 0.02], [0.45, 0.11, 0.03]] },
  petal: { vein: [[0, 0], [0.92, 0]], edge: [[0.5, 0.3, 0.06], [0.9, 0.24, 0.03]] },
  frond: {
    vein: [[0, 0], [0.4, 0], [0.7, 0], [1, 0]],
    edge: [[0.1, 0.05, 0], [0.3, 0.26, -0.04], [0.27, 0.07, 0.02], [0.5, 0.29, -0.05], [0.46, 0.07, 0.02], [0.69, 0.23, -0.05], [0.65, 0.06, 0.02], [0.86, 0.13, -0.03], [0.84, 0.04, 0.01]],
  },
}

/** Which points make each triangle: both sides go along together, from the stalk to the tip. */
function facesOf({ vein, edge }) {
  const faces = []
  let [i, j, last] = [0, 0, 0]
  // A point that goes back is a hollow: it is reached when the one before is.
  const at = edge.map(([along]) => (last = Math.max(last, along)))
  while (i + 1 < vein.length || j + 1 < edge.length) {
    const isEdge = j + 1 < edge.length && (i + 1 === vein.length || at[j + 1] <= vein[i + 1][0])
    faces.push([['v', i], ['e', j], isEdge ? ['e', j + 1] : ['v', i + 1]])
    if (isEdge) j++
    else i++
  }
  const place = ([list, n], side) => (list === 'v' ? n : vein.length + n * 2 + side)
  return faces.flatMap((face) => [face.map((one) => place(one, 0)), face.map((one) => place(one, 1)).reverse()])
}
const FACES = new Map(Object.values(LEAF).map((one) => [one, facesOf(one)]))

/** Lists of points, normals, colours and corners, like the bags of a `Statue`. */
export class Leaves {
  p = []
  n = []
  c = []
  i = []

  /**
   * A leaf from its stalk `at`, towards `way`. It starts `rise` above the horizon of `up` and
   * ends `fall` under it, `long` in all. `dome` is where the clump around it looks. `tone` is
   * its place in `colors`: less at the stalk by `root`, more at the tip.
   */
  add({ at, way, up = UP, dome, rise = 0, fall = 0, long, wide = 1, tone = 0.5, colors, leaf = LEAF.maple, twist = 0, root = 0.38, tip = 0.22, vein = 0.12, spread = 0.2 }) {
    const side = V(0, 0, 0).crossVectors(way, up).normalize()
    const first = this.p.length / 3
    const bend = Math.abs(rise + fall) < 1e-3 ? 1e-3 : rise + fall
    const spots = []
    const tops = []
    const put = (along, aside, high) => {
      const angle = rise - bend * along
      const x = (Math.sin(rise) - Math.sin(angle)) / bend
      const y = (Math.cos(angle) - Math.cos(rise)) / bend
      const top = way.clone().multiplyScalar(-Math.sin(angle)).addScaledVector(up, Math.cos(angle))
      const spot = at.clone().addScaledVector(way, x * long).addScaledVector(up, y * long)
        .addScaledVector(side, aside * wide * long).addScaledVector(top, (high + twist * aside * along) * long)
      spot.y = Math.max(spot.y, 0.012)
      spots.push(spot)
      tops.push(top)
      const light = tone - root * (1 - smooth(0, 0.5, along)) + tip * smooth(0.55, 1, along) - (aside === 0 ? vein * (1 - along) : 0)
      this.c.push(...ramp(colors, clamp(light)))
    }
    for (const [along, high] of leaf.vein) put(along, 0, high)
    for (const [along, width, high] of leaf.edge) for (const hand of [1, -1]) put(along, width * hand, high)

    const normals = spots.map(() => V(0, 0, 0))
    const [a, b] = [V(0, 0, 0), V(0, 0, 0)]
    for (const face of FACES.get(leaf)) {
      const [i, j, k] = face
      a.copy(spots[j]).sub(spots[i]).cross(b.copy(spots[k]).sub(spots[i]))
      const isUp = a.dot(tops[i]) >= 0
      if (!isUp) a.negate()
      for (const n of face) normals[n].add(a)
      this.i.push(first + i, first + (isUp ? j : k), first + (isUp ? k : j))
    }
    // The clump catches the light as a whole, a little more than each leaf by itself.
    normals.forEach((n, i) => {
      if (n.lengthSq() < 1e-14) n.copy(tops[i])
      n.normalize().addScaledVector(dome ?? up, spread).normalize()
      this.p.push(...spots[i].toArray())
      this.n.push(...n.toArray())
    })
  }
}

/** Two directions across `dome`. */
export function across(dome) {
  const x = Math.abs(dome.x) > 0.9 ? V(0, 0, 1) : V(1, 0, 0)
  x.addScaledVector(dome, -x.dot(dome)).normalize()
  return [x, V(0, 0, 0).crossVectors(x, dome)]
}

/** Leaves all around a point, those of the heart shorter and more upright. */
export function rosette(leaves, random, { at, dome, tone, size, heart = 4, ring = 8, colors, gold, leaf, wide = 1, rise = 0.42, fall = 0.78 }) {
  const [x, z] = across(dome)
  for (const [many, long, up, down, high, light] of [[ring, 1, rise, fall, 0, 0], [heart, 0.62, rise * 2, fall * 0.5, 0.04, 0.1]]) {
    const spin = random(0, Math.PI * 2)
    for (let k = 0; k < many; k++) {
      const turn = spin + ((k + random(-0.14, 0.14)) / many) * Math.PI * 2
      const way = x.clone().multiplyScalar(Math.cos(turn)).addScaledVector(z, Math.sin(turn))
      leaves.add({
        at: at.clone().addScaledVector(way, 0.02).addScaledVector(dome, high + (k % 2) * 0.022),
        way, up: dome, dome, leaf,
        rise: up + random(-0.12, 0.12) - (k % 2) * 0.12,
        fall: down + random(-0.15, 0.25),
        long: size * long * random(0.88, 1.12),
        wide: wide * random(0.86, 1.04),
        twist: random(-0.2, 0.2),
        // Every second leaf is under the others, and in their shade: so each is seen.
        tone: tone + light + (k % 2 ? 0.05 : -0.1) + random(-0.08, 0.08),
        colors: gold && random() < 0.05 ? gold : colors,
      })
    }
  }
}

/** How much the clumps above hide a place from the sky, from 0 to 1. */
export function cover(clumps, p) {
  let open = 1
  for (const { at, r } of clumps) {
    const above = smooth(0.15, 0.6, at.y - p.y)
    if (above) open *= 1 - 0.6 * above * smooth(r * 1.3, r * 0.5, Math.hypot(at.x - p.x, at.z - p.z))
  }
  return 1 - open
}

/**
 * A clump: a rosette on top and others around it, lower and turned outwards. These are
 * darker by `under`, so that the clumps are told apart; `vary` is how much one clump differs from
 * another. `look` goes to each rosette.
 */
export function clump(leaves, random, clumps, { at, r }, { around = 3, ring = 8, heart = 4, tone = 0.68, tall = 3.8, size = 1.38, under = 0.18, vary = 0, ...look }) {
  const away = V(at.x, 0, at.z).multiplyScalar(0.28)
  const own = vary && random(-vary, vary)
  const light = (p) => tone + own - 0.5 * cover(clumps, p) + 0.12 * (smooth(tall * 0.5, tall, p.y) - 0.5)
  rosette(leaves, random, {
    ...look, at: at.clone().addScaledVector(UP, r * 0.36), dome: away.clone().multiplyScalar(0.6).add(UP).normalize(), tone: light(at), size: r * size, heart, ring,
  })
  const spin = random(0, Math.PI * 2)
  for (let i = 0; i < around; i++) {
    const turn = spin + ((i + random(-0.15, 0.15)) / around) * Math.PI * 2
    const out = V(Math.cos(turn), 0, Math.sin(turn))
    const spot = at.clone().addScaledVector(out, r * random(0.55, 0.75)).addScaledVector(UP, r * random(-0.4, -0.12))
    const dome = out.clone().multiplyScalar(0.5).add(away).add(UP).normalize()
    rosette(leaves, random, { ...look, at: spot, dome, tone: light(spot) - under, size: r * size * random(0.7, 0.82), heart: Math.ceil(heart / 2), ring: ring - 1 })
  }
}

// ---------------------------------------------------------------- together

/** One mesh for each bag. The names say the matter: see `sculpted.ts`. */
export function model(name, bags) {
  const group = new THREE.Group()
  group.name = name
  for (const [matter, bag] of Object.entries(bags)) {
    if (!bag?.i.length) continue
    const mesh = new THREE.Mesh(shape(bag), new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.85, side: THREE.DoubleSide }))
    mesh.name = matter
    mesh.castShadow = mesh.receiveShadow = true
    group.add(mesh)
  }
  return group
}
