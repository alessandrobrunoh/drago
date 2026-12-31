import { crown, Leaves, pine as branches, tint, type Clump, type Tier } from './foliage.ts'
import type { Model } from './models.ts'
import { dice } from './noise.ts'
import { Piece } from './sculpture.ts'
import { bark, BURNT_BARK, OAK_BARK, paper, PINE_BARK, rings, Wood, type Joint } from './wood.ts'
import { box, cone } from './solid.ts'

/**
 * Trees, in metres. The wood is sculpted three times smaller, because the relief
 * is made for things as big as a person; the leaves are at their true size.
 */
const SCALE = 3

// Darker than they look: the sun makes them pale.
const OAK_LEAF = tint(0x0a2a33, 0x2c682c, 0x8db238)
const OAK_WARM = tint(0x142f2c, 0x4a7526, 0xb0bb3e)
const BIRCH_LEAF = tint(0x1b4433, 0x5f9433, 0xc3d455)
const BIRCH_WARM = tint(0x2b4a2c, 0x869f33, 0xdacb5a)
const PINE_LEAF = tint(0x08212f, 0x175a4c, 0x74ad54)

/** Roots that leave the foot of a trunk, inside the tile. */
function roots(count: number, r: number, reach: number, high: number, seed: number): Joint[][] {
  const next = dice(seed)
  return Array.from({ length: count }, (_, i) => {
    const angle = ((i + (next() - 0.5) * 0.55) / count) * 2 * Math.PI
    const far = reach * (0.82 + next() * 0.18)
    const bend = angle + (next() - 0.5) * 0.7
    const at = (a: number, d: number, y: number, thick: number): Joint => [Math.cos(a) * d, y, Math.sin(a) * d, thick]
    return [
      at(angle, r * 0.35, high, r * 0.5), at(angle, r * 0.95, high * 0.42, r * 0.42),
      at((angle + bend) / 2, (r + far) * 0.52, high * 0.13, r * 0.31), at(bend, far - r * 0.16, -0.02, r * 0.16),
    ]
  })
}

interface Broad {
  trunk: readonly Joint[]
  limbs: readonly (readonly Joint[])[]
  clumps: readonly Clump[]
  seed: number
}

function oak({ trunk, limbs, clumps, seed }: Broad): Model {
  return {
    sculpt() {
      const wood = new Wood([trunk, ...roots(6, 0.25, 0.49, 0.55, seed), ...limbs], { scale: SCALE, seed, lumps: 0.16 })
      return [new Piece(0.0075).put(wood.solid, bark(wood, OAK_BARK, { twist: 1.6, under: [0.55, 0.85], moss: 0.32, seed }), 'wood')]
    },
    leaves(isFar) {
      const to = new Leaves()
      const inside = clumps.map(([x, y, z, r, tall]): Clump => [x * 0.94, y, z * 0.94, r * 0.94, tall])
      crown(to, { clumps: inside, tint: OAK_LEAF, other: OAK_WARM, seed }, isFar ? 1_120 : 5_000, isFar)
      return to
    },
    triangles: 1_900, far: 380, size: 1024, teams: 1, scale: SCALE, isGrounded: true,
  }
}

function birch({ trunk, limbs, clumps, seed }: Broad): Model {
  return {
    sculpt() {
      const wood = new Wood([trunk, ...roots(5, 0.14, 0.32, 0.3, seed), ...limbs], { scale: SCALE, seed })
      return [new Piece(0.0062).put(wood.solid, paper(wood, [0.72, 1.05], seed), 'wood')]
    },
    leaves(isFar) {
      const to = new Leaves()
      crown(to, { clumps, tint: BIRCH_LEAF, other: BIRCH_WARM, slim: 0.6, lift: 0.42, seed }, isFar ? 1_050 : 4_300, isFar)
      return to
    },
    triangles: 1_500, far: 350, size: 512, teams: 1, scale: SCALE, isGrounded: true,
  }
}

function pine(tall: number, wide: number, rounds: number, lean: number, seed: number): Model {
  const trunkAt = (y: number) => [lean * Math.sin((y / tall) * 2.6), lean * 0.6 * (y / tall)] as const
  const first = 1.0
  const tiers = Array.from({ length: rounds }, (_, i): Tier => {
    const t = i / rounds
    const step = (tall * 0.94 - first) / rounds
    const low = first + i * step
    return [low, wide * (1 - t) ** 0.85 * (i % 2 ? 0.92 : 1) + 0.12, low + step * 1.85]
  })
  return {
    sculpt() {
      const trunk = Array.from({ length: 6 }, (_, i): Joint => {
        const y = (i / 5) * tall * 0.8 - (i ? 0 : 0.03)
        const [x, z] = trunkAt(y)
        return [x, y, z, 0.2 * (1 - i / 6) + 0.02]
      })
      const wood = new Wood([trunk, ...roots(5, 0.2, 0.42, 0.4, seed)], { scale: SCALE, seed, lumps: 0.14 })
      return [new Piece(0.0075).put(wood.solid, bark(wood, PINE_BARK, { under: [0.24, 0.5], moss: 0.2, seed }), 'wood')]
    },
    leaves(isFar) {
      const to = new Leaves()
      branches(to, { tiers, trunk: trunkAt, tint: PINE_LEAF, seed }, isFar ? 1_200 : 5_200, isFar)
      return to
    },
    triangles: 1_000, far: 260, size: 512, teams: 1, scale: SCALE, isGrounded: true,
  }
}

function dead(lines: readonly (readonly Joint[])[], seed: number): Model {
  return {
    sculpt() {
      const wood = new Wood([...lines, ...roots(5, 0.23, 0.49, 0.5, seed)], { scale: SCALE, seed, lumps: 0.22 })
      return [new Piece(0.0068).put(wood.solid, bark(wood, BURNT_BARK, { twist: 5, isLit: true, seed }), 'wood')]
    },
    triangles: 5_000, far: 1_300, size: 1024, teams: 1, scale: SCALE, isGrounded: true,
  }
}

function stump(): Piece[] {
  const wood = new Wood([
    [[0, -0.05, 0, 0.29], [0, 0.2, 0, 0.27], [0.01, 0.62, 0, 0.26]],
    ...roots(6, 0.27, 0.48, 0.38, 5),
    // A branch that was cut too.
    [[0.1, 0.24, 0.12, 0.09], [0.24, 0.37, 0.24, 0.075]],
  ], { scale: 1.6, seed: 5, lumps: 0.18 })
  // The cut leans, and a splinter was left where the tree fell.
  const above = box(1, 0.3, 1).turn(7, 0, -5).at(0, 0.302 + 0.3, 0)
  const left = box(0.05, 0.1, 0.022, 0.006).turn(0, 24, 5).at(-0.075, 0.3, -0.115)
  const top = cone(0.2, 0.5, 0.139, 0.139).cut(above.at(0, 0.006, 0), 0.004)
  const skin = wood.solid.cut(above.grow(0.006), 0.01).cut(cone(0.24, 0.6, 0.136, 0.136), 0.006)
  const material = bark(wood, OAK_BARK, { moss: 0.34, plates: 11, seed: 5 })
  return [new Piece(0.006).put(skin, material, 'wood').put(top, rings, 'wood').put(left, material, 'wood')]
}

export const TREES: Record<string, Model> = {
  'oak-1': oak({
    seed: 1,
    trunk: [[0, -0.03, 0, 0.29], [-0.05, 0.6, 0.02, 0.25], [0.05, 1.3, 0, 0.22], [0.02, 2.1, 0.02, 0.19], [0, 3.4, 0, 0.1]],
    limbs: [
      [[0.02, 1.35, 0, 0.17], [-0.45, 1.85, 0.2, 0.13], [-0.95, 2.6, 0.3, 0.08]],
      [[0.04, 1.6, 0, 0.16], [0.5, 2.1, -0.15, 0.12], [1.0, 2.8, -0.2, 0.07]],
      [[0.03, 1.7, 0, 0.14], [0.15, 2.2, 0.5, 0.1], [0.2, 2.8, 0.9, 0.06]],
    ],
    clumps: [
      [-0.95, 2.95, 0.3, 0.78, 0.62], [0.98, 3.05, -0.2, 0.76, 0.6], [0.3, 2.75, 1.0, 0.74, 0.58], [-0.2, 2.9, -0.95, 0.78, 0.6],
      [-0.4, 3.75, 0.45, 0.76, 0.62], [0.5, 3.85, 0.25, 0.78, 0.62], [0.0, 3.8, -0.55, 0.72, 0.6], [0.02, 4.42, 0.02, 0.66, 0.54],
      [-1.15, 2.4, -0.45, 0.5, 0.4], [0.95, 2.45, 0.65, 0.5, 0.4],
    ],
  }),
  'oak-2': oak({
    seed: 2,
    trunk: [[0, -0.03, 0, 0.29], [0.06, 0.55, -0.03, 0.25], [-0.04, 1.2, 0.02, 0.23], [-0.3, 2.0, 0.05, 0.17], [-0.5, 3.0, 0, 0.1]],
    limbs: [
      [[-0.04, 1.15, 0.02, 0.19], [0.35, 1.75, 0.1, 0.15], [0.8, 2.5, 0.15, 0.09]],
      [[-0.2, 1.75, 0.03, 0.14], [-0.35, 2.2, -0.45, 0.1], [-0.3, 2.8, -0.9, 0.06]],
      [[0.3, 1.7, 0.1, 0.12], [0.45, 2.1, 0.6, 0.08], [0.4, 2.6, 0.9, 0.05]],
    ],
    clumps: [
      [-0.95, 3.15, 0.1, 0.76, 0.6], [1.0, 2.75, 0.15, 0.78, 0.6], [0.35, 2.8, 0.98, 0.72, 0.56], [-0.35, 2.95, -0.98, 0.76, 0.58],
      [0.62, 3.0, -0.75, 0.7, 0.55], [-0.35, 3.95, 0.05, 0.8, 0.64], [0.5, 3.6, 0.25, 0.74, 0.6], [-0.5, 3.1, 0.85, 0.66, 0.52],
      [-0.3, 4.5, -0.1, 0.56, 0.46], [1.35, 2.4, 0.55, 0.4, 0.32],
    ],
  }),
  'birch-1': birch({
    seed: 3,
    trunk: [[0, -0.03, 0, 0.16], [-0.07, 0.8, 0.02, 0.135], [0.03, 1.7, 0, 0.12], [-0.03, 2.7, 0.02, 0.085], [0.02, 3.8, 0, 0.04]],
    limbs: [
      [[0.0, 1.55, 0, 0.085], [0.32, 1.95, 0.08, 0.06], [0.55, 2.4, 0.12, 0.04]],
      [[0.02, 1.9, 0, 0.075], [-0.28, 2.3, -0.12, 0.055], [-0.45, 2.7, -0.2, 0.035]],
    ],
    clumps: [
      [0.55, 2.55, 0.15, 0.52, 0.46], [-0.5, 2.8, -0.22, 0.54, 0.48], [0.0, 2.75, 0.55, 0.46, 0.42], [0.2, 3.0, -0.5, 0.48, 0.44],
      [-0.12, 3.5, 0.18, 0.56, 0.52], [0.25, 3.55, -0.08, 0.5, 0.48], [0.02, 4.08, 0.02, 0.42, 0.44],
    ],
  }),
  'birch-2': birch({
    seed: 4,
    trunk: [[0, -0.03, 0, 0.155], [0.09, 0.7, 0, 0.13], [0.04, 1.5, 0.03, 0.115], [0.14, 2.5, 0, 0.085], [0.1, 3.7, 0, 0.04]],
    limbs: [
      [[0.05, 1.3, 0.02, 0.085], [-0.28, 1.75, 0.1, 0.065], [-0.52, 2.35, 0.16, 0.04]],
      [[0.1, 2.0, 0, 0.07], [0.42, 2.35, -0.15, 0.05], [0.62, 2.75, -0.2, 0.03]],
    ],
    clumps: [
      [-0.55, 2.5, 0.18, 0.52, 0.46], [0.66, 2.85, -0.2, 0.48, 0.43], [0.25, 2.6, 0.5, 0.45, 0.4], [-0.12, 2.9, -0.42, 0.5, 0.45],
      [-0.12, 3.3, 0.22, 0.52, 0.48], [0.34, 3.55, 0.0, 0.52, 0.5], [0.08, 4.05, -0.05, 0.4, 0.44],
    ],
  }),
  'pine-1': pine(5.3, 1.4, 6, 0.05, 6),
  'pine-2': pine(5.0, 1.15, 5, -0.13, 7),
  'dead-tree-1': dead([
    [[0, -0.03, 0, 0.28], [-0.12, 0.7, 0.05, 0.23], [0.1, 1.4, -0.04, 0.19], [0.02, 2.2, 0.08, 0.14], [0.22, 2.9, 0, 0.08], [0.12, 3.5, 0.1, 0.015]],
    [[-0.04, 1.0, 0.02, 0.15], [-0.34, 1.45, 0.13, 0.11], [-0.48, 2.05, 0.05, 0.08],[-0.85, 2.5, 0.2, 0.045], [-0.82, 2.95, 0.12, 0.01]],
    [[-0.5, 1.95, 0.06, 0.07], [-0.78, 2.05, -0.25, 0.045], [-1.05, 2.4, -0.3, 0.01]],
    [[0.06, 1.8, 0.02, 0.12], [0.45, 2.1, -0.2, 0.085], [0.6, 2.55, -0.15, 0.055], [0.95, 2.85, -0.35, 0.01]],
    [[0.55, 2.4, -0.17, 0.05], [0.72, 2.75, 0.12, 0.035], [0.66, 3.1, 0.2, 0.01]],
    [[0.05, 2.2, 0.08, 0.09], [0.0, 2.5, 0.42, 0.055], [-0.2, 2.9, 0.55, 0.01]],
  ], 8),
  'dead-tree-2': dead([
    [[0, -0.03, 0, 0.29], [0.16, 0.6, -0.03, 0.24], [0.02, 1.2, 0.06, 0.2], [-0.28, 1.8, 0, 0.15], [-0.22, 2.5, -0.1, 0.09], [-0.5, 3.1, -0.02, 0.05], [-0.42, 3.45, 0.05, 0.012]],
    [[0.04, 1.15, 0.05, 0.16], [0.33, 1.55, 0.02, 0.12], [0.46, 2.2, 0.15, 0.085], [0.82, 2.65, 0.05, 0.05], [0.78, 3.15, 0.15, 0.01]],
    [[0.46, 2.0, 0.12, 0.07], [0.72, 2.2, 0.42, 0.05], [0.7, 2.6, 0.62, 0.01]],
    [[-0.22, 1.65, 0.02, 0.1], [-0.6, 1.95, 0.2, 0.07], [-0.95, 1.95, 0.42, 0.04], [-1.1, 2.3, 0.46, 0.01]],
    [[-0.24, 2.2, -0.05, 0.08], [0.02, 2.65, -0.32, 0.05], [0.0, 3.05, -0.45, 0.01]],
  ], 9),
  stump: { sculpt: stump, triangles: 1_500, far: 400, size: 512, teams: 1, scale: 1.6, isGrounded: true },
}
