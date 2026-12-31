import { Beast } from './beast.ts'
import { Creature, strike, type Rest } from './creature.ts'
import { IVORY, NIGHT } from './heroes.ts'
import { hit, idle, lunge, run, type Manner } from './mount-clips.ts'
import { saddle } from './tack.ts'
import { ball, flat, gem, glow, put, spike, trail, type Toy } from './toy.ts'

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

export function wolf(): Toy {
  // Neither blue nor red: those are the sides.
  const [fur, snow, ice] = [flat(0x5f5aa6), flat(0xeaf2ff), glow(0x7fe6ff)]
  const body = new Beast(wolfRig(), 0.016, 1.4)
  body.put(trail([
    [0, 0.98, -0.84, 0.12], [0, 0.96, -0.64, 0.28], [0, 0.95, -0.2, 0.275], [0, 0.95, 0.25, 0.36], [0, 1.04, 0.55, 0.26],
  ], { sides: 10 }), fur, { on: ['hips', 'spine', 'chest'] })
  // Snow around the neck: the widest thing of it.
  body.put(trail([[0, 1.04, 0.36, 0.3], [0, 1.2, 0.55, 0.36], [0, 1.42, 0.74, 0.24]], { sides: 10, wide: 1.05 }), snow, { on: ['chest', 'neck.1', 'neck.2'] })
  for (const [turn, long] of [[-116, 0.3], [-70, 0.36], [-26, 0.32], [26, 0.32], [70, 0.36], [116, 0.3]] as const) {
    body.put(spike(0.14, long, 5), snow, { at: [put([0, 1.2, 0.52], [-40, 0, 0]), put([0, 0, 0], [0, 0, turn]), put([0, 0.27, 0.06], [-52, 0, 0])], on: ['chest', 'neck.1'] })
  }
  body.larger(1.24, [0, 1.42, 0.86], () => {
    body.put(ball(0.25, 0.215, 0.23, 10), fur, { at: put([0, 1.58, 0.9]), on: 'head' })
    body.put(trail([[0, 1.53, 1.0, 0.155], [0, 1.49, 1.22, 0.115], [0, 1.48, 1.33, 0.08]], { sides: 8, wide: 1.1 }), snow, { on: 'head' })
    body.put(ball(0.062, 0.046, 0.045, 6), NIGHT, { at: put([0, 1.535, 1.4]), on: 'head', isBare: true })
    body.put(trail([[0, 1.41, 0.94, 0.12], [0, 1.37, 1.24, 0.075]], { sides: 7, wide: 1.1 }), snow, { on: 'jaw' })
    body.pair(spike(0.024, 0.1, 4), IVORY, { at: put([0.085, 1.45, 1.26], [180, 0, 0]), on: 'head', isBare: true })
    // Cheeks, ears and eyes: all of them pointed.
    body.pair(spike(0.1, 0.27, 5), snow, { at: put([0.18, 1.5, 0.9], [-50, 0, -112]), on: 'head' })
    body.pair(spike(0.13, 0.27, 5), fur, { at: put([0.145, 1.69, 0.84], [-10, 0, -20], [1, 1, 0.6]), on: 'ear.L' })
    body.pair(spike(0.075, 0.16, 3), snow, { at: put([0.15, 1.72, 0.89], [-10, 0, -20], [1, 1, 0.5]), on: 'ear.L', isBare: true })
    body.pair(ball(0.066, 0.04, 0.022, 7), ice, { at: put([0.135, 1.63, 1.088], [-14, 30, 22]), on: 'head', isBare: true })
  })
  // The winter that it carries, behind who rides.
  for (const [x, y, z, tall, lean] of [[0, 1.27, -0.6, 0.36, 0], [0.15, 1.19, -0.56, 0.26, -28], [-0.15, 1.19, -0.6, 0.24, 28]] as const) {
    body.put(gem(tall * 0.32, tall), ice, { at: put([x, y, z], [-32, 0, lean]), on: 'hips' })
  }
  body.put(trail([[0, 1.06, -0.72, 0.1], [0, 1.12, -0.98, 0.2], [0, 1.0, -1.28, 0.25], [0, 0.88, -1.5, 0.16]], { sides: 8 }), fur, { on: ['tail.1', 'tail.2', 'tail.3'] })
  body.put(trail([[0, 0.96, -1.36, 0.235], [0, 0.84, -1.58, 0.15], [0, 0.84, -1.8, 0.004]], { sides: 7 }), snow, { on: 'tail.3' })

  body.leg('fore', [0.2, 0.15, 0.13], fur).paw('fore.3.L', 0.19, snow, NIGHT)
  body.leg('hind', [0.24, 0.2, 0.115, 0.115], fur).paw('hind.4.L', 0.18, snow, NIGHT)
  saddle(body, { at: SADDLE, body: [0.95, 0.3, 0.29], front: 0.24, back: 0.42, bones: ['hips', 'spine', 'chest'] })
  return body
}
