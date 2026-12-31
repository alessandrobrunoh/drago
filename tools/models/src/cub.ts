import { Beast } from './beast.ts'
import { Creature, strike, type Rest } from './creature.ts'
import { IVORY, NIGHT, WHITE } from './heroes.ts'
import { beat, breath, folded, hit, idle, lunge, over, run, type Manner } from './mount-clips.ts'
import { saddle } from './tack.ts'
import { ball, flat, glow, put, spike, trail, type Toy } from './toy.ts'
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

export function cub(): Toy {
  const [hide, belly, skin] = [flat(0xe8503c), flat(0xffce73), flat(0x8c3585)]
  const body = new Beast(cubRig(), 0.016, 1.4)
  body.put(trail([
    [0, 0.88, -0.8, 0.16], [0, 0.88, -0.5, 0.3], [0, 0.89, -0.1, 0.315], [0, 0.92, 0.25, 0.34], [0, 1.03, 0.5, 0.23],
  ], { sides: 9 }), hide, { on: ['hips', 'spine', 'chest'] })
  body.put(trail([[0, 1.04, 0.36, 0.26], [0, 1.32, 0.6, 0.21], [0, 1.56, 0.76, 0.2]], { sides: 8 }), hide, { on: ['chest', 'neck.1', 'neck.2'] })
  // One pale bib from the chin to the belly.
  body.put(trail([[0, 1.38, 0.78, 0.14], [0, 1.12, 0.64, 0.19], [0, 0.84, 0.42, 0.27], [0, 0.72, 0.0, 0.24]], { sides: 7 }), belly, { on: ['chest', 'neck.1', 'neck.2', 'spine'] })
  body.larger(1.18, [0, 1.52, 0.8], () => {
    body.put(ball(0.31, 0.265, 0.29, 9), hide, { at: put([0, 1.68, 0.86]), on: 'head' })
    body.put(trail([[0, 1.63, 0.98, 0.2], [0, 1.58, 1.2, 0.16], [0, 1.57, 1.32, 0.09]], { sides: 7, wide: 1.15 }), hide, { on: 'head' })
    body.put(trail([[0, 1.48, 0.86, 0.16], [0, 1.45, 1.14, 0.12], [0, 1.46, 1.25, 0.06]], { sides: 7, wide: 1.25 }), belly, { on: 'jaw' })
    body.pair(ball(0.085, 0.1, 0.035, 7), WHITE, { at: put([0.195, 1.735, 1.06], [-10, 42, 0]), on: 'head', isBare: true })
    body.pair(ball(0.052, 0.074, 0.03, 6), NIGHT, { at: put([0.196, 1.73, 1.085], [-10, 40, 0]), on: 'head', isBare: true })
    // Already angry, or it would like to be.
    body.pair(trail([[0.1, 1.83, 1.06, 0.032], [0.27, 1.87, 0.94, 0.036]], { sides: 4 }), skin, { on: 'head', isBare: true })
    body.pair(spike(0.028, 0.1, 4), IVORY, { at: put([0.13, 1.5, 1.2], [180, 0, 0]), on: 'head', isBare: true })
    body.pair(trail([[0.13, 1.86, 0.76, 0.09], [0.23, 1.98, 0.6, 0.075], [0.22, 2.04, 0.4, 0.004]], { sides: 6 }), IVORY, { on: 'head' })
    body.pair(spike(0.14, 0.32, 5), skin, { at: put([0.25, 1.66, 0.72], [-40, 0, -72], [1, 1, 0.4]), on: 'ear.L' })
  })
  // Fire at the end of the tail: it cannot be put out.
  body.put(trail([[0, 0.92, -0.62, 0.21], [0, 0.74, -1.02, 0.15], [0, 0.5, -1.34, 0.105], [0, 0.4, -1.7, 0.075]], { sides: 7 }), hide, { on: ['hips', 'tail.1', 'tail.2', 'tail.3'] })
  body.put(trail([[0, 0.4, -1.64, 0.07], [0, 0.46, -1.8, 0.15], [0, 0.58, -1.98, 0.09], [0, 0.76, -2.1, 0.004]], { sides: 6 }), glow(0xff9a2e), { on: 'tail.4' })
  for (const [y, z, tall, bone] of [[1.56, 0.44, 0.26, 'neck.2'], [0.98, -0.82, 0.24, 'tail.1'], [0.74, -1.14, 0.2, 'tail.2']] as const) body.fin([y, z], tall, skin, bone, z < 0 ? -30 : 40)

  body.leg('fore', [0.18, 0.14, 0.13], hide).paw('fore.3.L', 0.19, hide)
  body.leg('hind', [0.24, 0.2, 0.12, 0.12], hide).paw('hind.4.L', 0.185, hide)
  wings.put(body, ['spine'], { hide, skin, claw: IVORY })
  saddle(body, { at: SADDLE, body: [0.89, 0.345, 0.335], front: 0.22, back: 0.3, bones: ['hips', 'spine', 'chest'] })
  return body
}
