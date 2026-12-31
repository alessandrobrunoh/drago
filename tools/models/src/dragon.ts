import type { Matrix4 } from 'three'
import { alongLine, fang, flesh, larger, links, mirrored, paw, scute, tiles } from './anatomy.ts'
import { Creature, type Rest } from './creature.ts'
import { DRAGON_CLIPS } from './dragon-clips.ts'
import { BELLY, CRIMSON, furnace, hide, HORN, horn, mixed, RED, scales } from './hides.ts'
import { ember, shadow, step, tones, type Tones } from './materials.ts'
import { endOf, move, spike, spin, type Side } from './parts.ts'
import { Piece, type Place } from './sculpture.ts'
import { box, egg, limb, type Solid, trail } from './solid.ts'
import { Wings } from './wing.ts'

/**
 * Vharok. Sculpted three times smaller than it is: the shoulders are one metre
 * tall here. A furnace in the chest, big hands, and horns that go to the back.
 */

const HEAD = move(0, 1.5, 0.98).multiply(spin(10, 0, 0))

const wings = new Wings(
  { elbow: [0.34, -0.18], wrist: [0.72, 0.14], tips: [[1.52, -0.32], [1.36, -0.8], [0.95, -1.09], [0.47, -1.06]], root: [0.02, -0.52], arch: 0.46, arm: 0.074 },
  move(0.13, 1.12, 0.16).multiply(spin(-8, 12, 36)),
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

export const dragonRig = () => new Creature({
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

/** The line of the back, from the forehead to the end of the tail: `[y, z]`. */
const BACK = [
  [1.55, 0.8], [1.46, 0.68], [1.33, 0.5], [1.22, 0.3], [1.19, 0.1], [1.15, -0.15], [1.11, -0.4], [1.0, -0.62], [0.8, -0.86],
  [0.57, -1.13], [0.39, -1.42], [0.3, -1.72], [0.31, -1.98],
] as const
/** The line of the throat and of the belly, from the back to the jaw. */
const FRONT = [[0.6, -0.42], [0.565, -0.12], [0.545, 0.18], [0.555, 0.4], [0.66, 0.6], [0.8, 0.685], [0.95, 0.715], [1.09, 0.77], [1.24, 0.872]] as const

/** Dark on the back, bright on the sides, and golden below. */
const coat = ({ x, y, z, up }: Place): Tones => {
  const back = step(0.2, 0.95, up) * (1 - step(0.03, 0.17, Math.abs(x))) * 0.9
  const end = 1 - step(-2.2, -1.1, z)
  // Dark flames that come down from the back, and dark hands.
  const flame = step(0.1, 0.75, Math.sin(z * 19 + Math.sin(y * 11) * 0.9)) * step(0.62, 1.02, y + z * 0.12) * 0.7
  const hand = z > -0.75 ? 1 - step(0.2, 0.56, y) : 0
  const dark = Math.max(back, end * 0.75, flame, hand * 0.9)
  return mixed(mixed(RED, CRIMSON, dark), BELLY, (1 - step(-0.95, -0.45, up)) * step(0.45, 0.62, y) * 0.55)
}
const BIG = scales(coat, 0.066, 0.006)
const FINE = scales(({ y }) => mixed(RED, CRIMSON, step(0.03, 0.1, y) * 0.6), 0.036, 0.0035)
const LIMB = scales(CRIMSON, 0.055, 0.005)
/** Dark at the root, and as if it burned at the point. */
const SCUTE = hide(({ y }) => mixed(CRIMSON, EMBERS, step(-0.03, -0.125, y)), 0.5)
const EMBERS = tones(0x8c1c1c, 0xe85a20, 0xffc060)
const PLATE = hide(BELLY, 0.5)
const CLAW = horn(HORN, 0)
const DARK_HORN = tones(0x2a1424, 0x6e4a48, 0xdcb890)
/** Dark at the root, white at the point. */
const HORNS = horn(({ z }) => mixed(DARK_HORN, HORN, step(-0.05, -0.4, z)), 46)
const SPINE = horn(({ y }) => mixed(CRIMSON, HORN, step(0.02, 0.1, y)), 0)

function torso(body: Piece): void {
  const parts = [
    egg(0.265, 0.32, 0.36).at(0, 0.87, 0.26), egg(0.225, 0.26, 0.36).at(0, 0.85, -0.08), egg(0.215, 0.265, 0.27).at(0, 0.85, -0.4),
    // The keel of the chest, and the muscles that move the wings.
    egg(0.17, 0.24, 0.2).at(0, 0.8, 0.46), egg(0.12, 0.11, 0.24).at(0.13, 1.07, 0.12), egg(0.12, 0.11, 0.24).at(-0.13, 1.07, 0.12),
    ...links([[0, 0.98, 0.4, 0.215], [0, 1.18, 0.63, 0.168], [0, 1.35, 0.79, 0.145], [0, 1.47, 0.91, 0.135]]),
    ...links([[0, 0.86, -0.5, 0.2], [0, 0.67, -0.86, 0.142], [0, 0.46, -1.14, 0.108], [0, 0.31, -1.43, 0.08], [0, 0.245, -1.73, 0.055], [0, 0.28, -2.0, 0.034], [0, 0.36, -2.18, 0.02]]),
  ]
  for (const s of [1, -1]) {
    parts.push(
      limb([s * 0.22, 0.92, 0.3], [s * 0.33, 0.55, 0.17], 0.165, 0.1), egg(0.1, 0.17, 0.13).at(s * 0.29, 0.8, 0.28),
      limb([s * 0.17, 0.86, -0.38], [s * 0.28, 0.53, -0.21], 0.2, 0.115), egg(0.11, 0.2, 0.17).at(s * 0.25, 0.74, -0.34),
      // The forearm, strong near the elbow, and the two lower parts of the hind leg.
      limb([s * 0.33, 0.55, 0.17], [s * 0.32, 0.15, 0.31], 0.1, 0.076), egg(0.09, 0.15, 0.105).at(s * 0.35, 0.44, 0.2), egg(0.06, 0.12, 0.07).at(s * 0.3, 0.4, 0.26),
      limb([s * 0.28, 0.53, -0.21], [s * 0.27, 0.31, -0.53], 0.115, 0.07), egg(0.075, 0.1, 0.12).at(s * 0.29, 0.46, -0.36),
      limb([s * 0.27, 0.31, -0.54], [s * 0.27, 0.1, -0.45], 0.072, 0.072),
    )
  }
  const skin = flesh(parts, 0.075)
  body.put(skin, BIG, [
    'hips', 'spine', 'chest', 'neck.1', 'neck.2', 'neck.3', 'head', 'tail.1', 'tail.2', 'tail.3', 'tail.4', 'tail.5', 'tail.6',
    ...['L', 'R'].flatMap((end) => ['fore.1', 'fore.2', 'fore.3', 'hind.1', 'hind.2', 'hind.3', 'hind.4'].map((bone) => `${bone}.${end}`)),
  ])
  armour(body, skin)

  // The furnace: it is seen between the plates of the chest and of the throat.
  const trunk = ['hips', 'spine', 'chest', 'neck.1', 'neck.2', 'neck.3']
  const fire = flesh([
    egg(0.178, 0.235, 0.205).at(0, 0.8, 0.478), ...links([[0, 0.985, 0.44, 0.19], [0, 1.175, 0.655, 0.15], [0, 1.33, 0.79, 0.125]]),
    limb([0, 0.745, 0.3], [0, 0.765, -0.2], 0.2, 0.155),
  ], 0.08)
  body.put(fire, furnace(({ y, z }) => 0.95 - Math.hypot((y - 0.86) * 1.5, (z - 0.55) * 1.6)), trunk)
  alongLine(FRONT, 15, (frame, share) => {
    const wide = 0.18 + 0.04 * Math.sin(Math.min(1, share * 1.4) * Math.PI) - 0.085 * step(0.6, 1, share)
    const plate = egg(wide, 0.042, 0.056).cut(box(1, 0.05, 1).at(0, -0.075, 0))
      .bend((x, y, z) => [x, y + x * x * 2.6, z + Math.abs(x) * 0.22], 0.8, 0.05).turn(16, 0, 0)
    body.put(plate, PLATE, trunk, frame)
  })

  // Spines on all the back: high on the neck, small on the tail.
  alongLine(BACK, 22, (frame, share, i) => {
    const tall = 0.075 + 0.075 * Math.exp(-(((share - 0.14) / 0.16) ** 2)) + 0.05 * Math.exp(-(((share - 0.62) / 0.2) ** 2)) - 0.045 * step(0.75, 1, share)
    const fin = trail([[0, -0.035, -0.02, 0.036], [0, tall * 0.55, 0.012, 0.023], [0, tall * 1.25, 0.05 + tall * 0.3, 0.004]], 0.012)
    body.put(fin, SPINE, ['neck.3', 'neck.2', 'neck.1', 'chest', 'spine', 'hips', 'tail.1', 'tail.2', 'tail.3', 'tail.4', 'tail.5', 'tail.6'], frame)
    // A smaller row on each side of the shoulders.
    if (i < 4 || i > 11) return
    for (const s of [1, -1]) {
      const small = trail([[0, -0.02, 0, 0.028], [0, 0.035, 0.012, 0.017], [0, 0.075, 0.045, 0.003]], 0.01)
      body.put(small, SPINE, ['neck.1', 'chest', 'spine', 'hips'], frame.clone().multiply(move(s * 0.085, -0.035, 0.02)).multiply(spin(0, 0, -s * 28)))
    }
  })
  // The end of the tail is an axe.
  const end = move(0, 0.34, -2.13).multiply(spin(-65, 0, 0))
  body.put(spike(0.075, 0.24, 0.02), SPINE, 'tail.6', end)
  for (const s of [1, -1]) body.put(fang([s * 0.02, 0.03, 0], [s * 0.15, -0.07, 0], 0.03), SPINE, 'tail.6', end)
}

function limbs(body: Piece, side: Side): void {
  const end = endOf(side)
  const M = mirrored(side)
  const [f1, f2, f3] = [1, 2, 3].map((i) => `fore.${i}.${end}`) as [string, string, string]
  const [h3, h4] = [`hind.3.${end}`, `hind.4.${end}`]
  paw(body, f3, mirrored(side, move(0.325, 0, 0.35).multiply(spin(0, 8, 0))), { hide: LIMB, claw: CLAW, size: 0.128, toes: 4, sharp: 0.85 })
  paw(body, h4, mirrored(side, move(0.275, 0, -0.43).multiply(spin(0, 10, 0))), { hide: LIMB, claw: CLAW, size: 0.12, toes: 3, sharp: 0.85 })
  // Spurs on the elbows and on the heels.
  body.put(trail([[0.335, 0.55, 0.1, 0.045], [0.35, 0.6, -0.02, 0.028], [0.36, 0.68, -0.12, 0.004]], 0.012), SPINE_SPUR, [f1, f2], M)
  body.put(trail([[0.27, 0.32, -0.58, 0.036], [0.275, 0.37, -0.66, 0.02], [0.28, 0.44, -0.71, 0.003]], 0.012), SPINE_SPUR, h3, M)
}

/** Rows of large scales, like tiles, where a sword would strike: shoulders, thighs, forearms and neck. */
function armour(body: Piece, skin: Solid): void {
  const stick = (bones: readonly string[], size: number) => (at: Matrix4, t: number) => {
    const k = size * (1 - 0.08 * t)
    // A little inside at the root: the one above covers it.
    const frame = at.multiply(move(0, 0.05 * k, 0.004)).multiply(spin(5, 0, 0))
    for (const side of [1, -1] as const) {
      const own = bones.map((bone) => (/^(fore|hind)/.test(bone) ? `${bone}.${endOf(side)}` : bone))
      body.put(scute(0.062 * k, 0.145 * k, 0.017 * k), SCUTE, own, mirrored(side, frame))
    }
  }
  tiles(skin, { top: [0.1, 1.06, 0.29], low: [0.1, 0.68, 0.23], up: [0, 1, 0.12], rows: [3, 4, 3, 2, 1], gap: 0.098 }, stick(['chest', 'fore.1'], 1))
  tiles(skin, { top: [0.1, 1.0, -0.4], low: [0.1, 0.66, -0.29], up: [0, 1, -0.2], rows: [2, 3, 2, 1], gap: 0.098 }, stick(['hips', 'hind.1'], 1))
  tiles(skin, { top: [0.3, 0.5, 0.18], low: [0.3, 0.32, 0.25], up: [0, 1, -0.3], rows: [1, 1, 1], gap: 0 }, stick(['fore.2'], 0.72))
  // On the neck they look back.
  tiles(skin, { top: [0, 1.36, 0.75], low: [0, 1.09, 0.44], up: [0, 0.65, 0.75], rows: [1, 1, 1, 1, 1], gap: 0 }, stick(['neck.3', 'neck.2', 'neck.1', 'chest'], 0.85))
}
const SPINE_SPUR = horn(DARK_HORN, 0)

function head(whole: Piece): void {
  const BONE = 'head'
  const body = larger(whole, 1.2, [0, 1.45, 0.9], [0, 1.45, 0.9])
  const skull = flesh([
    egg(0.118, 0.1, 0.16).at(0, 0.015, -0.02), egg(0.14, 0.085, 0.1).at(0, -0.045, -0.05), egg(0.092, 0.062, 0.18).at(0, -0.018, 0.17),
    egg(0.074, 0.048, 0.062).at(0, 0.008, 0.29), limb([0, 0.075, 0], [0, 0.045, 0.28], 0.036, 0.022),
    egg(0.03, 0.028, 0.04).at(0.043, 0.036, 0.31), egg(0.03, 0.028, 0.04).at(-0.043, 0.036, 0.31),
    limb([0.058, 0.055, 0.155], [0.128, 0.104, -0.05], 0.028, 0.034), limb([-0.058, 0.055, 0.155], [-0.128, 0.104, -0.05], 0.028, 0.034),
  ], 0.04)
    .cut(box(0.3, 0.1, 0.32).at(0, -0.158, 0.27), 0.012)
    .cut(egg(0.034, 0.024, 0.05).at(0.092, 0.03, 0.105), 0.012).cut(egg(0.034, 0.024, 0.05).at(-0.092, 0.03, 0.105), 0.012)
    .cut(egg(0.013, 0.01, 0.024).at(0.05, 0.036, 0.345), 0.006).cut(egg(0.013, 0.01, 0.024).at(-0.05, 0.036, 0.345), 0.006)
  body.put(skull, FINE, [BONE, 'neck.3'], HEAD)
  const jaw = HEAD.clone().multiply(move(0, -0.07, -0.02)).multiply(spin(16, 0, 0))
  body.put(flesh([
    egg(0.082, 0.036, 0.19).at(0, -0.045, 0.16), limb([0.1, 0, -0.02], [0.05, -0.05, 0.16], 0.04, 0.03), limb([-0.1, 0, -0.02], [-0.05, -0.05, 0.16], 0.04, 0.03),
  ], 0.03).cut(egg(0.06, 0.036, 0.17).at(0, -0.008, 0.16), 0.01), FINE, 'jaw', jaw)
  // The fire is there also when the mouth is almost closed.
  body.put(egg(0.052, 0.02, 0.15).at(0, -0.036, 0.13), furnace(({ z }) => 1.1 - z * 3.4), 'jaw', jaw)
  body.put(egg(0.07, 0.03, 0.12).at(0, -0.055, 0.08), shadow, BONE, HEAD)
  body.put(trail([[0, -0.075, 0.27, 0.022], [0, -0.125, 0.3, 0.014], [0, -0.17, 0.35, 0.003]], 0.01), SPINE_SPUR, 'jaw', jaw)

  for (const s of [1, -1] as const) {
    const M = mirrored(s, HEAD)
    const J = mirrored(s, jaw)
    // Under the angry brow.
    body.put(egg(0.024, 0.0165, 0.036).at(0.083, 0.024, 0.102), ember(tones(0xc83c00, 0xffb01e, 0xfff3a0)), BONE, M)
    body.put(egg(0.007, 0.0165, 0.0065).at(0.1045, 0.025, 0.112), shadow, BONE, M)
    for (let i = 0; i < 6; i++) {
      const z = 0.325 - i * 0.05
      const x = 0.09 * Math.sqrt(Math.max(0.12, 1 - ((z - 0.13) / 0.225) ** 2))
      const long = [0.05, 0.078, 0.045, 0.058, 0.04, 0.034][i]!
      body.put(fang([x, -0.046, z], [x * 1.04, -0.056 - long, z + 0.006], 0.0165), CLAW, BONE, M)
      if (i < 5) body.put(fang([x * 0.86, -0.028, z - 0.012], [x * 0.94, -0.014 + long * 0.75, z - 0.008], 0.0145), CLAW, 'jaw', J)
    }
    // The great horns, two smaller ones, and a fan of thorns on the cheek.
    body.put(trail([
      [0.07, 0.085, -0.04, 0.052], [0.115, 0.17, -0.13, 0.045], [0.165, 0.235, -0.27, 0.036], [0.19, 0.27, -0.42, 0.026], [0.185, 0.33, -0.55, 0.015], [0.165, 0.41, -0.63, 0.003],
    ], 0.012), HORNS, BONE, M)
    body.put(trail([[0.12, 0.035, -0.09, 0.036], [0.19, 0.05, -0.18, 0.027], [0.235, 0.09, -0.3, 0.015], [0.25, 0.15, -0.38, 0.003]], 0.01), HORNS, BONE, M)
    for (const [y, out, back, r] of [[-0.035, 0.225, -0.2, 0.027], [-0.085, 0.2, -0.17, 0.023]] as const) {
      body.put(trail([[0.115, y, -0.06, r], [(0.115 + out) / 2 + 0.015, y - 0.012, back * 0.62, r * 0.7], [out, y, back, 0.003]], 0.01), HORNS, BONE, M)
    }
    body.put(trail([[0.04, 0.05, 0.27, 0.02], [0.045, 0.092, 0.26, 0.012], [0.045, 0.125, 0.235, 0.002]], 0.008), SPINE_SPUR, BONE, M)
  }
}

export function dragon(): Piece[] {
  const body = new Piece(0.0085, true)
  torso(body)
  for (const side of [1, -1] as const) {
    limbs(body, side)
    wings.put(body, side, ['chest', 'spine'], { hide: scales(RED, 0.04, 0.004), claw: CLAW })
  }
  head(body)
  return [body]
}
