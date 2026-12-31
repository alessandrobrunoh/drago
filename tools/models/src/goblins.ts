import { Matrix4, type BufferGeometry, type Vector3 } from 'three'
import { BOW_CLIPS, CLUB_CLIPS, goblinRig, STAFF_CLIPS } from './goblin-clips.ts'
import { GOLD, IVORY, LEATHER, LIGHTS, NIGHT, STEEL } from './heroes.ts'
import { Human, type Build, type Triple } from './human.ts'
import type { Rig } from './rig.ts'
import { ball, flat, gem, glow, lathe, plate, put, ring, spike, Toy, trail, type Dye, type Knot, type Place } from './toy.ts'

/**
 * The goblins of the camps: a head with a body under it. From above each is known
 * by what is on its head and by its weapon: a knot of hair and a club, a pointed
 * hood and a bow, a skull with horns and a crooked staff.
 */

const EAR: readonly [Triple, Triple] = [[0.224, 1.414, 0.045], [0.784, 1.54, -0.123]]
const BUILD: Build = {
  shoulders: 0.2, thighs: 0.1, low: 0.2,
  more: [1, -1].map((side) => {
    const [from, to] = EAR.map(([x, y, z]) => [x * side, y, z]) as [Triple, Triple]
    return [side === 1 ? 'ear.L' : 'ear.R', 'head', from, to] as const
  }),
}
const human = new Human(BUILD)

/** What a closed hand holds stands along y, as the weapons of the characters. */
const HELD = human.skeleton().bones.get('weapon')!.matrixWorld.clone().multiply(put([0, 0, 0], [0, 0, 0], 1.2))

/** Around the chin, so that the neck stays where it is. */
const HUGE = put([0, 1.18 * -0.17, 0], [0, 0, 0], 1.17)

const WOOD =flat(0x9a5c38)
const EYE = glow(0xffe14a)
const RED = flat(0xd8433f)
const PINK = flat(0xf08a7a)

const shade = ({ y }: Vector3): number => {
  const t = Math.max(0, Math.min(1, y / 1.2))
  return 0.74 + 0.32 * t * t * (3 - 2 * t)
}

/** The body that the three have in common. */
class Goblin extends Toy {
  /** `under` is the colour of belly and legs: with a robe, the skin would come out of it. */
  constructor(rig: Rig, skin: Dye, dark: Dye, cloth: Dye, under = skin) {
    // The file makes everything smaller, also the line.
    super({ rig, line: 0.018, shade })
    const at = (name: string) => human.rest(`${name}.L`)
    const knot = ({ x, y, z }: Vector3, r: number): Knot => [x, y, z, r]
    this.put(lathe([[0.1, 0.5], [0.2, 0.58], [0.225, 0.72], [0.18, 0.92], [0.15, 1.04], [0.07, 1.14]], { sides: 10, deep: 0.92 }), under, { on: ['hips', 'spine', 'chest'] })
    this.pair(trail([knot(at('arm').lerp(at('forearm'), -0.25), 0.055), knot(at('arm'), 0.07), knot(at('forearm'), 0.06), knot(at('hand'), 0.065)], { sides: 6 }), skin, { on: ['shoulder.L', 'arm.L', 'forearm.L'] })
    const fist = at('hand').add(at('hand').sub(at('forearm')).setLength(0.1))
    this.pair(ball(0.098, 0.105, 0.09, 8), skin, { at: put([fist.x, fist.y, fist.z], [0, 0, 45]), on: 'hand.L' })
    this.pair(trail([[0.09, 0.6, 0, 0.09], [0.125, 0.33, 0.01, 0.07], [0.14, 0.1, -0.01, 0.065]], { sides: 6 }), under, { on: ['hips', 'thigh.L', 'calf.L'] })
    this.pair(ball(0.1, 0.066, 0.165, 8), skin, { at: put([0.15, 0.064, 0.07], [0, 10, 0]), on: ['foot.L', 'toes.L'] })
    // Rags around the hips.
    this.put(lathe([[0.25, 0.44], [0.235, 0.56], [0.215, 0.66]], { sides: 9, deep: 0.94, edge: 20 }), cloth, { on: ['hips', 'thigh.L', 'thigh.R'] })

    this.put(ball(0.335, 0.265, 0.275, 12), skin, { at: put([0, 1.42, 0.03]), on: 'head' })
    // Ears as long as the head is wide, turned up to be seen from above.
    const lobe = put([0.24, 1.43, 0.03], [-38, 12, 3], [1, 1.2, 1])
    this.pair(plate([[0, -0.09], [0.2, -0.135], [0.44, -0.02], [0.62, 0.13], [0.33, 0.14], [0.1, 0.12]], 0.075, { cut: 0.03 }), skin, { at: lobe, on: 'ear.L' })
    this.pair(plate([[0.1, -0.05], [0.22, -0.08], [0.4, 0.01], [0.48, 0.08], [0.32, 0.09], [0.14, 0.07]], 0.02, { cut: 0 }), PINK, { at: [lobe, put([0, 0, 0.034])], on: 'ear.L', isBare: true })
    // A nose that arrives before him.
    this.put(trail([[0, 1.47, 0.25, 0.055], [0, 1.42, 0.39, 0.075], [0, 1.34, 0.47, 0.03]], { sides: 7 }), dark, { on: 'head' })
    this.pair(ball(0.085, 0.07, 0.03, 8), EYE, { at: put([0.135, 1.455, 0.268], [-4, 27, 10]), on: 'head', isBare: true })
    this.pair(ball(0.022, 0.05, 0.02, 6), NIGHT, { at: put([0.118, 1.452, 0.298], [0, 24, 0]), on: 'head', isBare: true })
    this.pair(trail([[0.045, 1.495, 0.31, 0.03], [0.24, 1.585, 0.2, 0.026]], { sides: 5 }), dark, { on: 'head', isBare: true })
    // The smile, with teeth that do not fit in it.
    this.put(plate([[-0.18, 1.345], [0, 1.31], [0.18, 1.345], [0.12, 1.265], [0, 1.235], [-0.12, 1.265]], 0.05, { cut: 0 }), NIGHT, { at: put([0, 0, 0.262]), on: 'head', isBare: true })
    for (const [x, tall] of [[-0.11, 0.09], [-0.035, 0.05], [0.05, 0.055], [0.12, 0.08]] as const) {
      this.put(spike(0.024, tall, 4), IVORY, { at: put([x, 1.26, 0.284]), on: 'head', isBare: true })
    }
  }

  /** The head, and all that is on it, is larger than the skeleton says. */
  override put(shape: BufferGeometry, dye: Dye, place: Place = {}): this {
    const { at = [], on } = place
    if (typeof on !== 'string' || !/^(head|ear)/.test(on)) return super.put(shape, dye, place)
    return super.put(shape, dye, { ...place, at: [HUGE, ...(Array.isArray(at) ? at as readonly Matrix4[] : [at as Matrix4])] })
  }

  /** In the right hand. */
  hold(shape: BufferGeometry, dye: Dye, at = new Matrix4(), isBare = false): this {
    return this.put(shape, dye, { at: [HELD, at], on: 'weapon', isBare })
  }
}

/** The one that hits: a knot of red hair, one shoulder of iron, half a tree in its hand. */
export function goblin(): Toy {
  const body = new Goblin(goblinRig(BUILD, CLUB_CLIPS, { attack: 0.44, cast: 0.42 }), flat(0x7cc540), flat(0x5aa03a), LEATHER)
  body.put(trail([[0, 1.64, -0.02, 0.09], [0, 1.78, -0.05, 0.05], [0, 1.88, -0.13, 0.1], [0, 1.82, -0.3, 0.004]], { sides: 7 }), RED, { on: 'head' })
  body.put(ring(0.062, 0.026, 8, 5), GOLD, { at: put([0, 1.745, -0.045], [80, 0, 0]), on: 'head' })
  const guard = put([0.23, 1.06, 0], [0, 0, -30])
  body.put(lathe([[0.15, -0.06], [0.15, 0.01], [0.1, 0.08], [0.001, 0.1]], { sides: 8 }), STEEL, { at: guard, on: ['shoulder.L', 'arm.L'] })
  body.put(spike(0.05, 0.16, 5), IVORY, { at: [guard, put([0, 0.07, 0])], on: ['shoulder.L', 'arm.L'] })
  body.hold(trail([[0, -0.17, 0, 0.035], [0, 0.1, 0, 0.042], [0.01, 0.34, 0, 0.105], [0, 0.62, 0, 0.135], [-0.01, 0.72, 0, 0.085]], { sides: 8, edge: 35 }), WOOD)
  body.hold(lathe([[0.132, 0.4], [0.148, 0.42], [0.152, 0.5], [0.14, 0.52]], { sides: 8 }), STEEL)
  for (const [turn, y] of [[0, 0.46], [120, 0.46], [240, 0.46], [60, 0.62], [180, 0.62], [300, 0.62]] as const) {
    body.hold(spike(0.038, 0.12, 4), IVORY, put([0, y, 0], [0, turn, 0]).multiply(put([0, 0, 0.115], [90, 0, 0])), true)
  }
  return body
}

/** The one far away: a hood with a long point, arrows on its back, a bow as tall as itself. */
export function goblinArcher(): Toy {
  const hood = flat(0xe0a13c)
  const body = new Goblin(goblinRig(BUILD, BOW_CLIPS, { attack: 0.56, cast: 0.6 }), flat(0xb2c24a), flat(0x8c9a38), hood)
  // Open in front, over the eyes.
  body.put(ball(0.355, 0.24, 0.3, 10), hood, { at: put([0, 1.5, -0.045], [-14, 0, 0]), on: 'head' })
  body.put(trail([[0, 1.62, -0.1, 0.19], [0, 1.72, -0.34, 0.11], [0, 1.62, -0.56, 0.004]], { sides: 7 }), hood, { on: 'head' })
  body.put(lathe([[0.27, 1.0], [0.24, 1.1], [0.13, 1.18]], { sides: 9, edge: 20 }), hood, { on: ['chest', 'shoulder.L', 'shoulder.R'] })
  const quiver = put([-0.06, 0.92, -0.25], [-8, 0, 28])
  body.put(lathe([[0.085, -0.24], [0.115, 0.22], [0.09, 0.23]], { sides: 7 }), LEATHER, { at: quiver, on: 'chest' })
  for (const [x, z, tall] of [[-0.04, 0.02, 0.4], [0.045, 0.03, 0.44], [0, -0.045, 0.36]] as const) {
    body.put(gem(0.055, 0.1, 0.03), RED, { at: [quiver, put([x, tall, z])], on: 'chest' })
  }
  // The arrow leaves towards +x.
  for (const side of [1, -1]) {
    body.hold(trail([[0, side * 0.05, 0, 0.045], [0.02, side * 0.22, 0, 0.06], [-0.06, side * 0.42, 0, 0.05], [-0.2, side * 0.56, 0, 0.032], [-0.17, side * 0.66, 0, 0.005]], { sides: 5 }), WOOD)
  }
  body.hold(trail([[-0.19, -0.55, 0, 0.01], [-0.19, 0.55, 0, 0.01]], { sides: 3 }), IVORY, undefined, true)
  body.hold(lathe([[0.046, -0.1], [0.054, 0], [0.046, 0.1]], { sides: 6 }), RED)
  return body
}

/** The one to hit first: a robe, the skull of a ram for a hat, and a light that is not of this world. */
export function goblinShaman(): Toy {
  const robe = flat(0x7a49c9)
  const body = new Goblin(goblinRig(BUILD, STAFF_CLIPS, { attack: 0.42, cast: 0.42 }), flat(0x45b593), flat(0x2f8f7c), robe, robe)
  body.put(lathe([[0.28, 0.2], [0.275, 0.24], [0.26, 0.6], [0.255, 0.74], [0.21, 0.94], [0.13, 1.12]], { sides: 9, edge: 20 }), robe, { on: ['hips', 'spine', 'chest', 'thigh.L', 'thigh.R'] })
  // Feathers around the neck, the widest thing it wears.
  for (let i = 0; i < 7; i++) {
    const turn = 180 + (i - 3) * 42
    body.put(gem(0.085, 0.17, 0.04), i % 2 ? RED : GOLD, { at: [put([0, 1.1, -0.01], [0, turn, 0]), put([0, -0.04, 0.24], [-56, 0, 0])], on: 'chest' })
  }
  // The skull: its snout is over the eyes of who wears it.
  body.put(ball(0.27, 0.17, 0.25, 9), IVORY, { at: put([0, 1.63, -0.03]), on: 'head' })
  body.put(trail([[0, 1.66, 0.12, 0.13], [0, 1.62, 0.3, 0.095], [0, 1.58, 0.4, 0.06]], { sides: 7, wide: 1.2 }), IVORY, { on: 'head' })
  body.pair(ball(0.055, 0.03, 0.06, 6), glow(LIGHTS.arcane), { at: put([0.12, 1.735, 0.15], [30, 0, -30]), on: 'head', isBare: true })
  body.pair(trail([[0.18, 1.68, -0.05, 0.085], [0.38, 1.8, -0.1, 0.075], [0.5, 1.74, 0.06, 0.055], [0.46, 1.66, 0.2, 0.004]], { sides: 6 }), LEATHER, { on: 'head' })
  // A staff that was a root, with a stone in its claws.
  body.hold(trail([[0.02, -0.55, 0, 0.022], [-0.02, -0.3, 0, 0.034], [0.01, 0.1, 0, 0.032], [-0.02, 0.45, 0, 0.05]], { sides: 6 }), WOOD)
  for (const turn of [0, 120, 240]) {
    body.hold(trail([[0, 0.42, 0, 0.042], [0, 0.52, 0.15, 0.04], [0, 0.7, 0.17, 0.03], [0, 0.84, 0.1, 0.003]], { sides: 5 }), WOOD, put([0, 0, 0], [0, turn, 0]))
  }
  body.hold(gem(0.1, 0.17), glow(LIGHTS.arcane), put([-0.01, 0.65, 0]))
  return body
}
