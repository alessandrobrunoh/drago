import { alongLine, fang, flesh, larger, links, mirrored, paw, scute, tiles } from './anatomy.ts'
import { Creature, type Rest } from './creature.ts'
import { BELLY, CRIMSON, furnace, hide, HORN, horn, mixed, scales } from './hides.ts'
import { ember, leather, shadow, step, tones, type Tones } from './materials.ts'
import { beat, breath, folded, hit, idle, lunge, over, run, type Manner } from './mount-clips.ts'
import { endOf, move, spin } from './parts.ts'
import { Piece, type Place } from './sculpture.ts'
import { ball, box, egg, limb, type Solid, trail } from './solid.ts'
import { saddle } from './tack.ts'
import { Wings } from './wing.ts'

/** The young of Vharok: everything is round, the paws are too big, and it already thinks it is terrible. */

const SADDLE = [1.4, 0.06] as const

/** Behind who rides. */
const wings = new Wings(
  { elbow: [0.32, -0.2], wrist: [0.68, 0.06], tips: [[1.42, -0.3], [1.24, -0.74], [0.86, -0.98], [0.44, -0.94]], root: [0.02, -0.4], arch: 0.4, arm: 0.075 },
  move(0.17, 1.24, -0.24).multiply(spin(-6, 8, 34)),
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
const TRUNK = ['hips', 'spine', 'chest', 'neck.1', 'neck.2', 'head']
const LEGS = ['L', 'R'].flatMap((end) => ['fore.1', 'fore.2', 'fore.3', 'hind.1', 'hind.2', 'hind.3', 'hind.4'].map((bone) => `${bone}.${end}`))
const TAIL = ['tail.1', 'tail.2', 'tail.3', 'tail.4']
const BODY = [...TRUNK, ...LEGS, ...TAIL]

const MANNER: Manner = { run: 0.64, far: 0.4, high: 0.24, supple: 0.8, tail: 10, tails: 4 }

export const cubRig = () => new Creature({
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
    run(MANNER, (share) => folded(0.86 - 0.12 * Math.sin((share - 0.3) * Math.PI * 2))),
    over(folded(1), lunge(MANNER, { load: { 'wing.1.*': [0, -4, 10] }, bite: { 'wing.1.*': [0, -14, 16], 'finger.1.*': [0, -30, 0], 'finger.2.*': [0, -18, 0] } })),
    breath(MANNER), beat(MANNER),
    over(folded(1), hit(MANNER, { 'wing.1.*': [0, -10, 12], 'finger.1.*': [0, -22, 0] })),
  ],
})

const FLAME = tones(0x5e0a20, 0xe2461a, 0xffb850)
const EMBERS = tones(0x9c2418, 0xf47a22, 0xffd878)
const SAND = tones(0xa8542a, 0xf8c25a, 0xfff8cc)
const COAL_CLOTH = tones(0x141030, 0x34306c, 0x8c88d8)

/** The line of the back, and the one from the belly to the chin. */
const BACK = [[1.72, 0.5], [1.52, 0.42], [1.37, 0.34]] as const
const RUMP = [[1.25, -0.42], [1.19, -0.62], [1.06, -0.86], [0.86, -1.12], [0.65, -1.4], [0.52, -1.7], [0.53, -1.92]] as const
const FRONT = [[0.7, -0.24], [0.64, 0.02], [0.63, 0.26], [0.7, 0.48], [0.86, 0.62], [1.04, 0.665], [1.2, 0.735], [1.34, 0.835]] as const

const coat = ({ x, y, z, up }: Place): Tones => {
  const back = step(0.2, 0.95, up) * (1 - step(0.06, 0.24, Math.abs(x))) * 0.8
  const stripe = step(0.2, 0.8, Math.sin(z * 13 + Math.sin(y * 9) * 0.8)) * step(0.82, 1.2, y + z * 0.1) * 0.6
  const hand = z > -0.8 ? 1 - step(0.18, 0.5, y) : 0
  const own = mixed(FLAME, CRIMSON, Math.max(back, stripe, hand * 0.7, (1 - step(-2.0, -1.2, z)) * 0.7))
  return mixed(own, BELLY, (1 - step(-0.95, -0.4, up)) * step(0.5, 0.68, y) * 0.6)
}
const SKIN = scales(coat, 0.075, 0.005)
const FACE = scales(({ y, z }) => mixed(FLAME, CRIMSON, step(0.08, 0.17, y) * 0.75 * (1 - step(0.2, 0.34, z) * 0.6)), 0.05, 0.003)
const PLATE = hide(SAND, 0.5)
const SCALE = hide(({ y }) => mixed(CRIMSON, EMBERS, step(-0.03, -0.13, y)), 0.5)
const CLAW = horn(HORN, 0)
const DARK_HORN = tones(0x2a1424, 0x6e4a48, 0xdcb890)
const SPINE = horn(({ y }) => mixed(CRIMSON, HORN, step(0.02, 0.11, y)), 0)

function torso(body: Piece): void {
  const parts = [
    egg(0.29, 0.31, 0.34).at(0, 0.96, 0.24), egg(0.29, 0.32, 0.36).at(0, 0.93, -0.12), egg(0.26, 0.29, 0.28).at(0, 0.94, -0.44), egg(0.19, 0.22, 0.18).at(0, 0.92, 0.45),
    ...links([[0, 1.06, 0.36, 0.24], [0, 1.24, 0.54, 0.185], [0, 1.42, 0.68, 0.165], [0, 1.56, 0.76, 0.17]]),
    ...links([[0, 0.94, -0.62, 0.22], [0, 0.78, -0.98, 0.165], [0, 0.56, -1.32, 0.118], [0, 0.44, -1.68, 0.074], [0, 0.49, -1.92, 0.05]]),
  ]
  for (const s of [1, -1]) {
    parts.push(
      limb([s * 0.21, 0.92, 0.32], [s * 0.27, 0.57, 0.2], 0.17, 0.115), limb([s * 0.27, 0.57, 0.2], [s * 0.26, 0.16, 0.31], 0.115, 0.1), egg(0.09, 0.13, 0.1).at(s * 0.28, 0.46, 0.22),
      limb([s * 0.19, 0.9, -0.42], [s * 0.28, 0.62, -0.27], 0.22, 0.14), limb([s * 0.28, 0.61, -0.28], [s * 0.265, 0.36, -0.58], 0.135, 0.088), limb([s * 0.265, 0.36, -0.59], [s * 0.265, 0.13, -0.52], 0.09, 0.09),
    )
  }
  const skin = flesh(parts, 0.08)
  body.put(skin, SKIN, BODY)

  // A small fire already burns in there.
  body.put(flesh([egg(0.17, 0.21, 0.19).at(0, 0.915, 0.468), ...links([[0, 1.07, 0.4, 0.205], [0, 1.24, 0.565, 0.165], [0, 1.4, 0.7, 0.14]]), limb([0, 0.86, 0.26], [0, 0.86, -0.14], 0.235, 0.22)], 0.07),
    furnace(({ y, z }) => 0.9 - Math.hypot((y - 0.95) * 1.7, (z - 0.55) * 1.6)), TRUNK)
  alongLine(FRONT, 11, (frame, share) => {
    const wide = 0.185 + 0.045 * Math.sin(Math.min(1, share * 1.3) * Math.PI) - 0.07 * step(0.6, 1, share)
    const plate = egg(wide, 0.046, 0.078).cut(box(1, 0.05, 1).at(0, -0.075, 0)).bend((x, y, z) => [x, y + x * x * 2.1, z + Math.abs(x) * 0.2], 0.8, 0.06).turn(14, 0, 0)
    body.put(plate, PLATE, TRUNK, frame)
  })

  // Soft spines before the saddle and after it.
  const spine = (tall: number): Solid => trail([[0, -0.04, -0.02, 0.05], [0, tall * 0.55, 0.012, 0.034], [0, tall * 1.2, 0.05 + tall * 0.3, 0.007]], 0.015)
  alongLine(BACK, 3, (frame, share) => body.put(spine(0.13 - share * 0.02), SPINE, TRUNK, frame))
  alongLine(RUMP, 10, (frame, share) => body.put(spine(0.135 - share * 0.075), SPINE, ['hips', ...TAIL], frame))
  // The end of the tail is a leaf of skin that wants to be an axe.
  const end = move(0, 0.5, -1.9).multiply(spin(-68, 0, 0))
  body.put(egg(0.13, 0.17, 0.024).bend((x, y, z) => [x * (1 + Math.max(-0.4, y * 3.2)), y, z], 0.7, 0.06).at(0, 0.15, 0), hide(({ y }) => mixed(CRIMSON, EMBERS, step(0.05, 0.3, y)), 0.6), 'tail.4', end)

  for (const [spec, bones, size] of [
    [{ top: [0.1, 1.06, 0.34], low: [0.12, 0.72, 0.27], up: [0, 1, 0.12], rows: [2, 3, 2, 1], gap: 0.125 }, 0, 1.3],
    [{ top: [0.1, 1.02, -0.46], low: [0.12, 0.7, -0.34], up: [0, 1, -0.2], rows: [2, 3, 2, 1], gap: 0.13 }, 1, 1.35],
  ] as const) {
    tiles(skin, spec, (at, t) => {
      const k = size * (1 - 0.1 * t)
      const frame = at.multiply(move(0, 0.05 * k, 0.004)).multiply(spin(5, 0, 0))
      for (const side of [1, -1] as const) {
        const end = endOf(side)
        body.put(scute(0.062 * k, 0.14 * k, 0.017 * k), SCALE, bones ? ['hips', `hind.1.${end}`] : ['chest', `fore.1.${end}`], mirrored(side, frame))
      }
    })
  }
  saddle(body, { skin, at: SADDLE, colors: COAL_CLOTH, low: 0.86, front: 0.24, back: 0.27, bones: BODY })
}

const HEAD = move(0, 1.6, 0.8).multiply(spin(9, 0, 0))

function head(whole: Piece): void {
  const body = larger(whole, 1.12, [0, 1.56, 0.76], [0, 1.58, 0.76])
  const skull = flesh([
    egg(0.175, 0.15, 0.17).at(0, 0.03, 0), egg(0.17, 0.1, 0.13).at(0, -0.05, 0.03), limb([0, -0.02, 0.12], [0, -0.03, 0.3], 0.115, 0.088), egg(0.1, 0.07, 0.075).at(0, -0.008, 0.33),
    limb([0.06, 0.105, 0.14], [0.155, 0.13, -0.01], 0.032, 0.036), limb([-0.06, 0.105, 0.14], [-0.155, 0.13, -0.01], 0.032, 0.036),
    egg(0.034, 0.032, 0.042).at(0.05, 0.036, 0.36), egg(0.034, 0.032, 0.042).at(-0.05, 0.036, 0.36),
  ], 0.045)
    .cut(box(0.3, 0.1, 0.32).at(0, -0.185, 0.3), 0.015)
    .cut(egg(0.045, 0.044, 0.052).at(0.124, 0.05, 0.116), 0.012).cut(egg(0.045, 0.044, 0.052).at(-0.124, 0.05, 0.116), 0.012)
    .cut(egg(0.014, 0.012, 0.022).at(0.055, 0.044, 0.396), 0.007).cut(egg(0.014, 0.012, 0.022).at(-0.055, 0.044, 0.396), 0.007)
  body.put(skull, FACE, ['head', 'neck.2'], HEAD)
  const jaw = HEAD.clone().multiply(move(0, -0.09, 0.02)).multiply(spin(11, 0, 0))
  body.put(flesh([egg(0.1, 0.042, 0.19).at(0, -0.045, 0.16), limb([0.12, 0, -0.01], [0.06, -0.05, 0.16], 0.045, 0.036), limb([-0.12, 0, -0.01], [-0.06, -0.05, 0.16], 0.045, 0.036)], 0.035)
    .cut(egg(0.074, 0.036, 0.165).at(0, -0.008, 0.165), 0.012), hide(mixed(FLAME, SAND, 0.55), 0.55), 'jaw', jaw)
  body.put(egg(0.05, 0.016, 0.13).at(0, -0.03, 0.15), hide(tones(0x6a1430, 0xe0506a, 0xffb0a8), 0.35), 'jaw', jaw)
  body.put(egg(0.082, 0.03, 0.12).at(0, -0.075, 0.12), shadow, 'head', HEAD)

  for (const side of [1, -1] as const) {
    const M = mirrored(side, HEAD)
    const J = mirrored(side, jaw)
    const end = endOf(side)
    // Large eyes, with a light inside.
    body.put(egg(0.036, 0.04, 0.042).at(0.118, 0.05, 0.106), ember(tones(0xd04a00, 0xffb41c, 0xfff2a8)), 'head', M)
    body.put(egg(0.012, 0.031, 0.0145).at(0.149, 0.05, 0.121), shadow, 'head', M)
    body.put(ball(0.0095).at(0.156, 0.066, 0.13), hide(tones(0xffffff, 0xffffff, 0xffffff), 0.3), 'head', M)
    for (const [x, z, long] of [[0.036, 0.385, 0.036], [0.074, 0.345, 0.062], [0.092, 0.285, 0.036], [0.105, 0.225, 0.034]] as const) body.put(fang([x, -0.064, z], [x * 1.03, -0.072 - long, z + 0.004], 0.0165), CLAW, 'head', M)
    for (const [x, z, long] of [[0.058, 0.3, 0.05], [0.08, 0.22, 0.034]] as const) body.put(fang([x, -0.02, z], [x * 1.08, 0.0 + long * 0.6, z], 0.0155), CLAW, 'jaw', J)
    // Horns that have just begun, and one more on each cheek.
    body.put(trail([[0.09, 0.13, -0.05, 0.052], [0.125, 0.215, -0.13, 0.043], [0.145, 0.27, -0.24, 0.027], [0.14, 0.34, -0.31, 0.006]], 0.014), horn(({ y }) => mixed(DARK_HORN, HORN, step(0.16, 0.3, y)), 40), 'head', M)
    body.put(trail([[0.145, -0.05, -0.04, 0.036], [0.2, -0.06, -0.12, 0.024], [0.235, -0.04, -0.2, 0.005]], 0.01), horn(DARK_HORN, 0), 'head', M)
    // The fans: three thorns and the skin between them.
    const fan = mirrored(side, HEAD.clone().multiply(move(0.15, 0.03, -0.05)).multiply(spin(0, 38, 20)))
    body.put(egg(0.17, 0.1, 0.014).bend((x, y, z) => [x, y * (1.5 - Math.min(1, Math.max(0, x) * 3.4)), z + y * y * 1.2], 0.7, 0.08).at(0.12, 0.01, 0), hide(({ x }) => mixed(CRIMSON, EMBERS, step(0.06, 0.26, x)), 0.6), ['head', `ear.${end}`], fan)
    for (const [y, long] of [[0.13, 0.24], [0.02, 0.3], [-0.085, 0.23]] as const) body.put(limb([0, y * 0.25, 0.002], [long, y, 0.0], 0.021, 0.006), hide(FLAME), ['head', `ear.${end}`], fan)
    whole.put(
      trail([[0.125, 1.5, 1.08, 0.016], [0.25, 1.32, 0.86, 0.016], [0.28, 1.27, 0.6, 0.016], [0.2, 1.4, 0.36, 0.016], [0.09, 1.49, 0.3, 0.016]], 0.02),
      leather, ['head', 'neck.2', 'neck.1', 'chest'], mirrored(side),
    )
  }
  body.put(trail([[0, 0.03, 0.375, 0.026], [0, 0.085, 0.37, 0.019], [0, 0.13, 0.34, 0.005]], 0.01), SPINE, 'head', HEAD)
}

export function cub(): Piece[] {
  const body = new Piece(0.0125, true)
  torso(body)
  for (const side of [1, -1] as const) {
    const end = endOf(side)
    const hand = scales(CRIMSON, 0.06, 0.004)
    paw(body, `fore.3.${end}`, mirrored(side, move(0.262, 0, 0.35).multiply(spin(0, 8, 0))), { hide: hand, claw: CLAW, size: 0.135, toes: 3, sharp: 0.6 })
    paw(body, `hind.4.${end}`, mirrored(side, move(0.268, 0, -0.49).multiply(spin(0, 10, 0))), { hide: hand, claw: CLAW, size: 0.13, toes: 3, sharp: 0.6 })
    wings.put(body, side, ['spine', 'hips'], { hide: scales(FLAME, 0.05, 0.004), claw: CLAW, skin: tones(0x4a0c34, 0xb03028, 0xffa040) })
  }
  head(body)
  return [body]
}
