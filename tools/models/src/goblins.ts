import { Vector3 } from 'three'
import { flesh, larger, links, mirrored, paw } from './anatomy.ts'
import { BOW_CLIPS, CLUB_CLIPS, goblinRig, STAFF_CLIPS } from './goblin-clips.ts'
import { hide, HORN, horn, mixed } from './hides.ts'
import { Human, type Build, type Triple } from './human.ts'
import { ARCANE, blend, cloth, crystal, darkLeather, ember, iron, leather, shadow, step, tones, wood, type Tones } from './materials.ts'
import { endOf, feather, fist, folds, gem, move, sheet, spin, tube, type Side } from './parts.ts'
import { Piece, type Material, type Place } from './sculpture.ts'
import { along, ball, box, cone, egg, limb, ring, Solid, trail } from './solid.ts'

/**
 * The goblins of the camps: a head too big, ears bigger still, and a smile that
 * nobody wants to see from near. Sculpted as tall as a character, then made smaller.
 */

/** The head is sculpted on a neck, then it grows and sinks between the shoulders. */
const [NECK, SUNK, GROWN] = [[0, 1.2, 0], [0, 1.12, 0.045], 1.4] as const
const onHead = (body: Piece) => larger(body, GROWN, NECK, SUNK)
/** Hands too big, and what they hold with them. */
const inHand = (body: Piece, side: Side) => {
  const at = human.rest(`hand.${endOf(side)}`).toArray() as [number, number, number]
  return larger(body, 1.3, at, at) as Piece
}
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

const GREEN = tones(0x2c6a4c, 0x6cb432, 0xcdf068)
const OLIVE = tones(0x60582c, 0xa8a43c, 0xece070)
const TEAL = tones(0x24606c, 0x3ea884, 0xa4f0b0)
const PINK = tones(0x944058, 0xdc8064, 0xffc4a0)
const NAIL = tones(0x745460, 0xb8a080, 0xf8e8bc)
const RAG = tones(0x681e48, 0xc44028, 0xfc9050)
const SAND = tones(0x7c4848, 0xd09840, 0xfcd884)
const ROBE = tones(0x40207c, 0x8444d0, 0xd09cff)
const TUFT = tones(0x7c5058, 0xc49468, 0xfce4b8)
const TOOTH = tones(0xa08070, 0xf0e0b0, 0xfffbe0)

/** The skin: lighter on the belly and on the face, warm on nose, knuckles and ears. */
const flushed = (skin: Tones): Material => hide(({ up, z }: Place) => mixed(skin, [skin[0], blend(skin[1], skin[2], 0.35), skin[2]], step(0.05, 0.2, z) * (1 - Math.abs(up)) * 0.6), 0.58)

/** Eyes painted on two balls of the skin: a dark line around, an angry lid above, a tall pupil. */
const LIGHT = ember(tones(0xc05a00, 0xffb010, 0xffe870))
const withEyes = (skin: Material): Material => ({
  ...skin,
  paint(place) {
    // The head has grown, and its measures too.
    const [x, y] = [Math.abs(place.x) / GROWN - 0.084, place.y / GROWN - 1.424]
    const out = Math.max(Math.hypot(x / 0.047, y / 0.041), 1 + (y - 0.022 - x * 0.45) / 0.041)
    if (place.z < 0.1 || out > 1.2) return skin.paint(place)
    return (out > 1 || Math.hypot((x + 0.008) / 0.014, y / 0.027) < 1 ? shadow : LIGHT).paint(place)
  },
})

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
      limb([side * 0.1, 1.04, -0.01], shoulder!, 0.08, 0.082), limb(shoulder!, elbow!, 0.07, 0.055),
      limb(elbow!, wrist!, 0.06, 0.066), egg(0.07, 0.1, 0.07).place(human.frame(`forearm.${end}`)).at(0, 0, 0),
    ], 0.035), skin, ['chest', `shoulder.${end}`, `arm.${end}`, `forearm.${end}`, `hand.${end}`])
    fist(inHand(body, side), human, side, { skin })
    body.put(flesh([
      limb([side * 0.09, 0.56, 0], knee!, 0.098, 0.066), limb(knee!, ankle!, 0.066, 0.064), egg(0.052, 0.085, 0.055).at(knee![0], 0.23, -0.03), ball(0.05).at(knee![0], knee![1], 0.04),
      limb(hip!, knee!, 0.09, 0.066),
    ], 0.035), skin, ['hips', `thigh.${end}`, `calf.${end}`, `foot.${end}`])
    paw(body, [`foot.${end}`, `toes.${end}`], mirrored(side, move(0.145, 0, 0.055).multiply(spin(0, 10, 0))), { hide: skin, claw: horn(NAIL), size: 0.122, toes: 3, sharp: 0.45 })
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
  const eyes = [1, -1].map((s) => egg(0.06, 0.054, 0.05).at(s * 0.084, 1.424, 0.146))
  head.put(flesh([flesh(face, 0.045).cut(grin, 0.012), ...eyes], 0.012), withEyes(skin), ['head', 'neck'])
  head.put(egg(0.13, 0.055, 0.105).at(0, 1.312, 0.082), shadow, 'head')
  head.put(flesh(links([[0, 1.452, 0.16, 0.034], [0, 1.41, 0.255, 0.037], [0, 1.358, 0.318, 0.034], [0, 1.31, 0.333, 0.02]]).concat([egg(0.03, 0.022, 0.034).at(0.034, 1.395, 0.236), egg(0.03, 0.022, 0.034).at(-0.034, 1.395, 0.236)]), 0.02), warm, 'head')
  for (const side of [1, -1] as const) {
    const M = mirrored(side)
    const tooth = horn(TOOTH)
    // Two large fangs from below, and two teeth above.
    head.put(limb([0.074, 1.285, 0.176], [0.084, 1.358, 0.2], 0.025, 0.008), tooth, 'head', M)
    head.put(limb([0.026, 1.33, 0.192], [0.028, 1.292, 0.2], 0.024, 0.014), tooth, 'head', M)
    const ear = `ear.${endOf(side)}`
    const frame = along(...(EAR.map((at) => new Vector3(...at)) as [Vector3, Vector3]))
    const leaf = (wide: number, long: number, thick: number) => new Solid((x, y, z) => {
      const t = Math.max(0, Math.min(1, y / long))
      const half = wide * Math.min(1, 0.5 + t * 2.6) * (1 - t ** 1.7)
      const cup = z + x * x * 3.2 - t * t * 0.05
      return Math.max(Math.hypot(Math.max(0, Math.abs(x) - half + thick) * 0.75, cup * 0.85) - thick * (1 - t * 0.5), -y - 0.03)
    }, long * 0.6 + wide, 0, long / 2, 0)
    head.put(leaf(0.115, 0.42, 0.024), hide(tone), ['head', ear], mirrored(side, frame))
    head.put(leaf(0.074, 0.33, 0.014).at(0, 0.02, 0.018), hide(PINK), ['head', ear], mirrored(side, frame))
  }
}

/** The back and the front of a loincloth, with three large points. */
function loincloth(body: Piece, colors: Tones, low = 0.27): void {
  const hem = (x: number) => 0.045 * Math.abs(Math.sin(x * 21)) + Math.abs(x) * 0.12
  const front = sheet(low, 0.6, 0.017, (x, y) => 0.168 + (0.6 - y) * 0.13 - x * x * 1.6, (y) => 0.11 + (0.6 - y) * 0.08, hem, 0.2)
  const back = sheet(low - 0.03, 0.635, 0.017, (x, y) => -0.142 - (0.6 - y) * 0.16 + x * x * 1.6, (y) => 0.13 + (0.6 - y) * 0.1, hem, -0.18)
  body.put(front, cloth({ colors, border: (x, y) => y - low - hem(x), trim: 0.0 }), ['hips', 'tabard.1', 'tabard.2'])
  body.put(back, cloth({ colors, border: (x, y) => y - low - hem(x), trim: 0.0 }), ['hips', 'thigh.L', 'thigh.R'])
}

function belt(body: Piece, material: Material): void {
  body.put(cone(0.572, 0.65, 0.184, 0.192, 0.178, 0.192).grow(0.012).turn(4, 0, 3).at(0, 0, 0.004), material, 'hips')
}

/** The frame of what the fist holds: y goes up along the stick, away from the hand. */
const held = human.frame('hand.R').multiply(move(0, 0.115, 0)).multiply(spin(90, 0, 0))
const HAND = 'hand.R'
const bone = horn()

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
    body.put(ring(r0 + (r1 - r0) * t, 0.025).turn(i % 2 ? 7 : -6, 0, 5).at(0, from + (to - from) * t, 0), material, limbName, frame)
  }
}

export function goblin(): Piece[] {
  const body = new Piece(0.0085, true)
  naked(body, GREEN)
  loincloth(body, RAG)
  belt(body, leather)
  body.put(skull(0.14).at(0, 0.62, 0.2), bone, 'hips')
  // An open vest that never closed on that belly, a strap, and half of a pot as armour.
  const chest = flesh([egg(0.175, 0.165, 0.16).at(0, 0.71, 0.045), egg(0.185, 0.14, 0.135).at(0, 0.94, -0.005), egg(0.15, 0.09, 0.08).at(0, 1.05, -0.07), limb([0.1, 1.04, -0.01], [-0.1, 1.04, -0.01], 0.08, 0.08)], 0.07)
  const vest = chest.grow(0.016).cut(egg(0.105, 0.4, 0.2).at(0, 0.8, 0.2), 0.012).cut(egg(0.1, 0.1, 0.1).at(0, 1.16, 0.06), 0.012)
    .keep(new Solid((x, y) => 0.73 + 0.035 * Math.abs(Math.sin(x * 19)) - y, 9), 0.008).keep(box(0.215, 1, 1).at(0, 0.8, 0), 0.01)
  body.put(vest, cloth({ colors: RAG }), ['spine', 'chest'])
  body.put(chest.grow(0.034).keep(box(0.042, 0.6, 0.5, 0.01).turn(0, 0, 38).at(0.0, 0.86, 0), 0.012), darkLeather, ['spine', 'chest'])
  body.put(flesh(Array.from({ length: 6 }, (_, i) => {
    const a = (i / 6) * Math.PI * 2
    return egg(0.095, 0.058, 0.08).at(Math.sin(a) * 0.125, 1.085 - Math.cos(a) * 0.02, Math.cos(a) * 0.11 - 0.005)
  }), 0.02), hide(TUFT, 0.85), ['chest', 'neck'])
  const cap = move(0.25, 1.09, -0.005).multiply(spin(0, 0, -26))
  body.put(egg(0.17, 0.145, 0.175).hollow(0.04).between(-0.012, 0.3, 0.016), iron, ['shoulder.L', 'arm.L'], cap)
  body.put(ring(0.17, 0.027).at(0, -0.008, 0), leather, ['shoulder.L', 'arm.L'], cap)
  body.put(limb([0.11, 0.06, 0], [0.21, 0.17, 0], 0.052, 0.012), bone, ['shoulder.L', 'arm.L'], cap)
  wraps(body, 'forearm.L', 0.1, 0.16, 0.064, 0.064, 2, leather)
  wraps(body, 'forearm.R', 0.1, 0.16, 0.064, 0.064, 2, darkLeather)
  wraps(body, 'calf.L', 0.12, 0.12, 0.066, 0.066, 1, darkLeather)
  wraps(body, 'calf.R', 0.12, 0.12, 0.066, 0.066, 1, darkLeather)

  // A helmet that was a pot, a little crooked. One of its horns had a bad day.
  const head = onHead(body)
  const pot = move(0, 1.505, 0).multiply(spin(-6, 0, 5))
  head.put(egg(0.2, 0.155, 0.188).cut(egg(0.06, 0.05, 0.05).at(0.1, 0.15, 0.1), 0.03).keep(new Solid((_, y) => -y, 9), 0.01), iron, 'head', pot)
  head.put(cone(-0.03, 0.03, 0.212, 0.206, 0.208, 0.198).grow(0.016), leather, 'head', pot)
  head.put(trail([[0.15, 0.06, 0, 0.062], [0.25, 0.1, 0.01, 0.054], [0.32, 0.19, 0.035, 0.038], [0.325, 0.3, 0.07, 0.009]], 0.018), bone, 'head', pot)
  head.put(trail([[-0.15, 0.06, 0, 0.062], [-0.24, 0.095, 0.01, 0.055], [-0.285, 0.14, 0.02, 0.048]], 0.018).cut(box(0.1, 0.05, 0.1).turn(20, 0, 50).at(-0.325, 0.18, 0.02), 0.006), bone, 'head', pot)

  // A club like the leg of a table, with a few large nails.
  const arm = inHand(body, -1)
  const club = new Solid((x, y, z) => (Math.hypot(x, z) - (0.028 + 0.095 * step(0.04, 0.42, y) - 0.02 * step(0.44, 0.56, y))) * 0.8, 0.45, 0, 0.17, 0).between(-0.18, 0.54, 0.05)
  arm.put(club, wood, HAND, held)
  arm.put(cone(0.22, 0.29, 0.088, 0.108).grow(0.012), iron, HAND, held)
  for (let i = 0; i < 5; i++) {
    arm.put(limb([0, 0, 0.09], [0, 0.01, 0.185], 0.036, 0.008), bone, HAND, held.clone().multiply(move(0, i % 2 ? 0.46 : 0.37, 0)).multiply(spin(0, i * 144, 0)))
  }
  arm.put(ball(0.045).at(0, -0.18, 0), leather, HAND, held)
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
  const mantle = folds(tube(0.87, 1.13, 0.31, 0.12, 0.034, 0.26, 0.125), 0.87, 1.13, 5, 0.06)
    .bend((x, y, z) => [x, y - 0.035 * Math.abs(Math.sin(Math.atan2(x, z) * 3)), z], 0.85, 0.04)
  body.put(mantle, material, ['chest', 'neck', 'shoulder.L', 'shoulder.R', 'arm.L', 'arm.R'])
  body.put(ring(0.15, 0.058).turn(6, 0, 0).at(0, 1.1, 0), material, ['chest', 'neck'])
}

export function goblinArcher(): Piece[] {
  const body = new Piece(0.0085, true)
  naked(body, OLIVE)
  hood(body, SAND)
  loincloth(body, tones(0x5c3444, 0x986840, 0xdcb070), 0.3)
  belt(body, darkLeather)
  body.put(ring(0.046, 0.02).turn(90, 0, 0).at(0, 0.61, 0.2), iron, 'hips')
  body.put(box(0.07, 0.07, 0.05, 0.03).at(0.18, 0.56, 0.08), leather, 'hips')
  body.put(limb([0, 1.05, 0.19], [0, 0.95, 0.235], 0.036, 0.01), bone, 'chest')

  // The quiver, larger than its back.
  const back = move(0.045, 0.86, -0.2).multiply(spin(-6, 0, 26))
  body.put(cone(-0.24, 0.2, 0.075, 0.105, 0.065, 0.085), leather, ['chest', 'spine'], back)
  body.put(ring(0.094, 0.028).at(0, 0.19, 0), darkLeather, ['chest', 'spine'], back)
  for (const [x, z, tall] of [[0.045, 0.01, 0.35], [-0.045, -0.01, 0.38]] as const) {
    body.put(limb([x, 0.1, z], [x * 1.4, tall, z], 0.018, 0.018), wood, ['chest', 'spine'], back)
    for (const turn of [0, 90]) body.put(egg(0.048, 0.078, 0.015).turn(0, turn, 0).at(x * 1.4, tall - 0.03, z), cloth({ colors: RAG }), ['chest', 'spine'], back)
  }
  wraps(body, 'forearm.R', 0.08, 0.17, 0.064, 0.064, 3, leather)
  wraps(body, 'forearm.L', 0.14, 0.14, 0.064, 0.064, 1, darkLeather)
  for (const end of ['L', 'R']) wraps(body, `calf.${end}`, 0.1, 0.15, 0.066, 0.066, 2, leather)

  // A crooked bow of wood and horn. The string is on the side of the body.
  const arc = (t: number): [number, number, number] => [0, t * 0.47, 0.075 - 0.2 * t * t + 0.14 * t ** 4 - (Math.abs(t) > 0.8 ? (Math.abs(t) - 0.8) * -0.35 : 0)]
  const arcs = Array.from({ length: 13 }, (_, i): [number, number, number, number] => {
    const t = (i - 6) / 6
    return [...arc(t), 0.036 - 0.01 * Math.abs(t)]
  })
  const arm = inHand(body, -1)
  arm.put(trail(arcs, 0.01).at(0, 0, -0.075), wood, HAND, held.clone().multiply(spin(0, 180, 0)))
  const bow = held.clone().multiply(spin(0, 180, 0)).multiply(move(0, 0, -0.075))
  for (const s of [1, -1]) {
    const [, y, z] = arc(s)
    arm.put(trail([[0, y * 0.88, arc(s * 0.88)[2], 0.034], [0, y * 1.03, z + 0.03, 0.027], [0, y * 1.09, z + 0.1, 0.008]], 0.014), bone, HAND, bow)
  }
  arm.put(limb([0, -0.455, arc(-0.97)[2]], [0, 0.455, arc(0.97)[2]], 0.009, 0.009), hide(TOOTH), HAND, bow)
  return [body]
}

export function goblinShaman(): Piece[] {
  const body = new Piece(0.0085, true)
  naked(body, TEAL)
  const robe = cloth({ colors: ROBE, border: (_, y) => y - 0.2, trim: 0.045 })
  body.put(folds(tube(0.2, 0.635, 0.34, 0.2, 0.034, 0.33, 0.185), 0.2, 0.66, 5, 0.07), robe, ['hips', 'thigh.L', 'thigh.R'])
  belt(body, leather)
  body.put(skull(0.13).at(0, 0.61, 0.2), bone, 'hips')
  // Feathers on the shoulders, as if it were larger than it is.
  for (const side of [1, -1] as const) {
    const end = endOf(side)
    for (let i = 0; i < 4; i++) {
      const colors = i % 2 ? RAG : ROBE
      const at = mirrored(side, move(0.12, 1.155, 0.07 - i * 0.05).multiply(spin(0, 90 + (i - 1.5) * 34, 0)).multiply(spin(104, 0, 0)))
      body.put(feather(0.072, 0.26, 0.019), cloth({ colors }), ['chest', `shoulder.${end}`, `arm.${end}`], at)
    }
    wraps(body, `forearm.${end}`, 0.1, 0.16, 0.064, 0.064, 2, cloth({ colors: ROBE }))
  }
  // A necklace with three teeth.
  for (const a of [-0.75, 0, 0.75]) {
    const [x, z] = [Math.sin(a) * 0.155, 0.02 + Math.cos(a) * 0.14]
    body.put(limb([x, 1.06 - Math.cos(a) * 0.05, z], [x * 1.06, 0.96 - Math.cos(a) * 0.07, z * 1.15], 0.033, 0.009), bone, 'chest')
  }
  body.put(ring(0.142, 0.026).turn(18, 0, 0).at(0, 1.068, 0.012), leather, 'chest')

  // The skull of something larger as a hat, with horns and a crest of feathers.
  const hat = move(0, 1.545, 0.03).multiply(spin(-10, 0, 0))
  const head = onHead(body)
  head.put(egg(0.205, 0.13, 0.2).add(box(0.09, 0.045, 0.13, 0.03).at(0, -0.02, 0.17), 0.06).cut(egg(0.19, 0.12, 0.185).at(0, -0.045, -0.01), 0.01)
    .cut(egg(0.05, 0.036, 0.06).at(0.088, 0.02, 0.18), 0.012).cut(egg(0.05, 0.036, 0.06).at(-0.088, 0.02, 0.18), 0.012).between(-0.05, 0.3, 0.012), bone, 'head', hat)
  for (const s of [1, -1] as const) {
    const M = mirrored(s, hat)
    head.put(egg(0.03, 0.023, 0.022).at(0.084, 0.015, 0.152), ember(ARCANE), 'head', M)
    head.put(trail([[0.15, 0.04, 0.0, 0.058], [0.25, 0.08, 0.0, 0.05], [0.32, 0.17, 0.02, 0.036], [0.32, 0.27, 0.045, 0.009]], 0.018), horn(({ y }) => mixed(NAIL, HORN, step(0.08, 0.16, y))), 'head', M)
    head.put(limb([0.048, -0.04, 0.265], [0.05, -0.1, 0.272], 0.024, 0.01), horn(TOOTH), 'head', M)
  }
  for (const i of [-1, 0, 1]) {
    head.put(feather(0.075, 0.32 - Math.abs(i) * 0.05, 0.02), cloth({ colors: i ? RAG : ROBE }), 'head', hat.clone().multiply(move(i * 0.07, 0.08, -0.08)).multiply(spin(-28, 0, -i * 28)))
  }

  // The staff: a twisted branch that holds a violet stone.
  const arm = inHand(body, -1)
  const branch = Array.from({ length: 7 }, (_, i): [number, number, number, number] =>
    [Math.sin(i * 1.7) * 0.014, -0.56 + i * 0.18, Math.cos(i * 1.3) * 0.014, 0.028 + (i > 4 ? 0.006 : 0)])
  arm.put(trail(branch, 0.02), wood, HAND, held)
  const top = held.clone().multiply(move(0, 0.6, 0))
  for (let i = 0; i < 3; i++) {
    arm.put(trail([[0, -0.12, 0, 0.034], [0, -0.02, 0.095, 0.034], [0, 0.1, 0.12, 0.027], [0, 0.2, 0.06, 0.009]], 0.018), wood, HAND, top.clone().multiply(spin(0, i * 120, 0)))
  }
  arm.put(gem(0.09, 0.145), crystal(ARCANE), HAND, top.clone().multiply(move(0, 0.06, 0)))
  arm.put(feather(0.045, 0.19, 0.016), cloth({ colors: RAG }), HAND, held.clone().multiply(move(0, 0.42, -0.03)).multiply(spin(-158, 0, 0)))
  return [body]
}
