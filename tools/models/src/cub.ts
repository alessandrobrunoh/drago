import { cub as sculpture } from '../sculptures/cub.js'
import { Creature, strike, type Rest } from './creature.ts'
import { mounted } from './mount.ts'
import { beat, breath, folded, hit, idle, lunge, over, run, type Manner } from './mount-clips.ts'
import { put } from './toy.ts'
import { Wings } from './wing.ts'

/** The young of Vharok: everything is round, the paws are too big, and it already thinks it is terrible. */

const SADDLE = [1.4, 0.06] as const

/** Behind who rides. */
const wings = new Wings(
  { elbow: [0.32, -0.2], wrist: [0.68, 0.06], tips: [[1.42, -0.3], [1.24, -0.74], [0.86, -0.98], [0.44, -0.94]], root: [0.02, -0.4], arch: 0.4, arm: 0.075 },
  put([0.17, 1.24, -0.24], [-6, 8, 34]),
)

const RESTS: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['hips', 'root', [0, 0.94, -0.42], [0, 0.94, -0.7]],
  ['spine', 'hips', [0, 0.98, -0.16], [0, 0.98, 0.08]],
  ['chest', 'spine', [0, 1.0, 0.14], [0, 1.04, 0.42]],
  ['saddle', 'spine', [0, ...SADDLE]],
  ['neck.1', 'chest', [0, 1.16, 0.46]],
  ['neck.2', 'neck.1', [0, 1.4, 0.66]],
  ['head', 'neck.2', [0, 1.6, 0.78], [0, 1.55, 1.26]],
  ['jaw', 'head', [0, 1.5, 0.84], [0, 1.42, 1.2]],
  // Its ears are two small fans of skin.
  ['ear.L', 'head', [0.17, 1.6, 0.7], [0.42, 1.7, 0.5]],
  ['tail.1', 'hips', [0, 0.92, -0.7]],
  ['tail.2', 'tail.1', [0, 0.74, -1.02]],
  ['tail.3', 'tail.2', [0, 0.5, -1.34]],
  ['tail.4', 'tail.3', [0, 0.4, -1.7], [0, 0.52, -2.04]],
  ['fore.1.L', 'chest', [0.21, 0.9, 0.32]],
  ['fore.2.L', 'fore.1.L', [0.27, 0.56, 0.2]],
  ['fore.3.L', 'fore.2.L', [0.26, 0.15, 0.32], [0.26, 0.05, 0.5]],
  ['hind.1.L', 'hips', [0.19, 0.9, -0.44]],
  ['hind.2.L', 'hind.1.L', [0.28, 0.6, -0.26]],
  ['hind.3.L', 'hind.2.L', [0.265, 0.36, -0.6]],
  ['hind.4.L', 'hind.3.L', [0.265, 0.12, -0.52], [0.265, 0.05, -0.34]],
  ...wings.rests('spine'),
]

const MANNER: Manner = { run: 0.64, far: 0.4, high: 0.24, supple: 0.8, tail: 10, tails: 4 }

const cubRig = () => new Creature({
  rests: RESTS,
  legs: {
    'fore.L': ['fore.1.L', 'fore.2.L', 'fore.3.L'], 'fore.R': ['fore.1.R', 'fore.2.R', 'fore.3.R'],
    'hind.L': ['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 'hind.R': ['hind.1.R', 'hind.2.R', 'hind.3.R', 'hind.4.R'],
  },
  late: {
    'neck.2': 0.02, 'tail.2': 0.05, 'tail.3': 0.1, 'tail.4': 0.15, 'ear.L': 0.04,
    'wing.2.L': 0.03, 'finger.1.L': 0.05, 'finger.2.L': 0.06, 'finger.3.L': 0.07, 'finger.4.L': 0.07,
    'tip.1.L': 0.1, 'tip.2.L': 0.11, 'tip.3.L': 0.12, 'tip.4.L': 0.12,
  },
  clips: [
    idle(MANNER, (share) => {
      const wave = Math.sin((share - 0.1) * Math.PI * 2)
      return { ...folded(1 + wave * 0.03), 'tip.1.*': [0, 0, wave * 2] }
    }),
    // The wings open a little at each jump.
    run(MANNER, (share) => folded(0.8 - 0.2 * Math.sin((share - 0.3) * Math.PI * 2))),
    strike(over(folded(1), lunge(MANNER, { load: { 'wing.1.*': [0, -4, 10] }, bite: { 'wing.1.*': [0, -14, 16], 'finger.1.*': [0, -30, 0], 'finger.2.*': [0, -18, 0] } })), [0.4]),
    strike(breath(MANNER), [0.5]), strike(beat(MANNER), [0.4, 0.78], { more: 1.1 }),
    over(folded(1), hit(MANNER, { 'wing.1.*': [0, -10, 12], 'finger.1.*': [0, -22, 0] })),
  ],
})

export const cub = mounted(() => sculpture(wings.drawn()), {
  rig: cubRig(),
  thick: {
    hips: 0.26, spine: 0.29, chest: 0.3, 'neck.1': 0.2, 'neck.2': 0.17, head: 0.2, 'tail.1': 0.17, 'tail.2': 0.12, 'tail.3': 0.09, 'tail.4': 0.06,
    'fore.1.L': 0.14, 'fore.2.L': 0.095, 'fore.3.L': 0.09, 'hind.1.L': 0.17, 'hind.2.L': 0.12, 'hind.3.L': 0.07, 'hind.4.L': 0.08,
  },
})
