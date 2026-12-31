import { Matrix4 } from 'three'
import { flesh, larger, links, mirrored, stuck } from './anatomy.ts'
import { Creature, type Rest } from './creature.ts'
import { hide, mixed } from './hides.ts'
import { blend, cloth, gold, iron, leather, lock, paint, step, tones, type Tones } from './materials.ts'
import { hit, idle, rear, run, type Manner } from './mount-clips.ts'
import { endOf, move, nail, spin, type Side } from './parts.ts'
import { Piece, type Material, type Place } from './sculpture.ts'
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

const BAY = tones(0x2c0f1e, 0x8a4022, 0xf0a058)
const SOOT = tones(0x1a0d1c, 0x452226, 0xa8604a)
const CREAM = tones(0x8a5a52, 0xe8cd9c, 0xfffbe0)
const HOOF = tones(0x1a1218, 0x54424a, 0xa89a98)
const WINE = tones(0x2a0a2c, 0x7c1c3c, 0xd8504c)

/** Red brown, darker on the back and on the knees, with four white socks. */
const coat = ({ x, y, z, up }: Place): Tones => {
  const isLeg = y < 0.72
  const knee = Math.exp(-(((y - 0.6) / 0.14) ** 2)) * 0.75
  const back = step(0.4, 1, up) * step(1.2, 1.4, y) * 0.5
  const own = mixed(BAY, SOOT, Math.max(isLeg || Math.abs(x) > 0.12 ? knee : 0, back))
  return mixed(own, CREAM, (1 - step(0.33, 0.42, y + Math.sin(x * 60 + z * 40) * 0.02)))
}
const COAT = hide(coat, 0.55)

/** Hair in locks, painted along its length. */
const mane = (colors: Tones): Material => ({
  // Wider than the hair of a person.
  relief: (x, y, z) => 0.006 * lock(x * 0.55, y * 0.32, z * 0.55),
  paint(place) {
    const { x, y, z } = place
    const high = lock(x * 0.55, y * 0.32, z * 0.55)
    const color = blend(paint(colors, place, 1), colors[2], step(0.2, 0.7, high) * 0.4)
    return { color: blend(color, colors[0], step(-0.15, -0.7, high) * 0.4), rough: 0.8, metal: 0 }
  },
})
const HAIR = mane(CREAM)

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
      ball(0.092).at(s * 0.205, 0.575, 0.512), limb([s * 0.205, 0.56, 0.5], [s * 0.205, 0.2, 0.465], 0.076, 0.074),
      limb([s * 0.18, 1.08, -0.55], [s * 0.225, 0.8, -0.43], 0.235, 0.15), egg(0.12, 0.2, 0.18).at(s * 0.22, 0.95, -0.55),
      limb([s * 0.22, 0.78, -0.45], [s * 0.215, 0.53, -0.74], 0.13, 0.08), limb([s * 0.215, 0.53, -0.75], [s * 0.21, 0.2, -0.7], 0.078, 0.074),
    )
  }
  const skin = flesh(parts, 0.07)
  body.put(skin, COAT, BODY)

  saddle(body, { skin, at: SADDLE, colors: WINE, low: 0.86, front: 0.3, back: 0.44, bones: BODY })
  // A plate on the chest, held by a strap that goes under the saddle.
  const strap = (z: number, y: number, wide: number, slope: number) => new Solid((_, b, c) => Math.max(Math.abs((b - y - (c - z) * slope) * 0.95) - wide, z - c), 9)
  body.put(skin.grow(0.022).hollow(0.02).keep(strap(0.24, 1.2, 0.04, -0.08), 0.008), leather, BODY)
  const plate = new Solid((x, y, z) => Math.max((Math.abs(x) - 0.2) * 0.9, (Math.abs(y - 1.13) + Math.abs(x) * 0.35 - 0.14) * 0.85, 0.5 - z), 9)
  body.put(skin.grow(0.045).hollow(0.03).keep(plate, 0.012), iron, 'chest')
  body.put(skin.grow(0.054).hollow(0.034).keep(plate, 0.01).cut(plate.grow(-0.026), 0.006), gold, 'chest')
  // A sun in its middle.
  const sun = move(0, 1.13, stuck(skin, [0, 1.13, 1.2], [0, 1.13, 0.3]).elements[14]! + 0.05)
  body.put(egg(0.05, 0.05, 0.028), gold, 'chest', sun)
  for (let i = 0; i < 8; i++) body.put(limb([0, 0.06, 0], [0, i % 2 ? 0.085 : 0.105, 0], 0.014, 0.004), gold, 'chest', sun.clone().multiply(spin(0, 0, i * 45)))
  // Two straps on the back, down to the tail.
  body.put(skin.grow(0.022).hollow(0.02).keep(new Solid((_, y, z) => Math.max(Math.abs(y - 1.22) - 0.032, z + 0.36), 9), 0.008), leather, BODY)
  for (const side of [1, -1] as const) {
    for (let i = 0; i < 3; i++) {
      const at = [[0.315, 1.22, -0.52], [0.285, 1.22, -0.68], [0.29, 1.19, 0.52]][i]!
      body.put(nail(0.034), gold, i < 2 ? 'hips' : 'chest', mirrored(side, move(at[0]!, at[1]!, at[2]!).multiply(spin(0, i === 0 ? 85 : i === 1 ? 118 : 62, 0))))
    }
  }
}

function legs(body: Piece, side: Side): void {
  const M = mirrored(side)
  const end = endOf(side)
  for (const [bones, x, y, z, k] of [[[`fore.3.${end}`, `fore.2.${end}`], 0.205, 0.17, 0.48, 1], [[`hind.4.${end}`, `hind.3.${end}`], 0.21, 0.17, -0.685, 0.98]] as const) {
    const hoof = cone(-0.17, -0.055, 0.118 * k, 0.092 * k, 0.13 * k, 0.095 * k).grow(0.006).bend((a, b, c) => [a, b, c - (-0.055 - b) * 0.45], 0.85, 0.05)
    body.put(hoof.cut(box(0.3, 0.1, 0.3).at(0, -0.268, 0)), hide(HOOF, 0.4), bones[0], mirrored(side, move(x, y, z)))
    // Long hair that falls on the hoof.
    const hair: Solid[] = []
    for (let i = 0; i < 9; i++) {
      const a = (i / 9) * Math.PI * 2
      const long = 0.105 + 0.03 * Math.abs(Math.cos(a / 2 + Math.PI / 2)) + (i % 2) * 0.014
      hair.push(trail([
        [Math.sin(a) * 0.05, 0.1, Math.cos(a) * 0.05, 0.042], [Math.sin(a) * 0.09, 0.02, Math.cos(a) * 0.092, 0.042], [Math.sin(a) * 0.134, 0.03 - long, Math.cos(a) * 0.142, 0.007],
      ], 0.02))
    }
    body.put(flesh(hair, 0.022), HAIR, bones, M.clone().multiply(move(x, y, z)))
  }
}

const HEAD = move(0, 1.87, 1.0).multiply(spin(41, 0, 0))

/** The head was too small for such a neck. */
const onHead = (body: Piece) => larger(body, 1.14, [0, 1.84, 0.96], [0, 1.85, 0.95])

function head(whole: Piece): void {
  const body = onHead(whole)
  /** A white line on the forehead, down to the nose. */
  const face = hide((place) => {
    const { x, y, z } = place
    const blaze = step(0.0, 0.03, y) * (1 - step(0.022, 0.042, Math.abs(x) + Math.sin(z * 30) * 0.006))
    const nose = step(0.38, 0.5, z)
    return mixed(mixed(BAY, SOOT, nose * 0.9), CREAM, blaze * (1 - nose))
  }, 0.55)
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
    body.put(egg(0.022, 0.028, 0.036).at(0.092, 0.03, 0.115), hide(tones(0x080410, 0x1c1018, 0x6a3a20), 0.12), 'head', M)
    body.put(ball(0.0075).at(0.112, 0.042, 0.125), hide(tones(0xffffff, 0xffffff, 0xffffff), 0.2), 'head', M)
    const ear = trail([[0.062, 0.08, -0.03, 0.036], [0.078, 0.15, -0.045, 0.04], [0.088, 0.21, -0.035, 0.026], [0.084, 0.27, -0.01, 0.004]], 0.015)
      .cut(egg(0.022, 0.07, 0.03).at(0.088, 0.17, 0.0), 0.008)
    body.put(ear, face, `ear.${endOf(side)}`, M)
    // The bridle, and the reins on the neck.
    for (const line of [
      [[0.088, -0.02, 0.33, 0.016], [0.108, -0.05, 0.12, 0.016], [0.112, 0.03, -0.02, 0.016], [0.075, 0.105, -0.07, 0.016], [0, 0.122, -0.08, 0.016]],
      [[0.055, -0.12, 0.3, 0.016], [0.086, -0.02, 0.325, 0.017], [0.06, 0.063, 0.33, 0.017], [0, 0.08, 0.33, 0.017]],
    ] as const) body.put(trail(line, 0.008), leather, 'head', M)
    body.put(ball(0.024).at(0.099, -0.022, 0.33), gold, 'head', M)
    body.put(ball(0.022).at(0.113, 0.03, -0.02), gold, 'head', M)
    whole.put(
      trail([[0.108, 1.6, 1.26, 0.015], [0.18, 1.43, 1.04, 0.015], [0.262, 1.4, 0.76, 0.015], [0.262, 1.54, 0.46, 0.015], [0.09, 1.66, 0.27, 0.015]], 0.02),
      leather, ['head', 'neck.2', 'neck.1', 'chest'], mirrored(side),
    )
  }
  // A plate for the forehead.
  const guard = new Solid((x, y, z) => Math.max((Math.abs(x) - 0.066 + Math.max(0, z - 0.12) * 0.2) * 0.95, Math.abs(z - 0.13) - 0.16 + Math.abs(x) * 0.6, 0.03 - y), 9)
  body.put(skull.grow(0.03).hollow(0.024).keep(guard, 0.01), iron, 'head', HEAD)
  body.put(skull.grow(0.037).hollow(0.028).keep(guard, 0.008).cut(guard.grow(-0.017), 0.005), gold, 'head', HEAD)
  body.put(limb([0, 0.115, 0.1], [0, 0.23, 0.15], 0.026, 0.004), gold, 'head', HEAD)
}

/** Locks that fall on the left side of the neck, a few on the forehead, and the tail. */
function hair(body: Piece): void {
  const crest = [[1.5, 0.36], [1.63, 0.46], [1.74, 0.56], [1.84, 0.66], [1.93, 0.76], [1.995, 0.86], [2.0, 0.96]] as const
  const locks: Solid[] = []
  crest.forEach(([y, z], i) => {
    const long = 0.4 - Math.abs(i - 2.5) * 0.03
    const out = 0.17 + 0.012 * (6 - i)
    locks.push(trail([[-0.02, y - 0.05, z, 0.07], [0.09, y + 0.005, z + 0.01, 0.072], [out, y - 0.13, z + 0.015, 0.06], [out + 0.035, y - long * 0.7, z - 0.01 + (i % 2) * 0.03, 0.042], [out + 0.03, y - long, z - 0.05, 0.006]], 0.03))
  })
  body.put(flesh(locks, 0.025), HAIR, ['chest', 'neck.1', 'neck.2', 'head'])
  onHead(body).put(flesh([
    trail([[0, 0.13, -0.06, 0.05], [0.02, 0.165, 0.03, 0.042], [0.045, 0.13, 0.13, 0.028], [0.05, 0.1, 0.2, 0.004]], 0.02),
    trail([[0, 0.13, -0.06, 0.05], [-0.03, 0.16, 0.02, 0.036], [-0.06, 0.12, 0.09, 0.022], [-0.066, 0.09, 0.14, 0.004]], 0.02),
  ], 0.02), HAIR, 'head', HEAD)
  const tail: Solid[] = [trail([[0, 1.28, -0.78, 0.07], [0, 1.27, -0.94, 0.082], [0, 1.1, -1.06, 0.1]], 0.04)]
  for (let i = 0; i < 6; i++) {
    const a = (i / 6) * Math.PI * 2
    const [x, z] = [Math.sin(a), Math.cos(a)]
    tail.push(trail([
      [x * 0.025, 1.2, -1.0 + z * 0.02, 0.066], [x * 0.075, 0.95, -1.12 + z * 0.06, 0.074], [x * 0.085, 0.68, -1.15 + z * 0.075, 0.06], [x * 0.05, 0.4 + (i % 3) * 0.05, -1.12 + z * 0.05, 0.006],
    ], 0.04))
  }
  body.put(flesh(tail, 0.03), HAIR, ['tail.1', 'tail.2', 'tail.3', 'hips'])
  body.put(cone(-0.03, 0.03, 0.105, 0.1).grow(0.006), cloth({ colors: WINE }), 'tail.1', new Matrix4().makeTranslation(0, 1.17, -1.03).multiply(spin(28, 0, 0)))
}

export function horse(): Piece[] {
  const body = new Piece(0.0125, true)
  torso(body)
  for (const side of [1, -1] as const) legs(body, side)
  head(body)
  hair(body)
  return [body]
}
