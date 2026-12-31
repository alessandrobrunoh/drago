import { Matrix3, Vector3, type BufferGeometry } from 'three'
import type { ToyModel } from './models.ts'
import { upTo } from './toy-leaves.ts'
import { ball, block, flat, glow, hull, lathe, put, random, Toy, trail, type Dye, type Point } from './toy.ts'

/** Rocks, ores, crystals and what the ancients left: large clean faces, as if cut with a knife. */

const LINE = 0.015

const STONE = flat(0x8b8ca8)
const STONE_TOP = flat(0xb9b9c8)
const STONE_SIDE = flat(0x6f6e92)
const DARK = flat(0x5c587c)
const DARK_TOP = flat(0x7d799e)
const DARK_SIDE = flat(0x474268)
const SAND = flat(0xa89a96)
const SAND_TOP = flat(0xcabcae)
const MARBLE = flat(0xcdc6cc)
const GAP = flat(0x453e5c)
const INK = flat(0x3a3244)
const MOSS = flat(0x76a344)
const OLD_GOLD = flat(0xd9a441)
const BONE = flat(0xe9dcc0)
const HOLLOW = flat(0x4a3a50)

/** What is under a plane: `x a + y b + z c <= d`. */
type Plane = readonly [normal: Vector3, d: number]
const plane = (x: number, y: number, z: number, d: number): Plane => {
  const long = Math.hypot(x, y, z)
  return [new Vector3(x, y, z).divideScalar(long), d / long]
}

/** The shape that is left when all the planes have cut. */
function carve(planes: readonly Plane[]): BufferGeometry {
  const corners: Vector3[] = []
  for (let i = 0; i < planes.length; i++) for (let j = i + 1; j < planes.length; j++) for (let k = j + 1; k < planes.length; k++) {
    const [[a, p], [b, q], [c, r]] = [planes[i]!, planes[j]!, planes[k]!]
    const all = new Matrix3().set(a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z)
    if (Math.abs(all.determinant()) < 1e-4) continue
    const at = new Vector3(p, q, r).applyMatrix3(all.invert())
    if (planes.some(([n, d]) => n.dot(at) > d + 1e-6) || corners.some((other) => other.distanceTo(at) < 1e-4)) continue
    corners.push(at)
  }
  return hull(corners)
}

/** Half sizes, height, and how it is cut. */
interface Stone {
  at?: Point
  size: readonly [x: number, tall: number, z: number]
  seed: number
  sides?: number
  /** How much its top leans, towards which angle. */
  lean?: readonly [much: number, angle: number]
}

/** Straight sides that lean in, large cut corners, and a top that leans. */
function planesOf({ size: [x, tall, z], seed, sides = 6, lean: [much, way] = [0.25, 1] }: Stone, grow = 0): Plane[] {
  const planes: Plane[] = [plane(0, -1, 0, 0.03), plane(Math.cos(way) * much, 1, Math.sin(way) * much, tall + grow)]
  for (let i = 0; i < sides; i++) {
    const angle = ((i + random(seed * 3.7 + i) * 0.55) / sides) * Math.PI * 2
    const [a, c] = [Math.cos(angle), Math.sin(angle)]
    const far = Math.hypot(a * x, c * z) * (0.88 + random(seed * 5.1 + i) * 0.12)
    // The normals are not of one, so what grows is measured along them.
    const up = 0.03 + random(seed * 7.9 + i) * 0.17
    planes.push(plane(a, up, c, far + grow * Math.hypot(1, up)))
    if (i % 2 === 0) planes.push(plane(a, 0.95, c, far * 0.62 + tall * 0.95 * (0.86 + random(seed + i) * 0.08) + grow * Math.hypot(1, 0.95)))
  }
  return planes
}

/** A stone with a lighter top, and with a darker side. `cover` is how much of it is light, from above. */
function stone(toy: Toy, one: Stone, dye: Dye, top?: Dye, side?: Dye, cover = 0.26): void {
  const at = put(one.at)
  toy.put(carve(planesOf(one)), dye, { at })
  // The same shape, a little larger, and cut by a plane that leans.
  if (side) {
    const angle = one.seed * 2.4
    const [x, z] = [Math.cos(angle), Math.sin(angle)]
    toy.put(carve([...planesOf(one, 0.005), plane(-x, 0.12, -z, -one.size[0] * 0.18)]), side, { at, isBare: true })
  }
  if (top) toy.put(carve([...planesOf(one, 0.01).slice(1), plane(0.22, -1, 0.3, -one.size[1] * (1 - cover))]), top, { at, isBare: true })
}

/** One flat carpet, that hangs on one side of a stone. */
function moss(toy: Toy, one: Stone, side: readonly [x: number, z: number], low: number): void {
  toy.put(carve([...planesOf(one, 0.03).slice(1), plane(-side[0], -1, -side[1], -low * one.size[1])]), MOSS, { at: put(one.at) })
}

const boulder = (stones: readonly Stone[], green: readonly [x: number, z: number, low: number]) => (): Toy => {
  const toy = new Toy({ line: LINE, shade: upTo(1.1, 0.84, 1.05) })
  stones.forEach((one) => stone(toy, one, STONE, STONE_TOP, STONE_SIDE))
  moss(toy, stones[0]!, [green[0], green[1]], green[2])
  return toy
}

/** A crystal along y from zero, with a point out of the middle. With `only`, a slice of it: one face that lies over the whole. */
function shard(r: number, long: number, seed = 1, sides = 5, only?: number): BufferGeometry {
  const points = [new Vector3(r * 0.2 * (random(seed) - 0.5), long, r * 0.3 * (random(seed + 1) - 0.5))]
  if (only !== undefined) {
    points.push(new Vector3(0, long * 0.3, 0))
    r += 0.006
  }
  for (let i = 0; i < sides; i++) {
    if (only !== undefined && i !== only && i !== (only + 1) % sides) continue
    const angle = ((i + random(seed + i * 3) * 0.3) / sides) * Math.PI * 2
    points.push(new Vector3(Math.cos(angle) * r * 0.66, 0, Math.sin(angle) * r * 0.66), new Vector3(Math.cos(angle) * r, long * (0.6 + 0.1 * random(seed + i)), Math.sin(angle) * r))
  }
  return hull(points)
}

/** A crystal, with two of its faces lighter. */
function grow(toy: Toy, [x, y, z, leanX, leanZ, r, long, tone]: Growth, tones: readonly Dye[], seed: number): void {
  const at = put([x, y, z], [leanX, 0, leanZ])
  const whole = shard(r, long, seed)
  toy.put(whole, tones[tone]!, { at })
  for (const first of [0, 3]) toy.put(shard(r, long, seed, 5, first), tones[tone + 1]!, { at, isBare: true })
}

/** Where it starts, how it leans around x and z, and its size. */
type Growth = readonly [x: number, y: number, z: number, leanX: number, leanZ: number, r: number, long: number, tone: number]

const ore = (stones: readonly Stone[], growths: readonly Growth[], tones: readonly Dye[], isNugget = false) => (): Toy => {
  const toy = new Toy({ line: LINE, shade: upTo(1, 0.84, 1.04) })
  stones.forEach((one) => stone(toy, one, DARK, DARK_TOP, DARK_SIDE, 0.2))
  growths.forEach((one, i) => {
    if (!isNugget) return grow(toy, one, tones, i + 2)
    const [x, y, z, , , r, tall, tone] = one
    stone(toy, { at: [x, y, z], size: [r, tall, r * 0.92], seed: 40 + i, sides: 5, lean: [0.35, i] }, tones[tone]!, tones[tone + 1]!, undefined, 0.45)
  })
  return toy
}

function crystal(): Toy {
  const toy = new Toy({ line: LINE, shade: upTo(0.5, 0.86, 1.05) })
  stone(toy, { size: [0.43, 0.24, 0.42], seed: 3, lean: [0.1, 1] }, DARK, DARK_TOP, DARK_SIDE, 0.35)
  const tones = [glow(0x7a30e0), glow(0xa45cff), glow(0xd9b2ff)]
  for (const [i, one] of ([
    [0, 0.12, -0.04, 3, -4, 0.19, 1.44, 1], [0.15, 0.14, 0.04, 8, -30, 0.14, 0.72, 0], [-0.15, 0.14, 0.04, 6, 32, 0.13, 0.62, 1], [0.02, 0.14, -0.18, -34, 6, 0.12, 0.6, 0],
  ] as const satisfies readonly Growth[]).entries()) grow(toy, one, tones, i + 1)
  return toy
}

/** Eight flat sides, and a top cut by a plane. */
const drum = (r: number, low: number, high: number, [x, z]: readonly [number, number] = [0, 0]): BufferGeometry => carve([
  plane(0, -1, 0, -low), plane(x, 1, z, high),
  ...Array.from({ length: 8 }, (_, i) => {
    const angle = (i / 8) * Math.PI * 2
    return plane(Math.cos(angle), 0.03, Math.sin(angle), r + 0.03 * low)
  }),
])

function foot(toy: Toy): void {
  toy.put(block(0.88, 0.24, 0.88, 0.05), SAND, { at: put([0, 0.1, 0], [0, 3, 0]) })
  toy.put(lathe([[0.39, 0.2], [0.41, 0.28], [0.34, 0.38]], { sides: 8 }), MARBLE)
}

function pillarOne(): Toy {
  const toy = new Toy({ line: LINE, shade: upTo(2, 0.84, 1.05) })
  foot(toy)
  toy.put(drum(0.31, 0.34, 1.1), MARBLE)
  // The second drum slid a little, and broke.
  toy.put(drum(0.3, 0, 0.72, [0.75, -0.4]), MARBLE, { at: put([0.05, 1.08, -0.02], [2, 14, -4]) })
  stone(toy, { at: [0.34, 0.16, 0.33], size: [0.14, 0.22, 0.13], seed: 4, sides: 5 }, MARBLE)
  stone(toy, { at: [-0.37, 0, 0.37], size: [0.12, 0.34, 0.11], seed: 6, sides: 5 }, MARBLE)
  return toy
}

function pillarTwo(): Toy {
  const toy = new Toy({ line: LINE, shade: upTo(2, 0.84, 1.05) })
  foot(toy)
  toy.put(drum(0.29, 0.34, 1.78), MARBLE)
  for (const y of [0.5, 1.66]) toy.put(lathe([[0.32, y - 0.055], [0.34, y], [0.32, y + 0.055]], { sides: 8 }), OLD_GOLD)
  toy.put(lathe([[0.29, 1.7], [0.42, 1.92]], { sides: 8 }), MARBLE)
  // The slab lost a corner.
  const slab = 0.44
  toy.put(carve([
    plane(1, 0, 0, slab), plane(-1, 0, 0, slab), plane(0, 0, 1, slab), plane(0, 0, -1, slab), plane(0, 1, 0, 2.14), plane(0, -1, 0, -1.9), plane(1, 0.5, 0.8, 0.52 + 1.07),
  ]), SAND_TOP, { at: put([0, 0, 0], [0, 4, 0]) })
  return toy
}

/** Heights of the rows of a wall. The arms are lower than the posts. */
const ROWS = [0, 0.54, 1.06, 1.6] as const
const TONES = [flat(0x9a8c90), SAND, flat(0xb5a79e)] as const

function ruinPost(): Toy {
  const toy = new Toy({ line: LINE, shade: upTo(1.7, 0.84, 1.05) })
  toy.put(block(0.5, 1.5, 0.5, 0.02), GAP, { at: put([0, 0.74, 0]), isBare: true })
  // Each stone sits a little out of place.
  for (const [row, turn, lean, wide] of [[0, 2, 0, 0.62], [1, -4, 1.5, 0.585], [2, 3, -2, 0.61]] as const) {
    const [low, high] = [ROWS[row]! + (row ? 0.012 : -0.04), ROWS[row + 1]! - 0.012]
    toy.put(block(wide, high - low, wide, 0.045), TONES[row]!, { at: put([0, (low + high) / 2, 0], [0, turn, lean]) })
  }
  // Half of the last stone.
  toy.put(carve([
    plane(1, 0.1, 0, 0.3), plane(-1, 0.1, 0, 0.3), plane(0, 0.1, 1, 0.3), plane(0, 0.1, -1, 0.3), plane(0, -1, 0, 0), plane(0.4, 1, 0.18, 0.03),
  ]), SAND_TOP, { at: put([0, 1.58, 0], [0, -5, 0]) })
  return toy
}

/**
 * From the post to the border of the tile. The next tile has the same arm, turned
 * by half: the stones that touch the border are cut flat there, and are the same on
 * the two sides, so that one long stone goes on from a tile to the other.
 */
function ruinArm(): Toy {
  const toy = new Toy({ line: LINE, shade: upTo(1.7, 0.84, 1.05) })
  const [from, to] = [0.16, 0.5]
  toy.put(block(to - from, 1.46, 0.42, 0.001), GAP, { at: put([(from + to) / 2, 0.75, 0]), isBare: true })
  for (const row of [0, 1, 2] as const) {
    const [low, high] = [ROWS[row] + (row ? 0.012 : -0.04), ROWS[row + 1]! - 0.012 - (row === 2 ? 0.05 : 0)]
    const half = [0.27, 0.25, 0.265][row]!
    // Every second row ends at the border instead, and shows a joint.
    const isLong = row !== 1
    const cut = 0.045
    const planes = [
      plane(-1, 0, 0, -from), plane(1, 0, 0, to), plane(0, 1, 0, high), plane(0, -1, 0, -low), plane(0, 0, 1, half), plane(0, 0, -1, half),
      ...[1, -1].flatMap((side) => [plane(0, 1, side, high + half - cut), plane(0, -1, side, half - low - cut)]),
    ]
    if (!isLong) for (const side of [1, -1]) planes.push(plane(1, 0, side, to + half - cut), plane(1, side, 0, to + (side > 0 ? high : -low) - cut))
    // A line around a long stone would also be seen where the two tiles meet.
    toy.put(carve(planes), TONES[row]!, { isBare: isLong })
    if (row === 2) toy.put(carve([
      plane(-1, 0, 0, -from), plane(1, 0, 0, to), plane(0, 1, 0, high - cut), plane(0, -1, 0, cut + 0.022 - high), plane(0, 0, 1, half + 0.012), plane(0, 0, -1, half + 0.012),
    ]), INK, { isBare: true })
  }
  return toy
}

function rubble(): Toy {
  const toy = new Toy({ line: LINE, shade: upTo(0.3, 0.86, 1.05) })
  for (const [x, z, r, tall, seed] of [[-0.08, -0.06, 0.24, 0.25, 1], [0.24, 0.1, 0.17, 0.19, 2], [-0.2, 0.24, 0.16, 0.15, 3], [0.1, 0.3, 0.1, 0.1, 4], [0.2, -0.27, 0.13, 0.13, 5]] as const) {
    stone(toy, { at: [x, 0, z], size: [r, tall, r * 0.9], seed, sides: 5 }, STONE, STONE_TOP, r > 0.15 ? STONE_SIDE : undefined, 0.35)
  }
  return toy
}

/** Quiet stones on the grass, without a line. */
function pebbles(): Toy {
  const toy = new Toy({ shade: upTo(0.16, 0.86, 1.02) })
  for (const [i, [x, z, r, tall]] of ([[-0.09, 0.02, 0.19, 0.17], [0.19, 0.13, 0.13, 0.11], [0.12, -0.2, 0.1, 0.08], [-0.2, 0.25, 0.08, 0.06]] as const).entries()) {
    stone(toy, { at: [x, 0, z], size: [r, tall, r * 0.85], seed: 11 + i, sides: 5, lean: [0.15, i] }, flat([0x8d8c9c, 0xa39890, 0x7c7a92, 0x8d8c9c][i]!))
  }
  return toy
}

/** The skull of a beast with horns, and three ribs that come out of the ground. */
function bones(): Toy {
  const toy = new Toy({ shade: upTo(0.26, 0.82, 1.02) })
  const head = put([-0.1, 0, 0.05], [0, 35, 0], 1.2)
  toy.put(ball(0.115, 0.1, 0.11, 7), BONE, { at: [head, put([0, 0.1, 0])] })
  toy.put(block(0.12, 0.075, 0.15, 0.025), BONE, { at: [head, put([0, 0.05, 0.12], [8, 0, 0])] })
  for (const side of [1, -1]) {
    toy.put(ball(0.034, 0.038, 0.02, 5), HOLLOW, { at: [head, put([side * 0.05, 0.115, 0.095], [-20, side * 26, 0])], isBare: true })
    toy.put(trail([[side * 0.08, 0.14, -0.02, 0.036], [side * 0.18, 0.18, -0.02, 0.03], [side * 0.2, 0.28, 0.04, 0.003]], { sides: 4 }), BONE, { at: head })
  }
  for (const [i, size] of [1, 0.85, 0.65].entries()) {
    const x = 0.09 + i * 0.1
    toy.put(trail([[x, -0.01, -0.24, 0.03], [x + 0.01, 0.2 * size, -0.23, 0.036], [x + 0.03, 0.28 * size, -0.08, 0.03], [x + 0.05, 0.2 * size, 0.08, 0.004]], { sides: 4 }), BONE)
  }
  return toy
}

/** From the darkest: the light faces of a tone are of the next one. */
const COPPER = [flat(0xf0702c), flat(0xff9440), flat(0xffc070)]
const IRON = [flat(0x9fbbe6), flat(0xc6dbf8), flat(0xf6faff)]
const RARE = [glow(0x0ea890), glow(0x22d8a8), glow(0x9cffdc)]

export const ROCKS: Record<string, ToyModel> = {
  'boulder-1': { toy: boulder([
    { at: [-0.05, 0, -0.03], size: [0.4, 1.2, 0.38], seed: 1, lean: [0.45, 0.5] },
    { at: [0.24, 0, 0.24], size: [0.22, 0.52, 0.2], seed: 2, sides: 5 },
    { at: [-0.26, 0, 0.3], size: [0.15, 0.27, 0.14], seed: 3, sides: 5 },
  ], [0.9, 0.5, 0.98]) },
  'boulder-2': { toy: boulder([
    { at: [0.1, 0, -0.03], size: [0.3, 1.24, 0.29], seed: 5, lean: [0.6, 2.6] },
    { at: [-0.19, 0, 0.1], size: [0.23, 0.78, 0.27], seed: 6, sides: 5, lean: [0.4, 2] },
    { at: [0.18, 0, 0.32], size: [0.17, 0.3, 0.14], seed: 7, sides: 5 },
  ], [-0.3, 1.1, 0.96]) },
  'boulder-3': { toy: boulder([
    { at: [0, 0.6, -0.03], size: [0.32, 0.58, 0.32], seed: 9, lean: [0.3, 5] },
    { at: [-0.02, 0, 0], size: [0.43, 0.66, 0.42], seed: 8, lean: [0.12, 1] },
    { at: [-0.31, 0, 0.35], size: [0.14, 0.26, 0.13], seed: 10, sides: 5 },
  ], [-1.4, 1.2, 1.05]) },
  rubble: { toy: rubble },
  'ore-1': { toy: ore([
    { at: [-0.05, 0, -0.05], size: [0.36, 0.62, 0.36], seed: 21, lean: [0.12, 0.8] },
  ], [
    [-0.05, 0.54, -0.05, 0, 0, 0.27, 0.58, 1], [0.29, 0, 0.12, 0, 0, 0.18, 0.44, 0], [-0.08, 0, 0.32, 0, 0, 0.15, 0.32, 1], [-0.2, 0, -0.32, 0, 0, 0.15, 0.36, 0],
  ], COPPER, true) },
  'ore-2': { toy: ore([
    { at: [0.04, 0, -0.05], size: [0.38, 0.72, 0.36], seed: 23, lean: [0.3, 2] }, { at: [-0.26, 0, 0.26], size: [0.18, 0.36, 0.17], seed: 24, sides: 5 },
  ], [
    [0.05, 0.52, -0.07, 2, -6, 0.22, 0.64, 1], [0.18, 0.44, 0, 6, -48, 0.18, 0.4, 0], [-0.14, 0.46, -0.02, 2, 44, 0.18, 0.46, 0], [0.08, 0.32, 0.16, 54, -4, 0.17, 0.34, 1],
  ], IRON) },
  'ore-3': { toy: ore([
    { size: [0.4, 0.6, 0.38], seed: 25, lean: [0.25, 4] }, { at: [0.25, 0, -0.27], size: [0.18, 0.32, 0.16], seed: 26, sides: 5 },
  ], [
    [0, 0.42, -0.04, 0, 5, 0.21, 0.72, 1], [0.15, 0.38, 0, 4, -44, 0.17, 0.46, 0], [-0.15, 0.38, 0, 4, 44, 0.17, 0.46, 1], [0.02, 0.3, 0.16, 54, 0, 0.16, 0.36, 0],
  ], RARE) },
  crystal: { toy: crystal },
  'pillar-1': { toy: pillarOne },
  'pillar-2': { toy: pillarTwo },
  'ruin-post': { toy: ruinPost },
  'ruin-arm': { toy: ruinArm },
  pebbles: { toy: pebbles },
  bones: { toy: bones },
}
