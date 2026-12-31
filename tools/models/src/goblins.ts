import { Vector3 } from 'three'
import { fang, flesh, larger, links, mirrored, paw } from './anatomy.ts'
import { BOW_CLIPS, CLUB_CLIPS, goblinRig, STAFF_CLIPS } from './goblin-clips.ts'
import { hide, HORN, horn, mixed } from './hides.ts'
import { Human, type Build, type Triple } from './human.ts'
import { ARCANE, blend, cloth, crystal, darkLeather, ember, fur, iron, leather, shadow, step, tones, wood, type Tones } from './materials.ts'
import { endOf, feather, fist, folds, gem, move, sheet, spin, tube } from './parts.ts'
import { Piece, type Material, type Place } from './sculpture.ts'
import { along, ball, box, cone, egg, limb, ring, rock, Solid, trail } from './solid.ts'

/**
 * The goblins of the camps: a head too big, ears bigger still, and a smile that
 * nobody wants to see from near. Sculpted as tall as a character, then made smaller.
 */

/** The head is sculpted on a neck, then it grows and sinks between the shoulders. */
const [NECK, SUNK, GROWN] = [[0, 1.2, 0], [0, 1.12, 0.045], 1.17] as const
const onHead = (body: Piece) => larger(body, GROWN, NECK, SUNK)
const sunk = ([x, y, z]: Triple): Triple => [x * GROWN, SUNK[1] + (y - NECK[1]) * GROWN, SUNK[2] + z * GROWN]

/** Where an ear begins and ends, before the head grows. */
const EAR: readonly [Triple, Triple] = [[0.16, 1.41, 0.0], [0.56, 1.5, -0.12]]
const BUILD: Build = {
  shoulders: 0.2, thighs: 0.1, low: 0.2,
  more: [1, -1].map((s) => {
    const [from, to] = EAR.map((at) => sunk([at[0] * s, at[1], at[2]])) as [Triple, Triple]
    return [s === 1 ? 'ear.L' : 'ear.R', 'head', from, to] as const
  }),
}
const human = new Human(BUILD)

export const goblinBody = () => goblinRig(BUILD, CLUB_CLIPS)
export const archerBody = () => goblinRig(BUILD, BOW_CLIPS)
export const shamanBody = () => goblinRig(BUILD, STAFF_CLIPS)

const GREEN = tones(0x1a3432, 0x55802c, 0xbcd860)
const OLIVE = tones(0x2e2c20, 0x7e7c30, 0xdccb66)
const TEAL = tones(0x162c3c, 0x35765e, 0x94d69c)
const PINK = tones(0x5c2430, 0xb8664e, 0xf4b088)
const NAIL = tones(0x3a2a2e, 0x9c8464, 0xf0dcae)
const RAG = tones(0x2c1626, 0x94301e, 0xec7a3c)
const SAND = tones(0x3a2030, 0xb07a34, 0xf4cc76)
const ROBE = tones(0x220f3c, 0x6b32a4, 0xc489f0)
const TOOTH = tones(0x6a5040, 0xe4d09a, 0xfffbe0)

/** The skin: lighter on the belly and on the face, warm on nose, knuckles and ears. */
const flushed = (skin: Tones): Material => hide(({ up, z }: Place) => mixed(skin, [skin[0], blend(skin[1], skin[2], 0.35), skin[2]], step(0.05, 0.2, z) * (1 - Math.abs(up)) * 0.6), 0.58)

/** Everything that the three have in common. */
function naked(body: Piece, tone: Tones): void {
  const skin = flushed(tone)
  const warm = hide(({ z }) => mixed(tone, PINK, step(0.18, 0.36, z) * 0.55), 0.55)
  const parts = [
    // A round belly under a narrow chest.
    egg(0.175, 0.165, 0.16).at(0, 0.71, 0.045), egg(0.185, 0.14, 0.135).at(0, 0.94, -0.005), egg(0.15, 0.1, 0.13).at(0, 0.585, 0),
    limb([0, 0.98, -0.02], [0, 1.2, 0.05], 0.1, 0.1), egg(0.15, 0.09, 0.08).at(0, 1.05, -0.07),
  ]
  body.put(flesh(parts, 0.07), skin, ['hips', 'spine', 'chest', 'neck', 'head'])
  body.put(ball(0.014).at(0, 0.7, 0.206), hide(PINK), 'spine')

  for (const side of [1, -1] as const) {
    const end = endOf(side)
    const at = (name: string) => human.rest(`${name}.${end}`).toArray() as [number, number, number]
    const [shoulder, elbow, wrist, hip, knee, ankle] = ['arm', 'forearm', 'hand', 'thigh', 'calf', 'foot'].map(at) as [number, number, number][]
    body.put(flesh([
      limb([side * 0.1, 1.04, -0.01], shoulder!, 0.08, 0.082), limb(shoulder!, elbow!, 0.07, 0.048),
      limb(elbow!, wrist!, 0.05, 0.046), egg(0.062, 0.095, 0.062).place(human.frame(`forearm.${end}`)).at(0, 0, 0),
    ], 0.035), skin, ['chest', `shoulder.${end}`, `arm.${end}`, `forearm.${end}`, `hand.${end}`])
    fist(body, human, side, { skin })
    for (let i = 0; i < 4; i++) {
      const z = 0.052 - i * 0.0345
      body.put(fang([side * 0.018, 0.076, z], [side * 0.058, 0.066, z], 0.011), horn(NAIL, 0), `hand.${end}`, human.frame(`hand.${end}`))
    }
    body.put(flesh([
      limb([side * 0.09, 0.56, 0], knee!, 0.098, 0.066), limb(knee!, ankle!, 0.066, 0.047), egg(0.052, 0.085, 0.055).at(knee![0], 0.23, -0.03), ball(0.05).at(knee![0], knee![1], 0.04),
      limb(hip!, knee!, 0.09, 0.066),
    ], 0.035), skin, ['hips', `thigh.${end}`, `calf.${end}`, `foot.${end}`])
    paw(body, [`foot.${end}`, `toes.${end}`], mirrored(side, move(0.145, 0, 0.055).multiply(spin(0, 10, 0))), { hide: skin, claw: horn(NAIL, 0), size: 0.098, toes: 3, sharp: 0.5 })
  }

  const face = [
    egg(0.192, 0.158, 0.172).at(0, 1.43, 0.02), egg(0.165, 0.082, 0.14).at(0, 1.315, 0.07), egg(0.08, 0.05, 0.05).at(0, 1.262, 0.15),
  ]
  for (const s of [1, -1]) {
    // An angry brow, cheeks that go up because it laughs.
    face.push(limb([s * 0.028, 1.452, 0.182], [s * 0.15, 1.515, 0.115], 0.03, 0.026), egg(0.06, 0.042, 0.05).at(s * 0.112, 1.366, 0.128))
  }
  const grin = box(0.13, 0.024, 0.2, 0.018).bend((x, y, z) => [x, y - x * x * 3.6, z], 0.75, 0.05).at(0, 1.3, 0.24)
  const head = onHead(body)
  head.put(flesh(face, 0.045).cut(grin, 0.012), skin, ['head', 'neck'])
  head.put(egg(0.13, 0.055, 0.105).at(0, 1.312, 0.082), shadow, 'head')
  head.put(flesh(links([[0, 1.452, 0.16, 0.034], [0, 1.41, 0.255, 0.037], [0, 1.358, 0.318, 0.034], [0, 1.31, 0.333, 0.02]]).concat([egg(0.03, 0.022, 0.034).at(0.034, 1.395, 0.236), egg(0.03, 0.022, 0.034).at(-0.034, 1.395, 0.236)]), 0.02), warm, 'head')
  for (const side of [1, -1] as const) {
    const M = mirrored(side)
    head.put(egg(0.04, 0.033, 0.03).at(0.078, 1.43, 0.158), ember(tones(0xc05a00, 0xffb010, 0xffe870)), 'head', M)
    head.put(egg(0.011, 0.022, 0.012).at(0.07, 1.428, 0.183), shadow, 'head', M)
    const tooth = horn(TOOTH, 0)
    // Two large fangs from below, and small teeth where there is room.
    head.put(fang([0.074, 1.29, 0.176], [0.082, 1.368, 0.198], 0.0185), tooth, 'head', M)
    for (const [x, y, z, long] of [[0.022, 1.327, 0.196, -0.036], [0.05, 1.332, 0.19, -0.03], [0.1, 1.352, 0.158, -0.036], [0.026, 1.28, 0.198, 0.03], [0.112, 1.308, 0.146, 0.034]] as const) {
      head.put(fang([x, y, z], [x, y + long, z + 0.006], 0.0145), tooth, 'head', M)
    }
    const ear = `ear.${endOf(side)}`
    const frame = along(...(EAR.map((at) => new Vector3(...at)) as [Vector3, Vector3]))
    const leaf = (wide: number, long: number, thick: number) => new Solid((x, y, z) => {
      const t = Math.max(0, Math.min(1, y / long))
      const half = wide * Math.min(1, 0.5 + t * 2.6) * (1 - t ** 1.7)
      const cup = z + x * x * 3.2 - t * t * 0.05
      return Math.max(Math.hypot(Math.max(0, Math.abs(x) - half + thick) * 0.75, cup * 0.85) - thick * (1 - t * 0.5), -y - 0.03)
    }, long * 0.6 + wide, 0, long / 2, 0)
    head.put(leaf(0.098, 0.42, 0.019),hide(({ y }) => mixed(tone, PINK, step(0.26, 0.42, y) * 0.35), 0.55), ['head', ear], mirrored(side, frame))
    head.put(leaf(0.066, 0.34, 0.012).at(0, 0.02, 0.013), hide(PINK, 0.6), ['head', ear], mirrored(side, frame))
  }
}

/** The back and the front of a loincloth, with a ragged border. */
function loincloth(body: Piece, colors: Tones, low = 0.27): void {
  const hem = (x: number) => 0.022 * Math.abs(Math.sin(x * 46)) + Math.abs(x) * 0.18
  const front = sheet(low, 0.6, 0.011, (x, y) => 0.168 + (0.6 - y) * 0.13 - x * x * 1.6 + 0.008 * Math.sin(x * 40), (y) => 0.1 + (0.6 - y) * 0.06, hem, 0.2)
  const back = sheet(low - 0.03, 0.635, 0.011, (x, y) => -0.142 - (0.6 - y) * 0.16 + x * x * 1.6 + 0.008 * Math.sin(x * 36), (y) => 0.12 + (0.6 - y) * 0.08, hem, -0.18)
  body.put(front, cloth({ colors, border: (x, y) => y - low - hem(x), trim: 0.0 }), ['hips', 'tabard.1', 'tabard.2'])
  body.put(back, cloth({ colors, border: (x, y) => y - low - hem(x), trim: 0.0 }), ['hips', 'thigh.L', 'thigh.R'])
}

function belt(body: Piece, material: Material): void {
  body.put(cone(0.578, 0.642, 0.182, 0.19, 0.176, 0.19).grow(0.006).turn(4, 0, 3).at(0, 0, 0.004), material, 'hips')
}

/** The frame of what the fist holds: y goes up along the stick, away from the hand. */
const held = human.frame('hand.R').multiply(move(0, 0.115, 0)).multiply(spin(90, 0, 0))
const HAND = 'hand.R'
const bone = horn(HORN, 0)

/** A small skull that looks along +z, 1 unit wide. */
function skull(s: number): Solid {
  return egg(s * 0.5, s * 0.46, s * 0.52).add(box(s * 0.28, s * 0.24, s * 0.26, s * 0.1).at(0, -s * 0.42, s * 0.16), s * 0.16)
    .cut(egg(s * 0.15, s * 0.14, s * 0.2).at(s * 0.2, -s * 0.06, s * 0.45), s * 0.05).cut(egg(s * 0.15, s * 0.14, s * 0.2).at(-s * 0.2, -s * 0.06, s * 0.45), s * 0.05)
    .cut(egg(s * 0.05, s * 0.09, s * 0.12).at(0, -s * 0.25, s * 0.48), s * 0.02)
}

/** Strips around an arm or a leg. */
function wraps(body: Piece, limbName: string, from: number, to: number, r0: number, r1: number, count: number, material: Material): void {
  const frame = human.frame(limbName)
  for (let i = 0; i < count; i++) {
    const t = count === 1 ? 0 : i / (count - 1)
    body.put(ring(r0 + (r1 - r0) * t, 0.0135).turn(i % 2 ? 10 : -9, 0, 6).at(0, from + (to - from) * t, 0), material, limbName, frame)
  }
}

export function goblin(): Piece[] {
  const body = new Piece(0.0085, true)
  naked(body, GREEN)
  loincloth(body, RAG)
  belt(body, leather)
  body.put(skull(0.1).at(0, 0.612, 0.195), bone, 'hips')
  // An open vest that never closed on that belly, a strap, and half of a pot as armour.
  const chest = flesh([egg(0.175, 0.165, 0.16).at(0, 0.71, 0.045), egg(0.185, 0.14, 0.135).at(0, 0.94, -0.005), egg(0.15, 0.09, 0.08).at(0, 1.05, -0.07), limb([0.1, 1.04, -0.01], [-0.1, 1.04, -0.01], 0.08, 0.08)], 0.07)
  const vest = chest.grow(0.016).cut(egg(0.105, 0.4, 0.2).at(0, 0.8, 0.2), 0.012).cut(egg(0.1, 0.1, 0.1).at(0, 1.16, 0.06), 0.012)
    .keep(new Solid((x, y) => 0.73 + 0.02 * Math.abs(Math.sin(x * 40)) - y, 9), 0.008).keep(box(0.215, 1, 1).at(0, 0.8, 0), 0.01)
  body.put(vest, cloth({ colors: RAG }), ['spine', 'chest'])
  body.put(chest.grow(0.026).keep(box(0.03, 0.6, 0.5, 0.01).turn(0, 0, 38).at(0.0, 0.86, 0), 0.008), darkLeather, ['spine', 'chest'])
  body.put(flesh(Array.from({ length: 9 }, (_, i) => {
    const a = (i / 9) * Math.PI * 2
    return egg(0.068, 0.045, 0.058).at(Math.sin(a) * 0.125, 1.09 - Math.cos(a) * 0.02, Math.cos(a) * 0.11 - 0.005)
  }), 0.03), fur, ['chest', 'neck'])
  const cap = move(0.225, 1.105, -0.005).multiply(spin(0, 0, -24))
  body.put(egg(0.14, 0.115, 0.145).hollow(0.03).between(-0.012, 0.3, 0.012), iron, ['shoulder.L', 'arm.L'], cap)
  body.put(ring(0.142, 0.017).at(0, -0.008, 0), leather, ['shoulder.L', 'arm.L'], cap)
  for (const [x, y, z, lean, tilt] of [[0.1, 0.05, -0.005, 0, -62], [0.055, 0.07, 0.085, 45, -32], [0.055, 0.07, -0.085, -45, -32]] as const) {
    body.put(cone(0, 0.09, 0.03, 0.003).turn(lean, 0, tilt).at(x, y, z), bone, ['shoulder.L', 'arm.L'], cap)
  }
  wraps(body, 'forearm.L', 0.09, 0.2, 0.062, 0.056, 4, leather)
  wraps(body, 'forearm.R', 0.06, 0.2, 0.063, 0.055, 5, darkLeather)
  wraps(body, 'calf.L', 0.07, 0.17, 0.066, 0.054, 3, darkLeather)
  wraps(body, 'calf.R', 0.07, 0.17, 0.066, 0.054, 3, darkLeather)

  // A helmet that was a pot, a little crooked. One of its horns had a bad day.
  const head = onHead(body)
  const pot = move(0, 1.49, -0.004).multiply(spin(-6, 0, 5))
  head.put(egg(0.2, 0.155, 0.188).cut(egg(0.06, 0.05, 0.05).at(0.1, 0.15, 0.1), 0.03).keep(new Solid((_, y) => -y, 9), 0.01), iron, 'head', pot)
  head.put(cone(-0.022, 0.026, 0.204, 0.201, 0.192, 0.189).grow(0.006), leather, 'head', pot)
  head.put(egg(0.024, 0.16, 0.2).keep(new Solid((_, y) => -y, 9), 0.01), cloth({ colors: RAG }), 'head', pot)
  for (let i = 0; i < 8; i++) {
    const a = ((i + 0.5) / 8) * Math.PI * 2
    head.put(ball(0.0155).at(Math.sin(a) * 0.206, 0.002, Math.cos(a) * 0.194), iron, 'head', pot)
  }
  head.put(trail([[0.15, 0.07, 0, 0.05], [0.25, 0.11, 0.01, 0.041], [0.32, 0.2, 0.035, 0.028], [0.325, 0.32, 0.075, 0.004]], 0.012), bone, 'head', pot)
  head.put(trail([[-0.15, 0.07, 0, 0.05], [-0.24, 0.105, 0.01, 0.043], [-0.285, 0.15, 0.02, 0.036]], 0.012).cut(box(0.1, 0.05, 0.1).turn(20, 0, 50).at(-0.325, 0.19, 0.02), 0.004), bone, 'head', pot)

  // A club with more nails than wood.
  const club = new Solid((x, y, z) => (Math.hypot(x, z) - (0.026 + 0.075 * step(0.02, 0.56, y) - 0.02 * step(0.56, 0.68, y) + 0.004 * Math.sin(Math.atan2(x, z) * 5 + y * 9))) * 0.85, 0.5, 0, 0.22, 0).between(-0.22, 0.67, 0.04)
  body.put(club, wood, HAND, held)
  for (const y of [0.3, 0.56]) body.put(cone(y - 0.022, y + 0.022, 0.072 + (y - 0.3) * 0.12, 0.08 + (y - 0.3) * 0.12).grow(0.006), iron, HAND, held)
  for (let i = 0; i < 9; i++) {
    const angle = i * 137.5
    const y = 0.35 + (i % 5) * 0.07
    body.put(cone(0, 0.095, 0.021, 0.002).turn(90, 0, 0).at(0, y, 0.075), i % 3 ? iron : bone, HAND, held.clone().multiply(spin(0, angle, 0)))
  }
  body.put(ring(0.031, 0.013).at(0, -0.2, 0), leather, HAND, held)
  return [body]
}

/** A hood, open on the face and with holes for the ears. */
function hood(body: Piece, colors: Tones): void {
  const material = cloth({ colors })
  const shell = flesh([egg(0.236, 0.232, 0.232).at(0, 1.435, -0.004), ...links([[0, 1.53, -0.09, 0.13], [0, 1.6, -0.22, 0.07], [0.01, 1.53, -0.33, 0.035], [0.015, 1.45, -0.37, 0.014]])], 0.05)
    .cut(egg(0.214, 0.21, 0.212).at(0, 1.42, 0.004), 0.01)
    .cut(egg(0.19, 0.205, 0.32).at(0, 1.34, 0.31), 0.02).cut(box(0.3, 0.06, 0.085, 0.03).at(0, 1.39, 0.0), 0.02)
  onHead(body).put(shell.keep(new Solid((_, y) => 1.24 - y, 9), 0.02), material, 'head')
  // The mantle on the shoulders, in two turns.
  const mantle = folds(tube(0.87, 1.13, 0.3, 0.12, 0.022, 0.25, 0.125), 0.87, 1.13, 9, 0.07)
    .bend((x, y, z) => [x, y - 0.018 * Math.abs(Math.sin(Math.atan2(x, z) * 6)), z], 0.85, 0.03)
  body.put(mantle, material, ['chest', 'neck', 'shoulder.L', 'shoulder.R', 'arm.L', 'arm.R'])
  body.put(flesh(Array.from({ length: 9 }, (_, i) => {
    const a = (i / 9) * Math.PI * 2
    return egg(0.072, 0.045, 0.055).at(Math.sin(a) * 0.13, 1.115 + (i % 2) * 0.014, Math.cos(a) * 0.125)
  }), 0.03), material, ['chest', 'neck'])
}

export function goblinArcher(): Piece[] {
  const body = new Piece(0.0085, true)
  naked(body, OLIVE)
  hood(body, SAND)
  loincloth(body, tones(0x2a1a26, 0x6e4a30, 0xc89a5c), 0.3)
  belt(body, darkLeather)
  body.put(ring(0.036, 0.013).turn(90, 0, 0).at(0, 0.61, 0.192), iron, 'hips')
  body.put(box(0.05, 0.05, 0.034, 0.016).at(0.17, 0.57, 0.08), leather, 'hips')
  body.put(trail([[0.03, 1.08, 0.15, 0.026], [0, 1.065, 0.175, 0.03], [-0.03, 1.08, 0.15, 0.026]], 0.01), bone, 'chest')
  for (const s of [1, -1]) body.put(fang([s * 0.03, 1.065, 0.173], [s * 0.052, 0.98, 0.2], 0.018), bone, 'chest')

  // The quiver, larger than its back.
  const back = move(0.045, 0.86, -0.2).multiply(spin(-6, 0, 26))
  body.put(cone(-0.24, 0.2, 0.062, 0.086, 0.054, 0.072), leather, ['chest', 'spine'], back)
  body.put(ring(0.08, 0.017).at(0, 0.195, 0), darkLeather, ['chest', 'spine'], back)
  body.put(ring(0.066, 0.014).at(0, -0.2, 0), darkLeather, ['chest', 'spine'], back)
  for (const [x, z, tall] of [[0.03, 0.02, 0.36], [-0.035, 0.01, 0.33], [0.0, -0.03, 0.39]] as const) {
    body.put(limb([x, 0.1, z], [x * 1.4, tall, z], 0.0125, 0.0125), wood, ['chest', 'spine'], back)
    for (const turn of [0, 90]) body.put(egg(0.034, 0.062, 0.0095).turn(0, turn, 0).at(x * 1.4, tall - 0.03, z), cloth({ colors: RAG }), ['chest', 'spine'], back)
  }
  wraps(body, 'forearm.R', 0.05, 0.21, 0.064, 0.055, 6, leather)
  wraps(body, 'forearm.L', 0.15, 0.2, 0.058, 0.056, 2, darkLeather)
  for (const end of ['L', 'R']) wraps(body, `calf.${end}`, 0.06, 0.18, 0.066, 0.053, 4, leather)

  // A crooked bow of wood and horn. The string is on the side of the body.
  const arc = (t: number): [number, number, number] => [0, t * 0.6, 0.075 - 0.2 * t * t + 0.14 * t ** 4 - (Math.abs(t) > 0.8 ? (Math.abs(t) - 0.8) * -0.35 : 0)]
  const arcs = Array.from({ length: 13 }, (_, i): [number, number, number, number] => {
    const t = (i - 6) / 6
    return [...arc(t), 0.03 - 0.0165 * Math.abs(t)]
  })
  body.put(trail(arcs, 0.01).at(0, 0, -0.075), wood, HAND, held.clone().multiply(spin(0, 180, 0)))
  const bow = held.clone().multiply(spin(0, 180, 0)).multiply(move(0, 0, -0.075))
  for (const s of [1, -1]) {
    const [, y, z] = arc(s)
    body.put(trail([[0, y * 0.9, arc(s * 0.9)[2], 0.02], [0, y * 1.04, z + 0.03, 0.014], [0, y * 1.1, z + 0.085, 0.003]], 0.01), bone, HAND, bow)
    body.put(ring(0.027, 0.01).at(0, s * 0.3, arc(s * 0.5)[2]), leather, HAND, bow)
  }
  body.put(limb([0, -0.585, arc(-0.97)[2]], [0, 0.585, arc(0.97)[2]], 0.0075, 0.0075), hide(TOOTH), HAND, bow)
  return [body]
}

export function goblinShaman(): Piece[] {
  const body = new Piece(0.0085, true)
  naked(body, TEAL)
  const robe = cloth({ colors: ROBE, border: (_, y) => y - 0.2, trim: 0.03 })
  body.put(folds(tube(0.2, 0.635, 0.3, 0.19, 0.022, 0.265, 0.166), 0.2, 0.66, 9, 0.09), robe, ['hips', 'thigh.L', 'thigh.R', 'tabard.1', 'tabard.2'])
  belt(body, leather)
  for (const [x, z, s] of [[0.0, 0.2, 0.082], [0.11, 0.165, 0.062], [-0.11, 0.165, 0.062]] as const) body.put(skull(s).turn(0, x * 300, 0).at(x, 0.6, z), bone, 'hips')
  // Feathers on the shoulders, as if it were larger than it is.
  for (const side of [1, -1] as const) {
    const end = endOf(side)
    for (let i = 0; i < 7; i++) {
      const colors = [ROBE, RAG, TEAL][i % 3]!
      const at = mirrored(side, move(0.14 + 0.03 * Math.sin(i), 1.13, 0.1 - i * 0.036).multiply(spin(0, 60 - i * 22, 0)).multiply(spin(118, 0, 0)))
      body.put(feather(0.042, 0.21, 0.0095), cloth({ colors }), ['chest', `shoulder.${end}`, `arm.${end}`], at)
    }
    wraps(body, `forearm.${end}`, 0.1, 0.2, 0.062, 0.056, 3, cloth({ colors: ROBE }))
  }
  // A necklace of teeth.
  for (let i = 0; i < 9; i++) {
    const a = ((i - 4) / 4) * 1.25
    const [x, z] = [Math.sin(a) * 0.155, 0.02 + Math.cos(a) * 0.13]
    body.put(fang([x, 1.075 - Math.cos(a) * 0.05, z], [x * 1.06, 0.99 - Math.cos(a) * 0.07, z * 1.12], 0.0185), bone, 'chest')
  }
  body.put(ring(0.142, 0.014).turn(18, 0, 0).at(0, 1.068, 0.012), leather, 'chest')

  // The skull of something larger as a hat, with horns and a crest of feathers.
  const hat = move(0, 1.545, 0.03).multiply(spin(-10, 0, 0))
  const head = onHead(body)
  head.put(egg(0.205, 0.13, 0.2).add(box(0.09, 0.045, 0.13, 0.03).at(0, -0.02, 0.17), 0.06).cut(egg(0.19, 0.12, 0.185).at(0, -0.045, -0.01), 0.01)
    .cut(egg(0.05, 0.036, 0.06).at(0.088, 0.02, 0.18), 0.012).cut(egg(0.05, 0.036, 0.06).at(-0.088, 0.02, 0.18), 0.012).between(-0.05, 0.3, 0.012), bone, 'head', hat)
  for (const s of [1, -1] as const) {
    const M = mirrored(s, hat)
    head.put(egg(0.024, 0.018, 0.02).at(0.084, 0.015, 0.15), ember(ARCANE), 'head', M)
    head.put(trail([[0.15, 0.05, 0.0, 0.046], [0.25, 0.09, 0.0, 0.037], [0.32, 0.18, 0.02, 0.025], [0.32, 0.29, 0.05, 0.004]], 0.012), horn(({ y }) => mixed(NAIL, HORN, step(0.05, 0.25, y)), 40), 'head', M)
    for (const x of [0.03, 0.07]) head.put(fang([x, -0.045, 0.28 - x * 0.4], [x, -0.1, 0.285 - x * 0.4], 0.0145), horn(TOOTH, 0), 'head', M)
  }
  for (let i = 0; i < 5; i++) {
    const colors = [RAG, SAND, ROBE][i % 3]!
    head.put(feather(0.048, 0.3 - Math.abs(i - 2) * 0.03, 0.011), cloth({ colors }), 'head', hat.clone().multiply(move((i - 2) * 0.045, 0.09, -0.08)).multiply(spin(-28 - (i % 2) * 8, 0, -(i - 2) * 17)))
  }

  // The staff: a twisted branch that holds a violet stone.
  const branch = Array.from({ length: 12 }, (_, i): [number, number, number, number] => {
    const y = -0.72 + i * 0.13
    return [Math.sin(i * 1.7) * 0.014, y, Math.cos(i * 1.3) * 0.014, 0.022 + 0.004 * Math.sin(i * 2.3)]
  })
  body.put(trail(branch, 0.015), wood, HAND, held)
  const top = held.clone().multiply(move(0, 0.8, 0))
  for (let i = 0; i < 3; i++) {
    body.put(trail([[0, -0.12, 0, 0.024], [0, -0.02, 0.085, 0.022], [0, 0.1, 0.11, 0.017], [0, 0.2, 0.05, 0.004]], 0.012), wood, HAND, top.clone().multiply(spin(0, i * 120, 0)))
  }
  body.put(gem(0.068, 0.12), crystal(ARCANE), HAND, top.clone().multiply(move(0, 0.05, 0)))
  body.put(skull(0.115).turn(0, 0, 8), bone, HAND, held.clone().multiply(move(0, 0.56, 0.035)))
  for (let i = 0; i < 3; i++) {
    body.put(feather(0.026, 0.17, 0.0085), cloth({ colors: i % 2 ? RAG : ROBE }), HAND, held.clone().multiply(move(0, 0.5, -0.02)).multiply(spin(0, i * 50 - 50, 0)).multiply(spin(-158, 0, 0)))
  }
  body.put(rock(0.03, 0.03, 0.03, 5).at(0, -0.74, 0), iron, HAND, held)
  return [body]
}
