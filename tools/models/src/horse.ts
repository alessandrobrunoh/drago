import { Beast } from './beast.ts'
import { Creature, strike, type Rest } from './creature.ts'
import { GOLD, NIGHT, WHITE } from './heroes.ts'
import { hit, idle, rear, run, type Manner } from './mount-clips.ts'
import { saddle } from './tack.ts'
import { ball, flat, gem, lathe, put, ring, spike, trail, type Toy } from './toy.ts'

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

export function horse(): Toy {
  const [coat, hair, hoof] = [flat(0xb5643a), flat(0xfbe6b4), flat(0x4a3550)]
  const body = new Beast(horseRig(), 0.016, 1.5)
  body.put(trail([
    [0, 1.1, -0.94, 0.12], [0, 1.08, -0.76, 0.32], [0, 1.02, -0.3, 0.335], [0, 1.02, 0.25, 0.35], [0, 1.1, 0.54, 0.3], [0, 1.18, 0.74, 0.1],
  ], { sides: 10 }), coat, { on: ['hips', 'spine', 'chest'] })
  body.put(trail([[0, 1.14, 0.4, 0.31], [0, 1.47, 0.68, 0.26], [0, 1.84, 0.92, 0.2]], { sides: 9, wide: 0.88 }), coat, { on: ['chest', 'neck.1', 'neck.2'] })
  body.larger(1.2, [0, 1.84, 0.92], () => {
    body.put(trail([[0, 1.98, 0.84, 0.1], [0, 1.94, 0.98, 0.21], [0, 1.78, 1.2, 0.185], [0, 1.66, 1.36, 0.13]], { sides: 9, wide: 0.88 }), coat, { on: 'head' })
    // The end of the nose is as pale as the hair.
    body.put(ball(0.155, 0.135, 0.17, 8), hair, { at: put([0, 1.65, 1.37], [35, 0, 0]), on: 'head' })
    body.put(trail([[0, 1.74, 1.02, 0.12], [0, 1.52, 1.3, 0.085]], { sides: 7 }), coat, { on: 'jaw' })
    body.pair(ball(0.024, 0.03, 0.02, 5), NIGHT, { at: put([0.075, 1.68, 1.505], [0, 25, 0]), on: 'head', isBare: true })
    body.pair(ball(0.06, 0.08, 0.03, 7), NIGHT, { at: put([0.165, 1.9, 1.07], [-10, 68, 0]), on: 'head', isBare: true })
    body.pair(ball(0.02, 0.024, 0.014, 5), WHITE, { at: put([0.192, 1.925, 1.09]), on: 'head', isBare: true })
    body.pair(spike(0.08, 0.2, 5), coat, { at: put([0.1, 2.05, 0.93], [-8, 0, -18]), on: 'ear.L' })
    // The bridle.
    body.put(ring(0.172, 0.024, 10, 5), GOLD, { at: put([0, 1.75, 1.25], [36, 0, 0], [0.92, 1.05, 1]), on: 'head' })
    body.put(trail([[0, 2.08, 0.86, 0.1], [0.02, 2.13, 1.02, 0.085], [0.05, 1.98, 1.2, 0.004]], { sides: 6 }), hair, { on: 'head' })
  })
  // Hair in a few large locks, that never fall on the same side.
  for (const [y, z, long, side, bone] of [
    [2.12, 0.8, 0.34, 1, 'head'], [1.92, 0.68, 0.38, -1, 'neck.2'], [1.68, 0.5, 0.38, 1, 'neck.1'], [1.47, 0.34, 0.28, -1, 'chest'],
  ] as const) {
    body.put(trail([[0, y - 0.08, z + 0.09, 0.15], [side * 0.05, y + 0.06, z - 0.05, 0.155], [side * 0.14, y - 0.03, z - long, 0.004]], { sides: 6, wide: 0.8 }), hair, { on: bone })
  }
  body.put(trail([[0, 1.26, -0.86, 0.08], [0, 1.35, -1.04, 0.16], [0, 1.0, -1.2, 0.21], [0.02, 0.62, -1.23, 0.15], [0.04, 0.34, -1.12, 0.005]], { sides: 7 }), hair, { on: ['tail.1', 'tail.2', 'tail.3'] })

  body.leg('fore', [0.19, 0.135, 0.115], coat)
  body.leg('hind', [0.22, 0.19, 0.125, 0.115], coat)
  for (const bone of ['fore.3.L', 'hind.4.L']) {
    const [x, , z] = body.bones.rest(bone).toArray()
    body.pair(lathe([[0.185, 0.12], [0.17, 0.22], [0.115, 0.36]], { sides: 8 }), hair, { at: put([x, 0, z]), on: bone })
    body.pair(lathe([[0.185, 0.0], [0.18, 0.06], [0.145, 0.18]], { sides: 8 }), hoof, { at: put([x, 0, z + 0.04]), on: bone })
  }
  saddle(body, { at: SADDLE, body: [1.02, 0.35, 0.335], front: 0.24, back: 0.6, bones: ['hips', 'spine', 'chest'] })
  body.put(gem(0.08, 0.1, 0.05), GOLD, { at: put([0, 1.2, 0.76], [-12, 0, 0]), on: 'chest' })
  return body
}
