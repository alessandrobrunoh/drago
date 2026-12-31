import type { Matrix4 } from 'three'
import { fang, flesh, links, mirrored, paw, scute, tiles, type Triple } from './anatomy.ts'
import { Creature, type Rest } from './creature.ts'
import { hide, HORN, horn, mixed } from './hides.ts'
import { blend, crystal, ember, leather, lock, paint, shadow, step, tones, type Tones } from './materials.ts'
import { hit, idle, lunge, run, type Manner } from './mount-clips.ts'
import { endOf, gem, move, spin } from './parts.ts'
import { Piece, type Material, type Place } from './sculpture.ts'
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

const NIGHT = tones(0x10122e, 0x2c4078, 0x86b4e8)
const STORM = tones(0x222e60, 0x6484bc, 0xd0e8ff)
const SNOW = tones(0x6474ac, 0xd4e2f4, 0xffffff)
const ICE = tones(0x1c62d0, 0x66ccff, 0xf0ffff)
const PELT = tones(0x201a38, 0x4a4478, 0xa8a4d8)

/** Night on the back, snow under the belly and on the paws. */
const coat = ({ x, y, z, up }: Place): Tones => {
  const back = step(0.0, 0.75, up) * step(0.85, 1.15, y)
  const low = Math.max((1 - step(-0.7, -0.1, up)) * step(0.5, 0.7, y), 1 - step(0.22, 0.5, y + Math.sin(x * 40 + z * 30) * 0.02))
  return mixed(mixed(STORM, NIGHT, back), SNOW, low)
}

/** Short hair, combed to the back. */
const pelt = (colors: (place: Place) => Tones, deep = 0.005): Material => {
  const comb = (x: number, y: number, z: number) => lock(x * 0.5, z * 0.8 + y * 0.3, y * 0.5)
  return {
    relief: (x, y, z) => deep * comb(x, y, z),
    paint(place) {
      const own = colors(place)
      const high = comb(place.x, place.y, place.z)
      const color = blend(paint(own, place, 1), own[2], step(0.2, 0.7, high) * 0.3)
      return { color: blend(color, own[0], step(-0.15, -0.7, high) * 0.3), rough: 0.85, metal: 0 }
    },
  }
}
const COAT = pelt(coat)
/** A lock is darker where it grows, and white at the point. */
const tuft = (from: Tones, to: Tones, long: number) => hide(({ y }) => mixed(from, to, step(-0.35 * long, -0.95 * long, y)), 0.85, 0.004)

const shard = crystal(ICE)
const NAIL = horn(tones(0x140e20, 0x3a3450, 0x9c96b8), 0)

function torso(body: Piece): void {
  const parts = [
    egg(0.27, 0.35, 0.34).at(0, 1.0, 0.28), egg(0.215, 0.26, 0.36).at(0, 1.03, -0.12), egg(0.215, 0.25, 0.26).at(0, 1.0, -0.46),
    ...links([[0, 1.08, 0.38, 0.27], [0, 1.26, 0.6, 0.225], [0, 1.42, 0.78, 0.17]]),
  ]
  for (const s of [1, -1]) {
    parts.push(
      limb([s * 0.17, 0.98, 0.36], [s * 0.225, 0.64, 0.22], 0.17, 0.098), egg(0.09, 0.16, 0.13).at(s * 0.23, 0.86, 0.34),
      limb([s * 0.225, 0.64, 0.22], [s * 0.215, 0.18, 0.33], 0.096, 0.076), limb([s * 0.215, 0.2, 0.33], [s * 0.215, 0.1, 0.365], 0.076, 0.094), egg(0.07, 0.13, 0.085).at(s * 0.23, 0.5, 0.25),
      limb([s * 0.15, 0.98, -0.48], [s * 0.225, 0.68, -0.33], 0.19, 0.115), egg(0.1, 0.2, 0.17).at(s * 0.21, 0.86, -0.46),
      limb([s * 0.225, 0.67, -0.34], [s * 0.22, 0.4, -0.7], 0.112, 0.062), limb([s * 0.22, 0.4, -0.71], [s * 0.215, 0.18, -0.64], 0.064, 0.068), limb([s * 0.215, 0.19, -0.64], [s * 0.215, 0.095, -0.605], 0.068, 0.088),
    )
  }
  const skin = flesh(parts, 0.07)
  body.put(skin, COAT, BODY)
  locks(body, skin)
  ice(body, skin)
  saddle(body, { skin, at: SADDLE, colors: PELT, low: 0.86, front: 0.28, back: 0.3, bones: BODY })
}

/** Large locks, as cut with a knife: the collar, the shoulders, the breeches. */
function locks(body: Piece, skin: Solid): void {
  const rows = (top: Triple, low: Triple, up: Triple, counts: readonly number[], gap: number, size: number, from: Tones, to: Tones) => {
    tiles(skin, { top, low, up, rows: counts, gap }, (at: Matrix4, t) => {
      const k = size * (1 - 0.12 * t)
      const frame = at.multiply(move(0, 0.06 * k, -0.004)).multiply(spin(9, 0, 0))
      for (const side of [1, -1] as const) body.put(scute(0.085 * k, 0.24 * k, 0.03 * k), tuft(from, to, 0.24 * k), BODY, mirrored(side, frame))
    })
  }
  // The collar, in three turns that open towards the back.
  rows([0.0, 1.52, 0.74], [0.06, 1.12, 0.78], [0, 0.35, 1], [1, 1, 1, 1], 0, 0.95, STORM, SNOW)
  rows([0.0, 1.46, 0.6], [0.08, 0.94, 0.66], [0, 0.4, 1], [1, 1, 1, 1, 1], 0, 1.15, NIGHT, STORM)
  rows([0.0, 1.38, 0.46], [0.1, 0.86, 0.5], [0, 0.5, 1], [1, 1, 1, 1, 1], 0, 1.25, NIGHT, STORM)
  rows([0.1, 0.72, 0.2], [0.18, 0.56, 0.16], [0, 1, 0.3], [2, 1], 0.1, 0.75, STORM, SNOW)
  rows([0.1, 0.96, -0.5], [0.12, 0.64, -0.46], [0, 1, 0.5], [2, 2, 2, 1], 0.15, 0.95, STORM, SNOW)
  // The breast is white.
  for (const [x, y, z, k] of [[0, 1.08, 0.72, 1.2], [0.1, 1.0, 0.66, 1.05], [-0.1, 1.0, 0.66, 1.05], [0, 0.9, 0.64, 1.1]] as const) {
    body.put(scute(0.1 * k, 0.24 * k, 0.034 * k), tuft(STORM, SNOW, 0.24 * k), BODY, move(x, y + 0.08, z).multiply(spin(-8, x * 300, 0)))
  }
  const tail: Solid[] = [...links([[0, 1.06, -0.62, 0.1], [0, 1.1, -0.86, 0.135], [0, 1.03, -1.1, 0.165], [0, 0.9, -1.34, 0.13], [0, 0.76, -1.6, 0.012]])]
  for (let i = 0; i < 9; i++) {
    const a = i * 2.4
    const t = i / 9
    const [x, y, z] = [Math.sin(a) * 0.09, 1.08 - t * 0.17, -0.9 - t * 0.4]
    tail.push(trail([[x, y + Math.cos(a) * 0.09, z, 0.07], [x * 1.9, y + Math.cos(a) * 0.15 - 0.05, z - 0.16, 0.045], [x * 2.1, y + Math.cos(a) * 0.15 - 0.13, z - 0.29, 0.005]], 0.02))
  }
  body.put(flesh(tail, 0.035), pelt(({ z, up }) => mixed(mixed(STORM, NIGHT, step(0, 0.8, up)), SNOW, step(-1.28, -1.5, z))), ['hips', 'tail.1', 'tail.2', 'tail.3'])
}

/** Crystals that lean to the back: small on the neck and on the shoulders, large behind the saddle. */
function ice(body: Piece, skin: Solid): void {
  const grow = (x: number, z: number, tall: number, lean: number, out: number, turn: number) => {
    let y = 1.9
    for (let i = 0; i < 60; i++) y -= Math.max(0, skin.d(x, y, z)) * 0.7
    const frame = move(x, y - 0.05, z).multiply(spin(-lean, 0, -out)).multiply(spin(0, turn, 0))
    body.put(gem(tall * 0.26, tall * 0.62, tall * 0.22).at(0, tall * 0.42, 0), shard, BODY, frame)
  }
  for (const [x, z, tall, lean, out, turn] of [
    [0, -0.52, 0.52, 34, 0, 10], [0.1, -0.44, 0.36, 24, 24, 40], [-0.1, -0.46, 0.4, 28, -26, 15], [0.07, -0.64, 0.38, 48, 14, 70], [-0.08, -0.66, 0.32, 52, -18, 30], [0.17, -0.56, 0.24, 36, 46, 0], [-0.17, -0.58, 0.26, 36, -44, 55],
    [0.0, 0.62, 0.2, 40, 0, 20], [0.0, 0.5, 0.25, 44, 0, 50],
    [0.2, 0.44, 0.3, 26, 44, 20], [0.24, 0.35, 0.22, 34, 60, 60], [0.16, 0.53, 0.2, 18, 34, 0], [-0.2, 0.44, 0.27, 26, -44, 50], [-0.24, 0.35, 0.24, 34, -60, 10], [-0.16, 0.53, 0.2, 18, -34, 30],
  ] as const) grow(x, z, tall, lean, out, turn)
}

const HEAD = move(0, 1.52, 0.88).multiply(spin(11, 0, 0))

function head(body: Piece): void {
  /** A dark forehead, and a white mask around the eyes and on the cheeks. */
  const face = pelt(({ x, y, z }) => {
    const mask = Math.max(1 - step(-0.01, 0.045, y - Math.max(0, 0.16 - z) * 0.1), Math.exp(-(((Math.abs(x) - 0.075) / 0.026) ** 2 + ((y - 0.085) / 0.022) ** 2 + ((z - 0.12) / 0.05) ** 2)))
    return mixed(mixed(STORM, NIGHT, step(0.02, 0.11, y) * 0.9), SNOW, mask)
  }, 0.003)
  const skull = flesh([
    egg(0.15, 0.125, 0.15).at(0, 0.015, 0), egg(0.075, 0.085, 0.1).at(0.085, -0.04, 0.02), egg(0.075, 0.085, 0.1).at(-0.085, -0.04, 0.02),
    limb([0, -0.012, 0.1], [0, -0.03, 0.31], 0.092, 0.058), limb([0, 0.028, 0.12], [0, 0.004, 0.32], 0.04, 0.032),
    limb([0.035, 0.066, 0.15], [0.12, 0.1, 0.04], 0.028, 0.032), limb([-0.035, 0.066, 0.15], [-0.12, 0.1, 0.04], 0.028, 0.032),
  ], 0.04)
    .cut(egg(0.034, 0.022, 0.04).at(0.082, 0.045, 0.135), 0.01).cut(egg(0.034, 0.022, 0.04).at(-0.082, 0.045, 0.135), 0.01)
  body.put(skull, face, ['head', 'neck.2'], HEAD)
  body.put(egg(0.036, 0.028, 0.03).at(0, 0.01, 0.362), hide(tones(0x06040e, 0x1c1830, 0x8088b0), 0.2), 'head', HEAD)
  const jaw = HEAD.clone().multiply(move(0, -0.085, 0.04)).multiply(spin(15, 0, 0))
  body.put(flesh([limb([0, -0.012, 0.0], [0, -0.012, 0.23], 0.062, 0.036)], 0.03).cut(egg(0.036, 0.022, 0.15).at(0, 0.026, 0.14), 0.008), face, 'jaw', jaw)
  body.put(egg(0.032, 0.012, 0.11).at(0, 0.014, 0.12), hide(tones(0x4a1030, 0xb03c5c, 0xff98a0), 0.4), 'jaw', jaw)
  body.put(egg(0.052, 0.02, 0.12).at(0, -0.07, 0.17), shadow, 'head', HEAD)
  const tooth = horn(HORN, 0)

  for (const side of [1, -1] as const) {
    const M = mirrored(side, HEAD)
    const J = mirrored(side, jaw)
    body.put(egg(0.027, 0.0185, 0.03).at(0.076, 0.045, 0.125), ember(tones(0x1878e0, 0x7ce4ff, 0xf4ffff)), 'head', M)
    for (const [x, z, long] of [[0.041, 0.318, 0.075], [0.056, 0.27, 0.036], [0.064, 0.225, 0.042], [0.018, 0.35, 0.03]] as const) {
      body.put(fang([x, -0.066, z], [x * 1.04, -0.07 - long, z + 0.004], 0.0145), tooth, 'head', M)
    }
    for (const [x, z, long] of [[0.03, 0.222, 0.06], [0.043, 0.17, 0.034], [0.048, 0.125, 0.034]] as const) body.put(fang([x, 0.006, z], [x * 1.1, 0.012 + long, z + 0.006], 0.013), tooth, 'jaw', J)
    // Ears, dark outside and pale inside.
    const ear = trail([[0.086, 0.085, -0.03, 0.05], [0.112, 0.17, -0.05, 0.052], [0.135, 0.26, -0.065, 0.034], [0.15, 0.36, -0.075, 0.004]], 0.02)
    body.put(ear.cut(egg(0.032, 0.1, 0.045).turn(0, 0, -14).at(0.12, 0.2, 0.0), 0.01), hide(NIGHT, 0.8), ['head', `ear.${endOf(side)}`], M)
    body.put(egg(0.024, 0.075, 0.012).turn(-6, 0, -14).at(0.12, 0.195, -0.036), hide(SNOW, 0.8), `ear.${endOf(side)}`, M)
    // The hair of the cheeks.
    for (const [x, y, z, k, down] of [[0.125, 0.02, 0.0, 0.8, 55], [0.13, -0.05, 0.03, 0.75, 75], [0.09, -0.1, 0.03, 0.6, 95]] as const) {
      body.put(trail([[0, 0, 0, 0.06 * k], [0, -0.09 * k, 0.01, 0.05 * k], [0, -0.24 * k, 0, 0.004]], 0.02), tuft(STORM, SNOW, 0.24 * k), ['head', 'neck.2'], M.clone().multiply(move(x, y, z)).multiply(spin(0, 65, 0)).multiply(spin(-(110 - down), 0, 0)).multiply(spin(0, 0, 0)))
    }
    // The reins, that hang from the collar.
    body.put(
      trail([[0.1, 1.46, 1.04, 0.0145], [0.24, 1.32, 0.84, 0.0145], [0.3, 1.32, 0.6, 0.0145], [0.24, 1.44, 0.36, 0.0145], [0.09, 1.52, 0.22, 0.0145]], 0.02),
      leather, ['head', 'neck.2', 'neck.1', 'chest'], mirrored(side),
    )
    body.put(trail([[0.088, -0.03, 0.17, 0.0155], [0.07, 0.045, 0.2, 0.0155], [0, 0.074, 0.205, 0.0155]], 0.01), leather, 'head', M)
    body.put(ball(0.022).at(0.09, -0.03, 0.17), shard, 'head', M)
    paw(body, `fore.3.${endOf(side)}`, mirrored(side, move(0.215, 0, 0.375)), { hide: hide(SNOW, 0.85, 0.004), claw: NAIL, size: 0.105, toes: 4, sharp: 0.5 })
    paw(body, `hind.4.${endOf(side)}`, mirrored(side, move(0.215, 0, -0.6)), { hide: hide(SNOW, 0.85, 0.004), claw: NAIL, size: 0.098, toes: 4, sharp: 0.5 })
  }
  // Ice on the forehead too, as a crown.
  for (const [x, z, tall, lean, out] of [[0, 0.03, 0.17, 30, 0], [0.045, -0.02, 0.12, 36, 18], [-0.045, -0.02, 0.12, 36, -18]] as const) {
    body.put(gem(tall * 0.25, tall * 0.62, tall * 0.22).at(0, tall * 0.4, 0), shard, 'head', HEAD.clone().multiply(move(x, 0.115, z)).multiply(spin(-lean, 0, -out)))
  }
}

export function wolf(): Piece[] {
  const body = new Piece(0.0115, true)
  torso(body)
  head(body)
  return [body]
}
