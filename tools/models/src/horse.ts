import { horse as sculpture } from '../sculptures/horse.js'
import { Creature, strike, type Rest } from './creature.ts'
import { mounted } from './mount.ts'
import { hit, idle, rear, run, type Manner } from './mount-clips.ts'

/** The war horse: a neck like a tree, hooves like hammers, and hair that is combed every morning. */

const SADDLE = [1.52, 0.02] as const

const RESTS: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['hips', 'root', [0, 1.14, -0.5], [0, 1.12, -0.8]],
  ['spine', 'hips', [0, 1.18, -0.2], [0, 1.18, 0.12]],
  ['chest', 'spine', [0, 1.18, 0.16], [0, 1.2, 0.5]],
  ['saddle', 'spine', [0, ...SADDLE]],
  ['neck.1', 'chest', [0, 1.32, 0.56]],
  ['neck.2', 'neck.1', [0, 1.62, 0.8]],
  ['head', 'neck.2', [0, 1.88, 0.98], [0, 1.6, 1.4]],
  ['jaw', 'head', [0, 1.76, 1.0], [0, 1.52, 1.32]],
  ['ear.L', 'head', [0.065, 1.98, 0.99], [0.09, 2.14, 1.02]],
  ['tail.1', 'hips', [0, 1.3, -0.84]],
  ['tail.2', 'tail.1', [0, 1.2, -1.02]],
  ['tail.3', 'tail.2', [0, 0.9, -1.12], [0, 0.45, -1.14]],
  ['fore.1.L', 'chest', [0.19, 1.05, 0.46]],
  ['fore.2.L', 'fore.1.L', [0.205, 0.58, 0.5]],
  ['fore.3.L', 'fore.2.L', [0.205, 0.18, 0.46], [0.205, 0.05, 0.54]],
  ['hind.1.L', 'hips', [0.18, 1.1, -0.56]],
  ['hind.2.L', 'hind.1.L', [0.22, 0.8, -0.4]],
  ['hind.3.L', 'hind.2.L', [0.215, 0.52, -0.76]],
  ['hind.4.L', 'hind.3.L', [0.21, 0.18, -0.7], [0.21, 0.05, -0.62]],
]

const MANNER: Manner = { run: 0.68, far: 0.44, high: 0.34, supple: 0.45, tail: -26, tails: 3 }

const horseRig = () => new Creature({
  rests: RESTS,
  legs: {
    'fore.L': ['fore.1.L', 'fore.2.L', 'fore.3.L'], 'fore.R': ['fore.1.R', 'fore.2.R', 'fore.3.R'],
    'hind.L': ['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 'hind.R': ['hind.1.R', 'hind.2.R', 'hind.3.R', 'hind.4.R'],
  },
  late: { 'neck.2': 0.02, 'tail.2': 0.06, 'tail.3': 0.12, 'ear.L': 0.04 },
  clips: [idle(MANNER), run(MANNER), strike(rear(MANNER), [0.6]), hit(MANNER)],
})

export const horse = mounted(sculpture, {
  rig: horseRig(),
  thick: {
    hips: 0.3, spine: 0.33, chest: 0.32, 'neck.1': 0.23, 'neck.2': 0.18, head: 0.13, 'ear.L': 0.035, 'tail.1': 0.07, 'tail.2': 0.09, 'tail.3': 0.1,
    'fore.1.L': 0.12, 'fore.2.L': 0.07, 'fore.3.L': 0.08, 'hind.1.L': 0.16, 'hind.2.L': 0.11, 'hind.3.L': 0.07, 'hind.4.L': 0.08,
  },
})
