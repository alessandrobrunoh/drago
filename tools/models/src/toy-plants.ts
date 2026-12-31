import type { ToyModel } from './models.ts'
import { BLADE, leaf, POINTED, skirt, upTo, type Leaf } from './toy-leaves.ts'
import { ball, flat, gem, lathe, put, random, Toy, trail, type Dye } from './toy.ts'

/**
 * Small plants. Hundreds are on the screen: few large leaves, no dark line, and
 * colours close to the ones of the ground.
 */
const GRASS = flat(0x6c9840)
const GRASS_DARK = flat(0x52823f)
const DRY = flat(0xa3a04a)
const FERN = flat(0x4a8a4c)
const FERN_LIGHT = flat(0x68a04a)
const BUSH = [flat(0x3f7f48), flat(0x5a9a44), flat(0x7cb04a)] as const
const DEEP = [flat(0x2c6a5c), flat(0x3c8262), flat(0x559a68)] as const
const BERRY = flat(0xd0465a)
const SUN = flat(0xe8b84a)
const RED = flat(0xcf5a5e)
const WHITE = flat(0xe2dce6)
const BLUE = flat(0x7288d2)
const CAP = flat(0xcc4b48)
const STEM = flat(0xe6d8c0)

/** Leaves in a round, that start near the middle. `[x, z]` is the middle. */
function round(toy: Toy, count: number, dyes: readonly Dye[], shape: Leaf, seed: number, { x = 0, y = 0, z = 0, far = 0.03, turn = 0 } = {}): void {
  for (let i = 0; i < count; i++) {
    const angle = turn + ((i + (random(seed + i) - 0.5) * 0.4) * 360) / count
    const size = 0.84 + random(seed * 3 + i) * 0.3
    const k = (angle * Math.PI) / 180
    toy.put(leaf(shape), dyes[i % dyes.length]!, { at: put([x + Math.sin(k) * far, y, z + Math.cos(k) * far], [0, angle, 0], size) })
  }
}

type Three = readonly [Dye, Dye, Dye]

/** Rows of leaves, the inner ones more upright and lighter. */
function bush([low, middle, high]: Three, seed: number, size = 1): Toy {
  const toy = new Toy({ shade: upTo(0.6, 0.78, 1.06) })
  round(toy, 6, [low], { long: 0.54 * size, wide: 0.36, bend: [58, -44] }, seed, { y: 0.02, far: 0.06 })
  round(toy, 5, [middle], { long: 0.58 * size, wide: 0.34, bend: [84, -46] }, seed + 9, { y: 0.16, far: 0.03, turn: 30 })
  round(toy, 3, [high], { long: 0.46 * size, wide: 0.3, bend: [88, -14] }, seed + 17, { y: 0.34, far: 0.02, turn: 10 })
  return toy
}

function berries(): Toy {
  const toy = bush(DEEP, 5, 0.94)
  for (const [x, y, z] of [[0.2, 0.5, 0.16], [0.27, 0.44, 0.09], [-0.18, 0.52, 0.18], [-0.24, 0.46, -0.12], [0.05, 0.46, 0.3], [0.1, 0.58, -0.12]] as const) {
    toy.put(gem(0.055, 0.06), BERRY, { at: put([x, y, z], [10, 30, 0]) })
  }
  return toy
}

/** The cuts on the sides of a fern, only a few of them. */
const JAGGED = [0.25, 1, 0.5, 0.9, 0.36, 0.6, 0] as const

function fern(): Toy {
  const toy = new Toy({ shade: upTo(0.45, 0.76, 1.06) })
  round(toy, 5, [FERN], { long: 0.62, wide: 0.27, bend: [58, -34], form: JAGGED, fold: 0.16 }, 3)
  round(toy, 2, [FERN_LIGHT], { long: 0.62, wide: 0.24, bend: [84, 6], form: JAGGED, fold: 0.16 }, 8, { turn: 50 })
  return toy
}

function grass(dyes: readonly Dye[], seed: number): Toy {
  const toy = new Toy({ shade: upTo(0.3, 0.8, 1.04) })
  round(toy, 4, dyes, { long: 0.36, wide: 0.1, bend: [72, 8], form: BLADE }, seed, { far: 0.06 })
  round(toy, 2, [dyes[0]!], { long: 0.36, wide: 0.1, bend: [90, 48], form: BLADE }, seed + 5, { far: 0.03, turn: 40 })
  return toy
}

/** Where, how tall, and how wide its flower is. */
type Bloom = readonly [x: number, z: number, tall: number, r: number, dye: Dye]

function flowers(blooms: readonly Bloom[], heart: Dye, seed: number): Toy {
  const toy = new Toy({ shade: upTo(0.3, 0.84, 1.04) })
  round(toy, 4, [GRASS_DARK, GRASS], { long: 0.3, wide: 0.12, bend: [55, -20], form: POINTED }, seed, { far: 0.05 })
  for (const [i, [x, z, tall, r, dye]] of blooms.entries()) {
    toy.put(trail([[x * 0.4, 0, z * 0.4, 0.016], [x, tall, z, 0.012]], { sides: 3 }), GRASS_DARK)
    // Upside down it is a cup: five petals joined, that look at the sky.
    const at = put([x, tall, z], [x * -20 + 16, i * 50, x * -40])
    toy.put(skirt({ lobes: 5, r, tall: 0.045, notch: 0.55, belly: 0.6, seed: 1 }), dye, { at })
    toy.put(gem(r * 0.34, 0.03), heart, { at: [at, put([0, 0.045, 0])] })
  }
  return toy
}

function mushrooms(): Toy {
  const toy = new Toy({ shade: upTo(0.3, 0.84, 1.03) })
  for (const [x, z, tall, r, lean] of [[-0.05, -0.04, 0.22, 0.17, 5], [0.14, 0.09, 0.12, 0.105, -14], [-0.12, 0.15, 0.08, 0.08, 14]] as const) {
    const at = put([x, -0.01, z], [6, 0, lean])
    toy.put(lathe([[r * 0.42, 0], [r * 0.3, tall]], { sides: 6 }), STEM, { at })
    toy.put(lathe([[r * 0.7, tall - 0.01], [r, tall + r * 0.12], [r * 0.72, tall + r * 0.66], [r * 0.08, tall + r * 0.94]], { sides: 7 }), CAP, { at })
    // Only the large ones have spots.
    if (r < 0.1) continue
    for (const [angle, up] of [[0.5, 0.62], [2.5, 0.62], [4.5, 0.62]] as const) {
      const far = r * 0.72
      toy.put(ball(r * 0.2, r * 0.09, r * 0.2, 5), STEM, { at: [at, put([Math.sin(angle) * far, tall + r * up, Math.cos(angle) * far], [42, (angle * 180) / Math.PI, 0])] })
    }
  }
  return toy
}

export const PLANTS: Record<string, ToyModel> = {
  'bush-1': { toy: () => bush(BUSH, 1) },
  'bush-2': { toy: berries },
  fern: { toy: fern },
  'grass-1': { toy: () => grass([GRASS, GRASS_DARK], 1) },
  'grass-2': { toy: () => grass([DRY, GRASS], 6) },
  'flowers-1': { toy: () => flowers([[0.02, 0.0, 0.34, 0.105, RED], [0.22, 0.14, 0.26, 0.09, WHITE], [-0.2, 0.14, 0.24, 0.09, RED]], SUN, 1) },
  'flowers-2': { toy: () => flowers([[-0.04, -0.06, 0.33, 0.1, BLUE], [0.2, -0.06, 0.25, 0.085, BLUE], [0.02, 0.22, 0.22, 0.085, BLUE]], SUN, 4) },
  mushrooms: { toy: mushrooms },
}
