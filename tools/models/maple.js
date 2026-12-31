/**
 * The maple of `docs/designs/reference-tree.png`, painted like the ones of `reference.png`.
 *
 * The trunk is made of thick cords wound around each other. Down they part and become the
 * roots, up they part and become the branches: one sculpture, with no joints. The crown is
 * made of separate clumps, each a few rosettes of large leaves that hang down.
 *
 * It stands on y = 0, with the foot of the trunk near the origin.
 */
import * as THREE from 'three'
import { Statue, dice } from './sculpt.js'
import { LEAF, Leaves, V, clump, coat, model, rosette, stops, thicket, timber } from './sculptures/growth.js'
import { stone } from './stone.js'

const BARK = stops([0, 0x1c1019], [0.35, 0x3d2630], [0.7, 0x6d4a4c], [1, 0xb07d68])
const RED = stops([0, 0x2c0a20], [0.22, 0x541029], [0.42, 0x861a30], [0.62, 0xb52d35], [0.82, 0xd64a3f], [1, 0xef7a5c])
const GOLD = stops([0, 0x6d1029], [0.4, 0xd0482c], [0.8, 0xf58a42], [1, 0xffb45e])

/** The one of the page where the models are judged, wide as in the picture. */
const WIDE = {
  tall: 4.2,
  // It leans to a side, then comes back.
  trunk: [V(-0.12, 0.05, 0), V(-0.06, 0.36, 0.02), V(0.17, 0.74, 0.05), V(0.27, 1.06, 0.02), V(0.17, 1.38, -0.02), V(0, 1.62, -0.02)],
  twist: 3.2,
  cords: [
    { to: 3.26, thick: 0.125, root: 1.05, branch: [[-0.34, 1.84, 0.1], [-0.78, 1.96, 0.18], [-1.22, 2.1, 0.2]] },
    { to: 1.96, thick: 0.1, root: 0.9, branch: [[-0.02, 1.94, 0.26], [-0.14, 2.14, 0.66], [-0.1, 2.34, 1.06]] },
    { to: 0.7, thick: 0.12, root: 1.1, branch: [[0.42, 1.7, 0.1], [0.84, 1.84, 0.24], [1.24, 2.08, 0.2]] },
    { to: -0.56, thick: 0.13, root: 0.95, branch: [[0.22, 2.0, -0.06], [0.44, 2.42, -0.08], [0.4, 2.98, -0.02]] },
    { to: -1.82, thick: 0.105, root: 0.85, branch: [[-0.12, 1.92, -0.3], [-0.2, 2.2, -0.7], [-0.12, 2.42, -1.08]] },
  ],
  /** Where the clumps are, and how large; `from` is the cord whose branch goes there. */
  clumps: [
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
  ],
  /** The stones that the roots hold: where they are, and their radius. */
  stones: [[-0.12, 0.42, 0.15], [-0.42, 0.46, 0.1], [0.5, 0.52, 0.11], [0.42, -0.3, 0.13]],
  shoots: [[-0.5, 0.2, 0.3], [0.42, 0.18, 0.26], [0.18, -0.5, 0.3], [-0.72, -0.25, 0.24]],
  step: 0.021,
  leaf: { leaf: LEAF.large, size: 1.3, ring: 8, heart: 4, around: 3, under: 0.3, vary: 0.08 },
}

/** Those of the game: narrower and taller, or the people would have no room. */
const TALL = {
  tall: 4.75,
  trunk: [V(-0.1, 0.05, 0), V(-0.05, 0.4, 0.02), V(0.15, 0.85, 0.05), V(0.22, 1.25, 0.02), V(0.12, 1.65, -0.02), V(-0.02, 1.95, -0.02)],
  twist: 3.2,
  cords: [
    { to: 3.26, thick: 0.135, root: 0.82, branch: [[-0.3, 2.2, 0.08], [-0.7, 2.42, 0.14], [-1.0, 2.66, 0.12]] },
    { to: 1.96, thick: 0.11, root: 0.72, branch: [[0, 2.28, 0.26], [-0.1, 2.56, 0.58], [-0.05, 2.8, 0.82]] },
    { to: 0.7, thick: 0.13, root: 0.8, branch: [[0.38, 2.05, 0.1], [0.75, 2.24, 0.2], [1.02, 2.55, 0.14]] },
    { to: -0.56, thick: 0.14, root: 0.75, branch: [[0.15, 2.4, -0.06], [0.28, 2.95, -0.08], [0.22, 3.6, 0]] },
    { to: -1.82, thick: 0.115, root: 0.7, branch: [[-0.1, 2.3, -0.28], [-0.18, 2.62, -0.6], [-0.1, 2.9, -0.82]] },
  ],
  clumps: [
    { at: [0.15, 4.32, 0], r: 0.52, from: 3 },
    { at: [0.78, 3.8, 0.12], r: 0.5, from: 3 },
    { at: [-0.58, 3.72, 0.14], r: 0.52, from: 3 },
    { at: [0.12, 3.56, -0.74], r: 0.5, from: 3 },
    { at: [0.05, 3.28, 0.86], r: 0.52, from: 1 },
    { at: [-1.18, 3.08, -0.16], r: 0.5, from: 0 },
    { at: [1.24, 3.05, -0.28], r: 0.5, from: 2 },
    { at: [-0.86, 2.68, 0.88], r: 0.5, from: 0 },
    { at: [0.94, 2.66, 0.9], r: 0.5, from: 2 },
    { at: [-0.5, 2.88, -1.12], r: 0.5, from: 4 },
    { at: [0.72, 2.78, -1.12], r: 0.48, from: 4 },
  ],
  stones: [[-0.1, 0.36, 0.13], [-0.4, 0.36, 0.09], [0.42, 0.4, 0.1], [0.36, -0.28, 0.12]],
  shoots: [[-0.46, 0.14, 0.28], [0.3, 0.2, 0.24], [0.14, -0.46, 0.28]],
  step: 0.024,
  leaf: { leaf: LEAF.maple, size: 1.28, ring: 8, heart: 3, around: 3, under: 0.34, vary: 0.09 },
}

/** Its trunk forks low: one crown is high at the left, the other low at the right. */
const FORKED = {
  ...TALL,
  tall: 4.6,
  trunk: [V(0.1, 0.05, 0), V(0.05, 0.38, -0.02), V(-0.17, 0.78, -0.05), V(-0.22, 1.12, 0), V(-0.08, 1.45, 0.03), V(0.05, 1.7, 0.02)],
  twist: -2.7,
  cords: [
    { to: 0.1, thick: 0.14, root: 0.78, branch: [[0.44, 1.92, 0.05], [0.82, 2.25, 0.08], [0.98, 2.7, 0.06]] },
    { to: 3.5, thick: 0.145, root: 0.8, branch: [[-0.16, 2.2, -0.02], [-0.48, 2.75, 0.02], [-0.52, 3.45, 0]] },
    { to: 1.5, thick: 0.115, root: 0.7, branch: [[0.03, 2.05, 0.3], [0.08, 2.3, 0.64], [0, 2.55, 0.92]] },
    { to: -1.3, thick: 0.115, root: 0.74, branch: [[0.12, 2.05, -0.3], [0.2, 2.4, -0.62], [0.24, 2.75, -0.86]] },
    { to: 2.5, thick: 0.12, root: 0.72, branch: [[-0.36, 1.95, 0.16], [-0.8, 2.12, 0.26], [-1.06, 2.4, 0.22]] },
  ],
  clumps: [
    { at: [-0.48, 4.18, 0], r: 0.54, from: 1 },
    { at: [-1.08, 3.6, 0.2], r: 0.5, from: 1 },
    { at: [-0.05, 3.72, 0.52], r: 0.5, from: 1 },
    { at: [-0.42, 3.62, -0.68], r: 0.5, from: 1 },
    { at: [0.9, 3.38, 0.08], r: 0.52, from: 0 },
    { at: [1.26, 2.82, -0.52], r: 0.5, from: 0 },
    { at: [1.18, 2.7, 0.68], r: 0.5, from: 0 },
    { at: [0.42, 3.12, -1.0], r: 0.5, from: 3 },
    { at: [-0.62, 2.8, -1.2], r: 0.48, from: 3 },
    { at: [0.12, 2.82, 1.14], r: 0.52, from: 2 },
    { at: [-0.98, 2.62, 0.88], r: 0.5, from: 4 },
  ],
  stones: [[0.2, 0.36, 0.13], [-0.34, 0.34, 0.12], [0.5, -0.24, 0.1]],
  shoots: [[0.5, 0.2, 0.28], [-0.4, -0.24, 0.28], [-0.12, 0.44, 0.24]],
}

export const FORMS = { wide: WIDE, tall: TALL, forked: FORKED }

/** A maple. The same `seed` gives always the same tree. */
export function maple(seed = 1, form = FORMS.wide) {
  const random = dice(seed * 7919 + 13)
  for (let i = 0; i < 5; i++) random()
  const jitter = () => random(-0.09, 0.09)
  const clumps = form.clumps.map(({ at, r, from }) => ({ at: V(...at).add(V(jitter(), jitter(), jitter())), r: r * random(0.94, 1.08), from }))

  const statue = new Statue()
  const { chains } = timber(random, { ...form, clumps })
  const field = thicket(chains)
  // Only the lower part is seen from near: the boughs are under the leaves.
  const { step } = form
  const paint = coat(field, BARK, { base: 0.56, deep: 0.62, brush: [16, 5, 16] })
  statue.sculpt('maple-wood', field, [
    [-2, step * 1.3, -0.45, step, 0.55, step * 1.3, 2.05],
    [-0.05, step, 1.75, step * 1.3, form.tall],
    [-1.6, step * 1.3, -0.42, step, 0.45, step * 1.3, 1.6],
  ], paint)
  for (const [x, z, r] of form.stones) stone(statue, random, x, z, r)

  const leaves = new Leaves()
  const look = { ...form.leaf, colors: RED, gold: GOLD, tall: form.tall }
  for (const one of clumps) clump(leaves, random, clumps, one, look)
  // Young shoots at the foot.
  for (const [x, z, size] of form.shoots) {
    rosette(leaves, random, { ...look, at: V(x + jitter(), 0.17, z + jitter()), dome: V(x, 1.6, z).normalize(), tone: 0.5, size, heart: 3, ring: 7 })
  }

  const group = model('maple', { 'maple-leaves': leaves, ...statue.bags })
  const { max } = new THREE.Box3().setFromObject(group, true)
  const size = form.tall / max.y
  for (const { geometry } of group.children) geometry.scale(size, size, size)
  return group
}
