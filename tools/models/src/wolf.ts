import { wolf as sculpture } from '../sculptures/wolf.js'
import { Creature, strike, type Rest } from './creature.ts'
import { mounted } from './mount.ts'
import { hit, idle, lunge, run, type Manner } from './mount-clips.ts'

/** The wolf of the frozen peaks: winter has grown on its back, and it never melts. */

const SADDLE = [1.4, -0.03] as const

const RESTS: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['hips', 'root', [0, 1.02, -0.46], [0, 1.02, -0.72]],
  ['spine', 'hips', [0, 1.05, -0.18], [0, 1.05, 0.08]],
  ['chest', 'spine', [0, 1.05, 0.14], [0, 1.08, 0.44]],
  ['saddle', 'spine', [0, ...SADDLE]],
  ['neck.1', 'chest', [0, 1.18, 0.5]],
  ['neck.2', 'neck.1', [0, 1.36, 0.7]],
  ['head', 'neck.2', [0, 1.5, 0.86], [0, 1.44, 1.3]],
  ['jaw', 'head', [0, 1.4, 0.92], [0, 1.34, 1.24]],
  ['ear.L', 'head', [0.1, 1.64, 0.84], [0.15, 1.86, 0.8]],
  ['tail.1', 'hips', [0, 1.08, -0.72]],
  ['tail.2', 'tail.1', [0, 1.04, -1.0]],
  ['tail.3', 'tail.2', [0, 0.88, -1.28], [0, 0.72, -1.6]],
  ['fore.1.L', 'chest', [0.19, 0.96, 0.36]],
  ['fore.2.L', 'fore.1.L', [0.225, 0.62, 0.22]],
  ['fore.3.L', 'fore.2.L', [0.215, 0.15, 0.34], [0.215, 0.05, 0.5]],
  ['hind.1.L', 'hips', [0.17, 0.98, -0.5]],
  ['hind.2.L', 'hind.1.L', [0.225, 0.66, -0.32]],
  ['hind.3.L', 'hind.2.L', [0.22, 0.4, -0.72]],
  ['hind.4.L', 'hind.3.L', [0.215, 0.12, -0.63], [0.215, 0.05, -0.47]],
]

const MANNER: Manner = { run: 0.62, far: 0.5, high: 0.24, supple: 1.1, tail: 16, tails: 3 }

const wolfRig = () => new Creature({
  rests: RESTS,
  legs: {
    'fore.L': ['fore.1.L', 'fore.2.L', 'fore.3.L'], 'fore.R': ['fore.1.R', 'fore.2.R', 'fore.3.R'],
    'hind.L': ['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 'hind.R': ['hind.1.R', 'hind.2.R', 'hind.3.R', 'hind.4.R'],
  },
  late: { 'neck.2': 0.02, 'tail.2': 0.06, 'tail.3': 0.12, 'ear.L': 0.03 },
  clips: [idle(MANNER), run(MANNER), strike(lunge(MANNER), [0.4]), hit(MANNER)],
})

export const wolf = mounted(sculpture, {
  rig: wolfRig(),
  thick: {
    hips: 0.24, spine: 0.26, chest: 0.3, 'neck.1': 0.27, 'neck.2': 0.22, head: 0.17, 'ear.L': 0.045, 'tail.1': 0.1, 'tail.2': 0.14, 'tail.3': 0.14,
    'fore.1.L': 0.13, 'fore.2.L': 0.08, 'fore.3.L': 0.07, 'hind.1.L': 0.16, 'hind.2.L': 0.11, 'hind.3.L': 0.065, 'hind.4.L': 0.07,
  },
})
