import { Matrix4 } from 'three'
import { flesh, larger, links, mirrored, stuck } from './anatomy.ts'
import { Creature, type Rest } from './creature.ts'
import { hide, mixed } from './hides.ts'
import { cloth, gold, iron, leather, step, tones, type Tones } from './materials.ts'
import { hit, idle, rear, run, type Manner } from './mount-clips.ts'
import { endOf, move, spin, type Side } from './parts.ts'
import { Piece, type Place } from './sculpture.ts'
import { ball, box, cone, egg, limb, Solid, trail } from './solid.ts'
import { saddle } from './tack.ts'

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

export const horseRig = () => new Creature({
  rests: RESTS,
  legs: {
    'fore.L': ['fore.1.L', 'fore.2.L', 'fore.3.L'], 'fore.R': ['fore.1.R', 'fore.2.R', 'fore.3.R'],
    'hind.L': ['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 'hind.R': ['hind.1.R', 'hind.2.R', 'hind.3.R', 'hind.4.R'],
  },
  late: { 'neck.2': 0.02, 'tail.2': 0.06, 'tail.3': 0.12, 'ear.L': 0.04 },
  clips: [idle(MANNER), run(MANNER), rear(MANNER), hit(MANNER)],
})

const BAY = tones(0x6a2a3c, 0xb45c2c, 0xf8b46c)
const SOOT = tones(0x4a2844, 0x743e3e, 0xc88058)
const CREAM = tones(0xb08078, 0xf0d8a8, 0xfffbe0)
const HOOF = tones(0x443448, 0x6e5a66, 0xbcaeb0)
const WINE = tones(0x5c1a50, 0xa82c54, 0xf06c64)

/** Red brown, darker on the back and on the knees, with four white socks. */
const coat = ({ x, y, up }: Place): Tones => {
  const isLeg = y < 0.72
  const knee = (1 - step(0.09, 0.12, Math.abs(y - 0.6))) * 0.75
  const back = step(0.68, 0.76, up) * step(1.28, 1.32, y) * 0.5
  const own = mixed(BAY, SOOT, Math.max(isLeg || Math.abs(x) > 0.12 ? knee : 0, back))
  return mixed(own, CREAM, 1 - step(0.41, 0.43, y))
}
const COAT = hide(coat)
/** The locks are shapes: here there is only their colour. */
const HAIR = hide(CREAM, 0.8)

/** The bones of the skin. What lies on it has the same ones, or the skin would come out of it. */
const BODY = [
  'hips', 'spine', 'chest', 'neck.1', 'neck.2', 'head',
  ...['L', 'R'].flatMap((end) => ['fore.1', 'fore.2', 'fore.3', 'hind.1', 'hind.2', 'hind.3', 'hind.4'].map((bone) => `${bone}.${end}`)),
]

function torso(body: Piece): void {
  const parts = [
    egg(0.3, 0.32, 0.36).at(0, 1.12, -0.5), egg(0.285, 0.31, 0.46).at(0, 1.1, -0.04), egg(0.3, 0.37, 0.32).at(0, 1.1, 0.42),
    // Two halves behind, and two muscles before.
    egg(0.17, 0.26, 0.26).at(0.14, 1.13, -0.58), egg(0.17, 0.26, 0.26).at(-0.14, 1.13, -0.58),
    egg(0.145, 0.19, 0.14).at(0.12, 1.06, 0.62), egg(0.145, 0.19, 0.14).at(-0.12, 1.06, 0.62),
    ...links([[0, 1.2, 0.46, 0.28], [0, 1.44, 0.68, 0.215], [0, 1.66, 0.84, 0.17], [0, 1.83, 0.96, 0.14]]),
    // The crest of the neck.
    ...links([[0, 1.42, 0.4, 0.12], [0, 1.66, 0.64, 0.105], [0, 1.88, 0.82, 0.085], [0, 1.95, 0.93, 0.07]]),
  ]
  for (const s of [1, -1]) {
    parts.push(
      limb([s * 0.2, 1.06, 0.45], [s * 0.205, 0.6, 0.5], 0.17, 0.088), egg(0.1, 0.17, 0.12).at(s * 0.235, 0.88, 0.45),
      ball(0.1).at(s * 0.205, 0.575, 0.512), limb([s * 0.205, 0.56, 0.5], [s * 0.205, 0.2, 0.465], 0.088, 0.1),
      limb([s * 0.18, 1.08, -0.55], [s * 0.225, 0.8, -0.43], 0.235, 0.15), egg(0.12, 0.2, 0.18).at(s * 0.22, 0.95, -0.55),
      limb([s * 0.22, 0.78, -0.45], [s * 0.215, 0.53, -0.74], 0.13, 0.08), limb([s * 0.215, 0.53, -0.75], [s * 0.21, 0.2, -0.7], 0.088, 0.1),
    )
  }
  const skin = flesh(parts, 0.07)
  body.put(skin, COAT, BODY)

  saddle(body, { skin, at: SADDLE, colors: WINE, low: 0.86, front: 0.3, back: 0.44, bones: BODY })
  // A plate on the chest, held by a strap that goes under the saddle.
  const strap = (z: number, y: number, wide: number, slope: number) => new Solid((_, b, c) => Math.max(Math.abs((b - y - (c - z) * slope) * 0.95) - wide, z - c), 9)
  body.put(skin.grow(0.022).hollow(0.02).keep(strap(0.24, 1.2, 0.055, -0.08), 0.012), leather, BODY)
  const plate = new Solid((x, y, z) => Math.max((Math.abs(x) - 0.22) * 0.9, (Math.abs(y - 1.13) + Math.abs(x) * 0.35 - 0.17) * 0.85, 0.5 - z), 9)
  body.put(skin.grow(0.045).hollow(0.03).keep(plate, 0.012), iron, 'chest')
  body.put(skin.grow(0.062).hollow(0.04).keep(plate, 0.014).cut(plate.grow(-0.042), 0.01), gold, 'chest')
  // A sun in its middle.
  const sun = move(0, 1.13, stuck(skin, [0, 1.13, 1.2], [0, 1.13, 0.3]).elements[14]! + 0.05)
  body.put(egg(0.06, 0.06, 0.036), gold, 'chest', sun)
  for (let i = 0; i < 6; i++) body.put(limb([0, 0.07, 0], [0, 0.105, 0], 0.022, 0.01), gold, 'chest', sun.clone().multiply(spin(0, 0, i * 60)))
  // A strap on the back, around the tail.
  body.put(skin.grow(0.026).hollow(0.024).keep(new Solid((_, y, z) => Math.max(Math.abs(y - 1.22) - 0.048, z + 0.36), 9), 0.012), leather, BODY)
}

function legs(body: Piece, side: Side): void {
  const M = mirrored(side)
  const end = endOf(side)
  for (const [bones, x, y, z, k] of [[[`fore.3.${end}`, `fore.2.${end}`], 0.205, 0.17, 0.48, 1.3], [[`hind.4.${end}`, `hind.3.${end}`], 0.21, 0.17, -0.685, 1.26]] as const) {
    const hoof = cone(-0.17, -0.055, 0.118 * k, 0.092 * k, 0.13 * k, 0.095 * k).grow(0.006).bend((a, b, c) => [a, b, c - (-0.055 - b) * 0.45], 0.85, 0.05)
    body.put(hoof.cut(box(0.3, 0.1, 0.3).at(0, -0.268, 0)), hide(HOOF), bones[0], mirrored(side, move(x, y, z)))
    // Large locks that fall on the hoof.
    const hair: Solid[] = []
    for (let i = 0; i < 6; i++) {
      const a = ((i + 0.5) / 6) * Math.PI * 2
      hair.push(trail([
        [Math.sin(a) * 0.05, 0.13, Math.cos(a) * 0.05, 0.062], [Math.sin(a) * 0.105, 0.03, Math.cos(a) * 0.108, 0.068], [Math.sin(a) * 0.17, -0.085, Math.cos(a) * 0.18, 0.016],
      ], 0.03))
    }
    body.put(flesh(hair, 0.018), HAIR, bones, M.clone().multiply(move(x, y, z)))
  }
}

const HEAD = move(0, 1.87, 1.0).multiply(spin(41, 0, 0))

/** The head was too small for such a neck. */
const onHead = (body: Piece) => larger(body, 1.36, [0, 1.84, 0.96], [0, 1.85, 0.95])

function head(whole: Piece): void {
  const body = onHead(whole)
  /** A white line on the forehead, down to the nose. */
  const face = hide((place) => {
    const { x, y, z } = place
    const blaze = step(0.0, 0.03, y) * (1 - step(0.036, 0.046, Math.abs(x)))
    const nose = step(0.4, 0.44, z)
    return mixed(mixed(BAY, SOOT, nose * 0.9), CREAM, blaze * (1 - nose))
  })
  const skull = flesh([
    egg(0.112, 0.112, 0.15).at(0, 0, 0.03), egg(0.05, 0.12, 0.115).at(0.064, -0.07, 0.03), egg(0.05, 0.12, 0.115).at(-0.064, -0.07, 0.03),
    limb([0, 0.005, 0.1], [0, -0.012, 0.4], 0.096, 0.07), egg(0.086, 0.07, 0.075).at(0, -0.018, 0.455),
    // The bones over the eyes, and the nostrils.
    limb([0.08, 0.07, 0.06], [0.088, 0.055, 0.17], 0.03, 0.022), limb([-0.08, 0.07, 0.06], [-0.088, 0.055, 0.17], 0.03, 0.022),
    egg(0.032, 0.034, 0.042).at(0.052, 0.014, 0.488), egg(0.032, 0.034, 0.042).at(-0.052, 0.014, 0.488),
  ], 0.04)
    .cut(egg(0.016, 0.02, 0.022).at(0.07, 0.018, 0.515), 0.008).cut(egg(0.016, 0.02, 0.022).at(-0.07, 0.018, 0.515), 0.008)
  body.put(skull, face, ['head', 'neck.2'], HEAD)
  body.put(flesh([limb([0, -0.1, 0.08], [0, -0.085, 0.36], 0.056, 0.046), egg(0.058, 0.036, 0.055).at(0, -0.088, 0.41)], 0.03), face, 'jaw', HEAD)

  for (const side of [1, -1] as const) {
    const M = mirrored(side, HEAD)
    body.put(egg(0.024, 0.038, 0.044).at(0.092, 0.026, 0.118), hide(tones(0x080410, 0x1c1018, 0x6a3a20), 0.3), 'head', M)
    body.put(ball(0.012).at(0.111, 0.042, 0.13), hide(tones(0xffffff, 0xffffff, 0xffffff), 0.5), 'head', M)
    const ear = trail([[0.062, 0.08, -0.03, 0.044], [0.08, 0.15, -0.045, 0.05], [0.09, 0.21, -0.035, 0.036], [0.086, 0.27, -0.01, 0.01]], 0.015)
      .cut(egg(0.022, 0.07, 0.03).at(0.088, 0.17, 0.0), 0.008)
    body.put(ear, face, `ear.${endOf(side)}`, M)
    // The bridle, and the reins on the neck.
    for (const line of [
      [[0.088, -0.02, 0.33, 0.022], [0.108, -0.05, 0.12, 0.022], [0.112, 0.03, -0.02, 0.022], [0.075, 0.105, -0.07, 0.022], [0, 0.122, -0.08, 0.022]],
      [[0.055, -0.12, 0.3, 0.022], [0.086, -0.02, 0.325, 0.023], [0.06, 0.063, 0.33, 0.023], [0, 0.08, 0.33, 0.023]],
    ] as const) body.put(trail(line, 0.008), leather, 'head', M)
    body.put(ball(0.036).at(0.096, -0.022, 0.33), gold, 'head', M)
    whole.put(
      trail([[0.135, 1.575, 1.32, 0.024], [0.2, 1.42, 1.04, 0.024], [0.27, 1.4, 0.76, 0.024], [0.27, 1.54, 0.46, 0.024], [0.09, 1.66, 0.27, 0.024]], 0.03),
      leather, ['head', 'neck.2', 'neck.1', 'chest'], mirrored(side),
    )
  }
  // A plate for the forehead.
  const guard = new Solid((x, y, z) => Math.max((Math.abs(x) - 0.066 + Math.max(0, z - 0.12) * 0.2) * 0.95, Math.abs(z - 0.13) - 0.16 + Math.abs(x) * 0.6, 0.03 - y), 9)
  body.put(skull.grow(0.03).hollow(0.024).keep(guard, 0.01), iron, 'head', HEAD)
  body.put(skull.grow(0.041).hollow(0.03).keep(guard, 0.01).cut(guard.grow(-0.024), 0.006), gold, 'head', HEAD)
  body.put(limb([0, 0.11, 0.1], [0, 0.23, 0.15], 0.036, 0.01), gold, 'head', HEAD)
}

/** Locks that fall on the left side of the neck, a few on the forehead, and the tail. */
function hair(body: Piece): void {
  const crest = [[1.53, 0.38], [1.71, 0.53], [1.86, 0.68], [1.98, 0.84]] as const
  const locks: Solid[] = []
  crest.forEach(([y, z], i) => {
    const long = 0.46 - Math.abs(i - 1.5) * 0.04
    const out = 0.18 + 0.02 * (3 - i)
    locks.push(trail([[-0.02, y - 0.05, z, 0.105], [0.09, y + 0.01, z + 0.01, 0.115], [out, y - 0.14, z + 0.015, 0.1], [out + 0.04, y - long * 0.7, z - 0.01, 0.07], [out + 0.03, y - long, z - 0.07, 0.016]], 0.04))
  })
  body.put(flesh(locks, 0.02), HAIR, ['chest', 'neck.1', 'neck.2', 'head'])
  onHead(body).put(trail([[0, 0.12, -0.07, 0.07], [0.015, 0.165, 0.03, 0.062], [0.05, 0.13, 0.13, 0.042], [0.06, 0.09, 0.2, 0.01]], 0.03), HAIR, 'head', HEAD)
  const tail: Solid[] = [trail([[0, 1.28, -0.78, 0.085], [0, 1.27, -0.94, 0.1], [0, 1.1, -1.06, 0.12]], 0.04)]
  for (let i = 0; i < 4; i++) {
    const a = ((i + 0.5) / 4) * Math.PI * 2
    const [x, z] = [Math.sin(a), Math.cos(a)]
    tail.push(trail([
      [x * 0.025, 1.2, -1.0 + z * 0.02, 0.085], [x * 0.095, 0.95, -1.12 + z * 0.07, 0.112], [x * 0.11, 0.68, -1.15 + z * 0.085, 0.095], [x * 0.05, 0.38 + (i % 2) * 0.07, -1.12 + z * 0.05, 0.016],
    ], 0.05))
  }
  body.put(flesh(tail, 0.022), HAIR, ['tail.1', 'tail.2', 'tail.3', 'hips'])
  body.put(cone(-0.04, 0.04, 0.125, 0.12).grow(0.014), cloth({ colors: WINE }), 'tail.1', new Matrix4().makeTranslation(0, 1.17, -1.03).multiply(spin(28, 0, 0)))
}

export function horse(): Piece[] {
  const body = new Piece(0.0125, true)
  torso(body)
  for (const side of [1, -1] as const) legs(body, side)
  head(body)
  hair(body)
  return [body]
}
