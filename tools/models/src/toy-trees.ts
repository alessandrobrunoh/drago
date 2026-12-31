import type { ToyModel } from './models.ts'
import { FAN, leaf, skirt, upTo } from './toy-leaves.ts'
import { flat, hull, lathe, put, random, ring, Toy, trail, type Dye, type Knot, type Point } from './toy.ts'
import { Vector3 } from 'three'

/**
 * Trees are told apart by their outline: the oak is wide, with large leaves that
 * hang, the birch is tall, with fans on a white trunk, the pine is a pile of skirts.
 */
const LINE = 0.018
/** Leaves of an oak: wide in the middle, and with a long point. */
const DROP = [0.3, 0.9, 1, 0.5, 0] as const

const OAK_WOOD = flat(0x8a5a44)
const PINE_WOOD = flat(0x7a4a44)
const BIRCH_WOOD = flat(0xe9e4e4)
const BIRCH_MARK = flat(0x4a4058)
const DEAD_WOOD = flat(0x7d6a74)
const CUT = flat(0xe0b078)
const CUT_RING = flat(0xb97f50)

/** From the shade to the sun. */
type Greens = readonly [low: Dye, middle: Dye, high: Dye]
const OAK: Greens = [flat(0x3f8a48), flat(0x5fa63e), flat(0x86bf40)]
const BIRCH: Greens = [flat(0x7fae3e), flat(0xa3c544), flat(0xc6d654)]
const PINE: Greens = [flat(0x23665e), flat(0x2f7d66), flat(0x46966a)]

/** Thick roots that hold the ground, inside the tile. */
function roots(toy: Toy, dye: Dye, count: number, r: number, reach: number, high: number, seed: number): void {
  for (let i = 0; i < count; i++) {
    const angle = ((i + random(seed + i) * 0.4) / count) * Math.PI * 2
    const [x, z] = [Math.cos(angle), Math.sin(angle)]
    toy.put(trail([
      [x * r * 0.4, high, z * r * 0.4, r * 0.5], [x * r, high * 0.4, z * r, r * 0.45], [x * reach, -0.03, z * reach, r * 0.14],
    ], { sides: 5, steps: 1 }), dye)
  }
}

/** A tuft of leaves that open from one point, and hang. */
interface Tuft {
  at: Point
  r: number
  leaves: number
  dye: Dye
  turn: number
}

function tuft(toy: Toy, { at, r, leaves, dye, turn }: Tuft, isFan = false): void {
  for (let i = 0; i < leaves; i++) {
    const seed = turn + i * 7.3
    const long = r * (1.14 + random(seed) * 0.22)
    const shape = isFan
      ? leaf({ long, wide: r * 1.02, bend: [40, -58], form: FAN, fold: 0.13 })
      : leaf({ long: long * 1.12, wide: r * 0.9, bend: [38, -72], form: DROP, fold: 0.2 })
    // One over the other, and of two tones: each leaf has to be seen.
    const tone = { ...dye, color: dye.color.clone().multiplyScalar(i % 2 ? 1.08 : 0.86) }
    toy.put(shape, tone, { at: put([at[0], at[1] + (i % 2) * r * 0.12, at[2]], [0, turn + (i * 360) / leaves + random(seed + 1) * 14, 0]) })
  }
}

interface Broad {
  trunk: readonly Knot[]
  limbs: readonly (readonly Knot[])[]
  tufts: readonly Tuft[]
  seed: number
}

const oak = ({ trunk, limbs, tufts, seed }: Broad) => (): Toy => {
  const toy = new Toy({ line: LINE, shade: upTo(4.9, 0.8, 1.06) })
  toy.put(trail(trunk, { sides: 7, steps: 2 }), OAK_WOOD)
  for (const limb of limbs) toy.put(trail(limb, { sides: 5 }), OAK_WOOD)
  roots(toy, OAK_WOOD, 4, 0.24, 0.47, 0.42, seed)
  for (const one of tufts) tuft(toy, one)
  return toy
}

const birch = ({ trunk, limbs, tufts, seed }: Broad) => (): Toy => {
  const toy = new Toy({ line: 0.016, shade: upTo(4.4, 0.84, 1.05) })
  toy.put(trail(trunk, { sides: 7, steps: 2 }), BIRCH_WOOD)
  for (const limb of limbs) toy.put(trail(limb, { sides: 5 }), BIRCH_WOOD)
  roots(toy, BIRCH_WOOD, 3, 0.15, 0.32, 0.26, seed)
  // Few wide marks that go half around it.
  for (const [i, t] of [0.18, 0.4, 0.6, 0.82].entries()) {
    const spot = along(trunk, t * 2.1)
    const angle = i * 2.2 + seed
    const [x, z] = [Math.cos(angle), Math.sin(angle)]
    const r = spot[3] * 0.86
    toy.put(trail([
      [spot[0] + (x * 0.4 - z) * r, spot[1] + 0.03, spot[2] + (z * 0.4 + x) * r, 0.02], [spot[0] + x * r * 1.02, spot[1], spot[2] + z * r * 1.02, 0.07],
      [spot[0] + (x * 0.4 + z) * r, spot[1] - 0.02, spot[2] + (z * 0.4 - x) * r, 0.02],
    ], { sides: 4 }), BIRCH_MARK, { isBare: true })
  }
  for (const one of tufts) tuft(toy, one, true)
  return toy
}

/** The place on a trunk at a height. */
function along(knots: readonly Knot[], y: number): Knot {
  const after = Math.max(1, knots.findIndex((knot) => knot[1] >= y))
  const [a, b] = [knots[after - 1]!, knots[after]!]
  const t = (y - a[1]) / (b[1] - a[1])
  return [0, 1, 2, 3].map((i) => a[i]! + (b[i]! - a[i]!) * t) as unknown as Knot
}

/** Skirts from the lowest: where, how wide and tall, and how much it leans. */
type Tier = readonly [x: number, y: number, z: number, r: number, tall: number, lean: number]

const pine = (tiers: readonly Tier[], seed: number) => (): Toy => {
  const toy = new Toy({ line: LINE, shade: upTo(5.4, 0.82, 1.08) })
  toy.put(trail([[0, -0.03, 0, 0.26], [0.03, 0.5, 0, 0.19], [0, 1.6, 0, 0.16]], { sides: 7 }), PINE_WOOD)
  roots(toy, PINE_WOOD, 4, 0.2, 0.44, 0.34, seed)
  tiers.forEach(([x, y, z, r, tall, lean], i) => {
    const dye = PINE[Math.min(2, Math.floor((i * 3) / tiers.length))]!
    const shape = skirt({ lobes: i === tiers.length - 1 ? 6 : 8, r, tall, notch: 0.66, belly: 0.5, seed: seed + i })
    toy.put(shape, dye, { at: put([x, y, z], [lean * 0.6, i * 27 + seed * 40, lean]) })
  })
  return toy
}

const dead = (limbs: readonly (readonly Knot[])[], seed: number) => (): Toy => {
  const toy = new Toy({ line: LINE, shade: upTo(3.2, 0.78, 1.1) })
  limbs.forEach((limb, i) => toy.put(trail(limb, { sides: i ? 5 : 7, steps: i ? 1 : 2 }), DEAD_WOOD))
  roots(toy, DEAD_WOOD, 4, 0.24, 0.48, 0.44, seed)
  // A hole where an owl could live.
  const [x, y, z, r] = along(limbs[0]!, 0.95)
  toy.put(hull([[0, 0.2], [0.1, 0.1], [0.1, -0.1], [0, -0.2], [-0.1, -0.1], [-0.1, 0.1]].flatMap(([a, b]) => [new Vector3(a, b, -0.05), new Vector3(a! * 0.8, b! * 0.8, 0.03)])),
    flat(0x3a2c44), { at: put([x + r * 0.6, y, z + r * 0.66], [0, 42, 0]), isBare: true })
  return toy
}

function stump(): Toy {
  const toy = new Toy({ line: 0.016, shade: upTo(0.6, 0.8, 1.05) })
  toy.put(lathe([[0.34, -0.03], [0.29, 0.2], [0.31, 0.5]], { sides: 9 }), OAK_WOOD)
  roots(toy, OAK_WOOD, 5, 0.27, 0.46, 0.32, 5)
  // The cut leans to the front, so that its rings are seen.
  const top = put([0, 0.49, 0], [7, 0, -4])
  toy.put(lathe([[0.3, -0.03], [0.32, 0.03], [0.28, 0.07]], { sides: 9 }), CUT, { at: top })
  toy.put(ring(0.17, 0.016, 9, 4), CUT_RING, { at: [top, put([0.02, 0.066, 0], [90, 0, 0])], isBare: true })
  toy.put(lathe([[0.05, 0.05], [0.04, 0.078]], { sides: 6 }), CUT_RING, { at: [top, put([0.02, 0, 0])], isBare: true })
  // A splinter where the tree fell, and a young leaf.
  toy.put(hull([[-0.09, 0], [0.09, 0], [0.05, 0.1], [-0.05, 0.17]].flatMap(([x, y]) => [new Vector3(x, y, -0.03), new Vector3(x, y, 0.03)])), OAK_WOOD, { at: [top, put([-0.09, 0.03, -0.23], [0, 20, 0])] })
  for (const [i, turn] of [60, 150].entries()) {
    toy.put(leaf({ long: 0.26, wide: 0.17, bend: [60, -30] }), OAK[1 + i]!, { at: put([0.27, 0.27, 0.16], [0, turn, 0]) })
  }
  return toy
}

const [low, middle, high] = OAK
const [pale, light, sun] = BIRCH

export const TREES: Record<string, ToyModel> = {
  'oak-1': {
    toy: oak({
      seed: 1,
      trunk: [[0, -0.03, 0, 0.34], [-0.1, 0.65, 0.03, 0.26], [0.1, 1.4, 0, 0.23], [-0.03, 2.3, 0, 0.2], [0, 4.4, 0, 0.1]],
      limbs: [
        [[0.05, 1.4, 0, 0.17], [-0.5, 1.95, 0.25, 0.14], [-0.75, 3.25, 0.45, 0.07]],
        [[0.05, 1.55, 0, 0.17], [0.55, 2.1, 0.05, 0.13], [0.82, 2.95, 0.28, 0.07]],
      ],
      tufts: [
        { at: [-0.1, 2.95, -0.8], r: 0.92, leaves: 5, dye: low, turn: 10 },
        { at: [0.82, 2.95, 0.3], r: 0.95, leaves: 6, dye: middle, turn: 35 },
        { at: [-0.72, 3.3, 0.48], r: 0.98, leaves: 6, dye: middle, turn: 80 },
        { at: [0.05, 4.55, -0.02], r: 1.08, leaves: 6, dye: high, turn: 20 },
      ],
    }),
  },
  'oak-2': {
    toy: oak({
      seed: 2,
      trunk: [[0, -0.03, 0, 0.34], [0.13, 0.6, -0.03, 0.26], [-0.06, 1.25, 0.02, 0.24], [-0.42, 2.1, 0, 0.19], [-0.45, 4.4, 0, 0.1]],
      limbs: [
        [[-0.04, 1.15, 0.02, 0.19], [0.5, 1.7, 0.1, 0.16], [0.8, 3.2, 0.14, 0.08]],
        [[-0.3, 1.8, 0, 0.14], [-0.4, 2.2, 0.5, 0.1], [-0.35, 2.85, 0.76, 0.06]],
      ],
      tufts: [
        { at: [0.05, 2.9, -0.82], r: 0.9, leaves: 5, dye: low, turn: 25 },
        { at: [-0.35, 2.9, 0.76], r: 0.92, leaves: 5, dye: low, turn: 60 },
        { at: [0.78, 3.3, 0.15], r: 1.0, leaves: 6, dye: middle, turn: 5 },
        { at: [-0.5, 4.55, -0.02], r: 1.12, leaves: 6, dye: high, turn: 40 },
      ],
    }),
  },
  'birch-1': {
    toy: birch({
      seed: 3,
      trunk: [[0, -0.03, 0, 0.19], [-0.09, 0.8, 0.02, 0.145], [0.05, 1.7, 0, 0.13], [-0.04, 2.7, 0.02, 0.1], [0.04, 3.9, 0, 0.05]],
      limbs: [[[0, 1.5, 0, 0.09], [0.35, 1.95, 0.1, 0.07], [0.46, 2.45, 0.14, 0.04]]],
      tufts: [
        { at: [0.44, 2.4, 0.16], r: 0.62, leaves: 5, dye: pale, turn: 15 },
        { at: [-0.4, 2.85, -0.1], r: 0.66, leaves: 5, dye: light, turn: 50 },
        { at: [0.18, 3.4, 0.08], r: 0.66, leaves: 5, dye: light, turn: 0 },
        { at: [0.02, 4.15, 0], r: 0.6, leaves: 5, dye: sun, turn: 30 },
      ],
    }),
  },
  'birch-2': {
    toy: birch({
      seed: 4,
      trunk: [[0, -0.03, 0, 0.19], [0.12, 0.7, 0, 0.145], [0.02, 1.5, 0.03, 0.13], [0.18, 2.5, 0, 0.1], [0.08, 3.9, 0, 0.05]],
      limbs: [[[0.03, 1.3, 0.02, 0.09], [-0.34, 1.75, 0.1, 0.07], [-0.48, 2.45, 0.14, 0.04]]],
      tufts: [
        { at: [-0.46, 2.4, 0.14], r: 0.64, leaves: 5, dye: pale, turn: 40 },
        { at: [0.48, 2.75, -0.08], r: 0.66, leaves: 5, dye: pale, turn: 10 },
        { at: [-0.06, 3.4, 0.04], r: 0.7, leaves: 5, dye: light, turn: 65 },
        { at: [0.12, 4.12, 0], r: 0.6, leaves: 5, dye: sun, turn: 20 },
      ],
    }),
  },
  'pine-1': {
    toy: pine([
      [0, 1.05, 0, 1.55, 1.6, 0], [0.04, 1.85, 0, 1.34, 1.55, 3], [-0.04, 2.8, 0, 1.08, 1.4, -4], [0.03, 3.65, 0, 0.82, 1.2, 4], [0, 4.4, 0, 0.55, 1.2, -5],
    ], 1),
  },
  'pine-2': {
    toy: pine([
      [0, 1.15, 0, 1.32, 1.65, 2], [-0.08, 2.05, 0, 1.12, 1.6, 5], [-0.16, 3.1, 0, 0.86, 1.4, 1], [-0.18, 4.05, 0, 0.58, 1.35, -7],
    ], 2),
  },
  'dead-tree-1': {
    toy: dead([
      [[0, -0.03, 0, 0.34], [-0.16, 0.7, 0.05, 0.27], [0.14, 1.45, -0.04, 0.22], [0, 2.3, 0.08, 0.16], [0.28, 3.0, 0, 0.1], [0.14, 3.5, 0.08, 0.015]],
      [[0, 1.05, 0.02, 0.17], [-0.45, 1.5, 0.13, 0.14], [-0.55, 2.1, 0.05, 0.1], [-0.98, 2.75, 0.15, 0.015]],
      [[0.08, 1.7, 0, 0.15], [0.5, 1.95, -0.15, 0.12], [0.6, 2.4, -0.1, 0.08], [0.92, 2.8, -0.25, 0.012]],
      [[-0.5, 1.8, 0.08, 0.08], [-0.85, 1.95, 0.05, 0.06], [-1.02, 2.2, -0.1, 0.01]],
    ], 8),
  },
  'dead-tree-2': {
    toy: dead([
      [[0, -0.03, 0, 0.34], [0.2, 0.6, -0.03, 0.27], [0, 1.25, 0.05, 0.23], [-0.34, 1.9, 0, 0.17], [-0.24, 2.6, -0.06, 0.11], [-0.55, 3.45, 0, 0.012]],
      [[0.02, 1.15, 0.05, 0.18], [0.42, 1.5, 0.03, 0.15], [0.46, 2.15, 0.12, 0.1], [0.84, 2.95, 0.1, 0.012]],
      [[-0.25, 1.7, 0.02, 0.12], [-0.7, 1.9, 0.2, 0.09], [-1.06, 2.4, 0.36, 0.012]],
      [[0.45, 1.8, 0.1, 0.08], [0.62, 2.0, 0.4, 0.06], [0.6, 2.4, 0.58, 0.01]],
    ], 9),
  },
  stump: { toy: stump },
}
