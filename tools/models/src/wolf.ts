import type { Matrix4 } from 'three'
import { flesh, larger, links, mirrored, paw, tiles, type Triple } from './anatomy.ts'
import { Creature, type Rest } from './creature.ts'
import { hide, horn, mixed } from './hides.ts'
import { crystal, ember, leather, shadow, step, tones, type Tones } from './materials.ts'
import { hit, idle, lunge, run, type Manner } from './mount-clips.ts'
import { endOf, gem, move, spin } from './parts.ts'
import { Piece, type Place } from './sculpture.ts'
import { ball, egg, limb, type Solid, trail } from './solid.ts'
import { saddle } from './tack.ts'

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
const BODY = [
  'hips', 'spine', 'chest', 'neck.1', 'neck.2', 'head',
  ...['L', 'R'].flatMap((end) => ['fore.1', 'fore.2', 'fore.3', 'hind.1', 'hind.2', 'hind.3', 'hind.4'].map((bone) => `${bone}.${end}`)),
]

const MANNER: Manner = { run: 0.62, far: 0.5, high: 0.24, supple: 1.1, tail: 16, tails: 3 }

export const wolfRig = () => new Creature({
  rests: RESTS,
  legs: {
    'fore.L': ['fore.1.L', 'fore.2.L', 'fore.3.L'], 'fore.R': ['fore.1.R', 'fore.2.R', 'fore.3.R'],
    'hind.L': ['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 'hind.R': ['hind.1.R', 'hind.2.R', 'hind.3.R', 'hind.4.R'],
  },
  late: { 'neck.2': 0.02, 'tail.2': 0.06, 'tail.3': 0.12, 'ear.L': 0.03 },
  clips: [idle(MANNER), run(MANNER), lunge(MANNER), hit(MANNER)],
})

const NIGHT = tones(0x28307c, 0x3a5cb4, 0x90c4f8)
const STORM = tones(0x4456a8, 0x74a0e0, 0xd4eeff)
const SNOW = tones(0x8c9cd8, 0xe0ecfa, 0xffffff)
const ICE = tones(0x1c62d0, 0x66ccff, 0xf0ffff)
const PELT = tones(0x3e3470, 0x6458ac, 0xb8b0ec)

/** Night on the back, snow under the belly and on the paws. */
const coat = ({ y, up }: Place): Tones => {
  const back = step(0.35, 0.45, up) * step(0.98, 1.02, y)
  const low = Math.max((1 - step(-0.45, -0.35, up)) * step(0.58, 0.62, y), 1 - step(0.36, 0.38, y))
  return mixed(mixed(STORM, NIGHT, back), SNOW, low)
}
const COAT = hide(coat, 0.85)
/** A lock is darker where it grows, and white at the point. */
const tuft = (from: Tones, to: Tones, long: number) => hide(({ y }) => mixed(from, to, step(-0.56 * long, -0.62 * long, y)), 0.85)

const shard = crystal(ICE)
const NAIL = horn(tones(0x342c54, 0x544c78, 0xb0a8d0))

function torso(body: Piece): void {
  const parts = [
    egg(0.27, 0.35, 0.34).at(0, 1.0, 0.28), egg(0.215, 0.26, 0.36).at(0, 1.03, -0.12), egg(0.215, 0.25, 0.26).at(0, 1.0, -0.46),
    ...links([[0, 1.08, 0.38, 0.27], [0, 1.26, 0.6, 0.225], [0, 1.42, 0.78, 0.17]]),
  ]
  for (const s of [1, -1]) {
    parts.push(
      limb([s * 0.17, 0.98, 0.36], [s * 0.225, 0.64, 0.22], 0.17, 0.098), egg(0.09, 0.16, 0.13).at(s * 0.23, 0.86, 0.34),
      limb([s * 0.225, 0.64, 0.22], [s * 0.215, 0.18, 0.33], 0.1, 0.092), limb([s * 0.215, 0.2, 0.33], [s * 0.215, 0.1, 0.365], 0.092, 0.115), egg(0.07, 0.13, 0.085).at(s * 0.23, 0.5, 0.25),
      limb([s * 0.15, 0.98, -0.48], [s * 0.225, 0.68, -0.33], 0.19, 0.115), egg(0.1, 0.2, 0.17).at(s * 0.21, 0.86, -0.46),
      limb([s * 0.225, 0.67, -0.34], [s * 0.22, 0.4, -0.7], 0.118, 0.08), limb([s * 0.22, 0.4, -0.71], [s * 0.215, 0.18, -0.64], 0.082, 0.088), limb([s * 0.215, 0.19, -0.64], [s * 0.215, 0.095, -0.605], 0.088, 0.108),
    )
  }
  const skin = flesh(parts, 0.07)
  body.put(skin, COAT, BODY)
  locks(body, skin)
  ice(body, skin)
  saddle(body, { skin, at: SADDLE, colors: PELT, low: 0.86, front: 0.28, back: 0.3, bones: BODY })
}

/** A round lock that hangs from zero, with a point. */
const wisp = (k: number) => trail([[0, 0, 0, 0.066 * k], [0, -0.1 * k, 0.004, 0.06 * k], [0, -0.24 * k, 0.012 * k, 0.012]], 0.03)

/** Large locks: the collar and the breeches. */
function locks(body: Piece, skin: Solid): void {
  const rows = (top: Triple, low: Triple, up: Triple, counts: readonly number[], gap: number, size: number, from: Tones, to: Tones) => {
    tiles(skin, { top, low, up, rows: counts, gap }, (at: Matrix4, t) => {
      const k = size * (1 - 0.12 * t)
      // They lean out, so that the points stay above the coat.
      const frame = at.multiply(move(0, 0.04 * k, -0.025 * k)).multiply(spin(-12, 0, 0))
      for (const side of [1, -1] as const) body.put(wisp(k), tuft(from, to, 0.24 * k), BODY, mirrored(side, frame))
    })
  }
  // The collar, in two turns that open towards the back.
  rows([0.0, 1.5, 0.7], [0.07, 1.08, 0.74], [0, 0.35, 1], [1, 1, 1], 0, 1.6, STORM, SNOW)
  rows([0.0, 1.4, 0.5], [0.1, 0.9, 0.54], [0, 0.5, 1], [1, 1, 1, 1], 0, 1.75, NIGHT, STORM)
  rows([0.1, 0.92, -0.5], [0.12, 0.72, -0.46], [0, 1, 0.5], [2, 1], 0.2, 1.45, STORM, SNOW)
  // The breast is white.
  for (const [x, y, z, k] of [[0.08, 1.16, 0.66, 1.4], [-0.08, 1.16, 0.66, 1.4], [0, 1.02, 0.6, 1.7]] as const) {
    body.put(wisp(k), tuft(STORM, SNOW, 0.24 * k), BODY, move(x, y, z).multiply(spin(-14, 0, x * 100)))
  }
  const tail: Solid[] = [...links([[0, 1.06, -0.62, 0.11], [0, 1.12, -0.86, 0.16], [0, 1.06, -1.12, 0.2], [0, 0.92, -1.38, 0.16], [0, 0.78, -1.68, 0.025]])]
  for (const [x, y, z] of [[0.13, 1.12, -0.98], [-0.13, 1.06, -1.06], [0, 0.98, -0.98]] as const) {
    tail.push(trail([[x * 0.7, y, z, 0.11], [x * 1.5, y - 0.05, z - 0.2, 0.09], [x * 1.9, y - 0.14, z - 0.38, 0.016]], 0.03))
  }
  body.put(flesh(tail, 0.03), hide(({ z, up }) => mixed(mixed(STORM, NIGHT, step(0.35, 0.45, up)), SNOW, step(-1.34, -1.42, z)), 0.85), ['hips', 'tail.1', 'tail.2', 'tail.3'])
}

/** Few large crystals that lean to the back: on the shoulders, and behind the saddle. */
function ice(body: Piece, skin: Solid): void {
  const grow = (x: number, z: number, tall: number, lean: number, out: number, turn: number) => {
    let y = 1.9
    for (let i = 0; i < 60; i++) y -= Math.max(0, skin.d(x, y, z)) * 0.7
    const frame = move(x, y - 0.05, z).multiply(spin(-lean, 0, -out)).multiply(spin(0, turn, 0))
    body.put(gem(tall * 0.32, tall * 0.62, tall * 0.28).at(0, tall * 0.42, 0), shard, BODY, frame)
  }
  for (const [x, z, tall, lean, out, turn] of [
    [0, -0.56, 0.62, 34, 0, 10], [0.14, -0.48, 0.42, 26, 34, 40], [-0.14, -0.5, 0.46, 28, -34, 15],
    [0.2, 0.42, 0.42, 28, 46, 20], [-0.2, 0.42, 0.42, 28, -46, 50],
  ] as const) grow(x, z, tall, lean, out, turn)
}

const HEAD = move(0, 1.52, 0.88).multiply(spin(11, 0, 0))

function head(whole: Piece): void {
  const body = larger(whole, 1.3, [0, 1.5, 0.84], [0, 1.5, 0.84]) as Piece
  /** A dark forehead, and a white mask on the cheeks. */
  const face = hide(({ y, z }) =>
    mixed(mixed(STORM, NIGHT, step(0.05, 0.08, y) * 0.9), SNOW, 1 - step(0.005, 0.025, y - Math.max(0, 0.16 - z) * 0.1)), 0.85)
  const skull = flesh([
    egg(0.15, 0.125, 0.15).at(0, 0.015, 0), egg(0.075, 0.085, 0.1).at(0.085, -0.04, 0.02), egg(0.075, 0.085, 0.1).at(-0.085, -0.04, 0.02),
    limb([0, -0.012, 0.1], [0, -0.03, 0.31], 0.092, 0.058), limb([0, 0.028, 0.12], [0, 0.004, 0.32], 0.04, 0.032),
    limb([0.035, 0.066, 0.15], [0.12, 0.1, 0.04], 0.028, 0.032), limb([-0.035, 0.066, 0.15], [-0.12, 0.1, 0.04], 0.028, 0.032),
  ], 0.04)
    .cut(egg(0.038, 0.029, 0.042).at(0.082, 0.042, 0.135), 0.01).cut(egg(0.038, 0.029, 0.042).at(-0.082, 0.042, 0.135), 0.01)
  body.put(skull, face, ['head', 'neck.2'], HEAD)
  body.put(egg(0.046, 0.036, 0.036).at(0, 0.008, 0.36), hide(tones(0x06040e, 0x1c1830, 0x8088b0), 0.4), 'head', HEAD)
  const jaw = HEAD.clone().multiply(move(0, -0.085, 0.04)).multiply(spin(15, 0, 0))
  body.put(flesh([limb([0, -0.012, 0.0], [0, -0.012, 0.23], 0.062, 0.036)], 0.03).cut(egg(0.036, 0.022, 0.15).at(0, 0.026, 0.14), 0.008), face, 'jaw', jaw)
  body.put(egg(0.032, 0.012, 0.11).at(0, 0.014, 0.12), hide(tones(0x4a1030, 0xb03c5c, 0xff98a0), 0.4), 'jaw', jaw)
  body.put(egg(0.052, 0.02, 0.12).at(0, -0.07, 0.17), shadow, 'head', HEAD)
  const tooth = horn()

  for (const side of [1, -1] as const) {
    const M = mirrored(side, HEAD)
    const J = mirrored(side, jaw)
    body.put(egg(0.031, 0.025, 0.032).at(0.076, 0.042, 0.126), ember(tones(0x0848c8, 0x1090f0, 0x40d0ff)), 'head', M)
    for (const [x, z, long] of [[0.04, 0.315, 0.075], [0.06, 0.235, 0.045]] as const) {
      body.put(limb([x, -0.06, z], [x * 1.04, -0.066 - long, z + 0.004], 0.021, 0.006), tooth, 'head', M)
    }
    body.put(limb([0.034, 0.004, 0.21], [0.038, 0.07, 0.215], 0.019, 0.006), tooth, 'jaw', J)
    // Ears, dark outside and pale inside.
    const ear = trail([[0.086, 0.085, -0.03, 0.06], [0.112, 0.17, -0.05, 0.064], [0.135, 0.26, -0.065, 0.044], [0.15, 0.35, -0.075, 0.012]], 0.02)
    body.put(ear.cut(egg(0.032, 0.1, 0.045).turn(0, 0, -14).at(0.12, 0.2, 0.0), 0.01), hide(NIGHT, 0.8), ['head', `ear.${endOf(side)}`], M)
    body.put(egg(0.024, 0.075, 0.012).turn(-6, 0, -14).at(0.12, 0.195, -0.036), hide(SNOW, 0.8), `ear.${endOf(side)}`, M)
    // The hair of the cheeks.
    for (const [x, y, z, k, down] of [[0.125, 0.0, 0.0, 0.95, 60], [0.11, -0.08, 0.03, 0.8, 85]] as const) {
      body.put(trail([[0, 0, 0, 0.08 * k], [0, -0.09 * k, 0.01, 0.07 * k], [0, -0.24 * k, 0, 0.012]], 0.02), tuft(STORM, SNOW, 0.24 * k), ['head', 'neck.2'], M.clone().multiply(move(x, y, z)).multiply(spin(0, 65, 0)).multiply(spin(-(110 - down), 0, 0)))
    }
    // The reins, that hang from the collar.
    whole.put(
      trail([[0.117, 1.446, 1.1, 0.023], [0.27, 1.3, 0.86, 0.023], [0.34, 1.32, 0.6, 0.023], [0.26, 1.45, 0.36, 0.023], [0.09, 1.52, 0.22, 0.023]], 0.03),
      leather, ['head', 'neck.2', 'neck.1', 'chest'], mirrored(side),
    )
    body.put(trail([[0.088, -0.03, 0.17, 0.021], [0.07, 0.045, 0.2, 0.021], [0, 0.074, 0.205, 0.021]], 0.01), leather, 'head', M)
    body.put(ball(0.032).at(0.09, -0.03, 0.17), shard, 'head', M)
    paw(whole, `fore.3.${endOf(side)}`, mirrored(side, move(0.222, 0, 0.375)), { hide: hide(SNOW, 0.85), claw: NAIL, size: 0.142, toes: 3, sharp: 0.4 })
    paw(whole, `hind.4.${endOf(side)}`, mirrored(side, move(0.222, 0, -0.6)), { hide: hide(SNOW, 0.85), claw: NAIL, size: 0.132, toes: 3, sharp: 0.4 })
  }
  // One crystal on the forehead too.
  body.put(gem(0.052, 0.13, 0.046).at(0, 0.08, 0), shard, 'head', HEAD.clone().multiply(move(0, 0.11, 0.02)).multiply(spin(-30, 0, 0)))
}

export function wolf(): Piece[] {
  const body = new Piece(0.0115, true)
  torso(body)
  head(body)
  return [body]
}
