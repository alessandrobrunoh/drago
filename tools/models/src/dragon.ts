import { Beast } from './beast.ts'
import { Creature, type Rest } from './creature.ts'
import { DRAGON_CLIPS } from './dragon-clips.ts'
import { IVORY } from './heroes.ts'
import { ball, block, flat, glow, plate, put, spike, trail, type Knot, type Toy } from './toy.ts'
import { Wings } from './wing.ts'

/**
 * Vharok. Made three times smaller than it is: the shoulders are one metre tall
 * here. From above it is a head with horns between two wings.
 */

const wings = new Wings(
  { elbow: [0.34, -0.18], wrist: [0.72, 0.14], tips: [[1.52, -0.32], [1.36, -0.8], [0.95, -1.09], [0.47, -1.06]], root: [0.02, -0.52], arch: 0.46, arm: 0.1 },
  put([0.13, 1.12, 0.16], [-8, 12, 36]),
)

const RESTS: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['hips', 'root', [0, 0.86, -0.34], [0, 0.86, -0.56]],
  ['spine', 'hips', [0, 0.88, -0.1], [0, 0.88, 0.1]],
  ['chest', 'spine', [0, 0.88, 0.14], [0, 0.92, 0.42]],
  ['neck.1', 'chest', [0, 1.02, 0.46]],
  ['neck.2', 'neck.1', [0, 1.2, 0.66]],
  ['neck.3', 'neck.2', [0, 1.37, 0.8]],
  ['head', 'neck.3', [0, 1.49, 0.92], [0, 1.47, 1.3]],
  ['jaw', 'head', [0, 1.43, 0.94], [0, 1.33, 1.26]],
  ['tail.1', 'hips', [0, 0.84, -0.6]],
  ['tail.2', 'tail.1', [0, 0.66, -0.88]],
  ['tail.3', 'tail.2', [0, 0.45, -1.15]],
  ['tail.4', 'tail.3', [0, 0.3, -1.44]],
  ['tail.5', 'tail.4', [0, 0.24, -1.73]],
  ['tail.6', 'tail.5', [0, 0.28, -2.0], [0, 0.4, -2.26]],
  ['fore.1.L', 'chest', [0.24, 0.9, 0.3]],
  ['fore.2.L', 'fore.1.L', [0.33, 0.54, 0.17]],
  ['fore.3.L', 'fore.2.L', [0.32, 0.13, 0.32], [0.32, 0.05, 0.5]],
  ['hind.1.L', 'hips', [0.18, 0.84, -0.38]],
  ['hind.2.L', 'hind.1.L', [0.28, 0.52, -0.2]],
  ['hind.3.L', 'hind.2.L', [0.27, 0.31, -0.55]],
  ['hind.4.L', 'hind.3.L', [0.27, 0.1, -0.46], [0.27, 0.05, -0.28]],
  ...wings.rests('chest'),
]

const dragonRig = () => new Creature({
  rests: RESTS,
  legs: {
    'fore.L': ['fore.1.L', 'fore.2.L', 'fore.3.L'], 'fore.R': ['fore.1.R', 'fore.2.R', 'fore.3.R'],
    'hind.L': ['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 'hind.R': ['hind.1.R', 'hind.2.R', 'hind.3.R', 'hind.4.R'],
  },
  late: {
    'neck.2': 0.03, 'neck.3': 0.06, 'tail.2': 0.06, 'tail.3': 0.12, 'tail.4': 0.18, 'tail.5': 0.24, 'tail.6': 0.3,
    'wing.2.L': 0.04, 'finger.1.L': 0.07, 'finger.2.L': 0.08, 'finger.3.L': 0.09, 'finger.4.L': 0.09,
    'tip.1.L': 0.14, 'tip.2.L': 0.15, 'tip.3.L': 0.16, 'tip.4.L': 0.16,
  },
  clips: DRAGON_CLIPS,
})

const HIDE = flat(0xc9333b)
const BELLY = flat(0xffb552)
const PLUM = flat(0x6a2a6e)
const FIRE = glow(0xffa21f)
const TAIL = ['tail.1', 'tail.2', 'tail.3', 'tail.4', 'tail.5', 'tail.6']
const NECK = ['neck.1', 'neck.2', 'neck.3']

export function dragon(): Toy {
  const body = new Beast(dragonRig(), 0.0095, 1.25)
  body.put(trail([
    [0, 0.82, -0.72, 0.14], [0, 0.87, -0.46, 0.28], [0, 0.9, -0.08, 0.31], [0, 0.93, 0.24, 0.36], [0, 1.02, 0.52, 0.24],
  ], { sides: 12, steps: 2 }), HIDE, { on: ['hips', 'spine', 'chest'] })
  body.put(trail([[0, 0.98, 0.34, 0.3], [0, 1.18, 0.62, 0.225], [0, 1.37, 0.8, 0.19], [0, 1.52, 0.92, 0.18]], { sides: 11, steps: 2 }), HIDE, { on: ['chest', ...NECK] })
  // Plates one over the other, from the throat to between the legs.
  for (const [y, z, wide, lean] of [
    [1.3, 0.93, 0.15, 38], [1.15, 0.8, 0.185, 42], [0.98, 0.68, 0.225, 48], [0.8, 0.54, 0.26, 58], [0.67, 0.34, 0.28, 74], [0.62, 0.08, 0.27, 88], [0.63, -0.18, 0.24, 94],
  ] as const) {
    body.put(ball(wide, 0.13, 0.085, 9), BELLY, { at: put([0, y, z], [lean, 0, 0]), on: ['spine', 'chest', 'neck.1', 'neck.2'] })
  }
  body.put(trail(([
    [0, 0.86, -0.5, 0.26], [0, 0.66, -0.88, 0.19], [0, 0.45, -1.15, 0.15], [0, 0.3, -1.44, 0.115], [0, 0.24, -1.73, 0.085], [0, 0.29, -2.02, 0.05],
  ] satisfies Knot[]), { sides: 9, steps: 2 }), HIDE, { on: ['hips', ...TAIL] })
  body.put(plate([[-0.06, 0], [-0.24, 0.16], [-0.1, 0.22], [0, 0.48], [0.1, 0.22], [0.24, 0.16], [0.06, 0]], 0.07, { cut: 0.03 }), PLUM, { at: put([0, 0.27, -1.94], [-68, 0, 0]), on: 'tail.6' })
  // Fins, larger on the shoulders.
  for (const [y, z, tall, lean, bone] of [
    [1.53, 0.72, 0.2, 48, 'neck.3'], [1.4, 0.56, 0.25, 44, 'neck.2'], [1.3, 0.34, 0.3, 24, 'chest'], [1.24, 0.04, 0.32, 6, 'spine'], [1.17, -0.28, 0.29, -8, 'hips'],
    [1.03, -0.6, 0.25, -30, 'tail.1'], [0.8, -0.92, 0.21, -38, 'tail.2'], [0.57, -1.2, 0.18, -32, 'tail.3'], [0.4, -1.48, 0.15, -16, 'tail.4'],
  ] as const) body.fin([y, z], tall, PLUM, bone, lean)

  // The head: as long as its body is wide, and half of it is mouth.
  body.put(trail([[0, 1.6, 0.7, 0.15], [0, 1.65, 0.88, 0.265], [0, 1.6, 1.14, 0.225], [0, 1.54, 1.38, 0.175], [0, 1.53, 1.52, 0.1]], { sides: 10, wide: 1.12, steps: 2, edge: 45 }), HIDE, { on: 'head' })
  body.put(trail([[0, 1.41, 0.82, 0.15], [0, 1.34, 1.12, 0.15], [0, 1.33, 1.36, 0.12], [0, 1.35, 1.46, 0.06]], { sides: 9, wide: 1.4 }), BELLY, { on: 'jaw' })
  body.put(block(0.36, 0.12, 0.52, 0.04), FIRE, { at: put([0, 1.435, 1.16], [6, 0, 0]), on: 'head', isBare: true })
  for (const [x, z, tall] of [[0.13, 1.45, 0.13], [0.185, 1.32, 0.1], [0.215, 1.18, 0.13]] as const) {
    body.pair(spike(0.032, tall, 5), IVORY, { at: put([x, 1.455, z], [180, 0, 6]), on: 'head' })
  }
  body.pair(spike(0.034, 0.13, 5), IVORY, { at: put([0.15, 1.38, 1.38], [0, 0, -8]), on: 'jaw' })
  // Eyes turned up: who fights it sees them from above.
  body.pair(ball(0.11, 0.07, 0.04, 8), glow(0xffe24d), { at: put([0.215, 1.735, 1.11], [-42, 48, 14]), on: 'head', isBare: true })
  body.pair(ball(0.018, 0.058, 0.02, 6), PLUM, { at: put([0.233, 1.763, 1.128], [-42, 48, 14]), on: 'head', isBare: true })
  // The brows go on as horns.
  body.pair(trail([[0.075, 1.79, 1.2, 0.035], [0.19, 1.86, 1.0, 0.06], [0.27, 1.84, 0.8, 0.05]], { sides: 6 }), PLUM, { on: 'head' })
  body.pair(trail([[0.18, 1.78, 0.84, 0.12], [0.38, 1.95, 0.64, 0.105], [0.52, 1.95, 0.32, 0.075], [0.47, 2.12, 0.04, 0.004]], { sides: 8, steps: 2 }), IVORY, { on: 'head' })
  body.pair(trail([[0.26, 1.56, 0.82, 0.075], [0.42, 1.52, 0.6, 0.055], [0.47, 1.6, 0.4, 0.004]], { sides: 6 }), IVORY, { on: 'head' })
  body.put(spike(0.06, 0.2, 6), IVORY, { at: put([0, 1.67, 1.4], [-16, 0, 0]), on: 'head' })
  body.pair(ball(0.028, 0.02, 0.03, 6), FIRE, { at: put([0.075, 1.625, 1.5], [30, 0, 0]), on: 'head', isBare: true })

  body.leg('fore', [0.2, 0.145, 0.125], HIDE).paw('fore.3.L', 0.175, HIDE)
  body.leg('hind', [0.25, 0.19, 0.1, 0.105], HIDE).paw('hind.4.L', 0.165, HIDE)
  body.pair(spike(0.05, 0.17, 5), IVORY, { at: put([0.36, 0.55, 0.06], [-100, 0, 0]), on: 'fore.2.L' })
  wings.put(body, ['chest', 'spine'], { hide: HIDE, skin: PLUM, claw: IVORY })
  return body
}
