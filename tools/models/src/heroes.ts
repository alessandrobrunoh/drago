import { Vector3 } from 'three'
import { characterRig } from './clips.ts'
import { HEAVY, Human, LIGHT, PALM, type Build } from './human.ts'
import type { Rig } from './rig.ts'
import {
  ball, block, flat, gem, glow, lathe, plate, put, ring, sheet, spike, team, Toy, trail, type Dye, type Knot,
} from './toy.ts'

/**
 * The four roles. From above, as tall as a finger, only three things are read: the
 * outline of the head and of the shoulders, the colour of the side, which is on
 * the largest parts, and the light of the rune.
 */

export const SKIN = flat(0xf3bd94)
export const GOLD = flat(0xf5b83d)
export const STEEL = flat(0x9aa8d2)
export const DARK_STEEL = flat(0x56618f)
export const LEATHER = flat(0x8a5038)
export const NIGHT = flat(0x2b2344)
export const IVORY = flat(0xf7ecd2)
export const WHITE = flat(0xffffff)
export const LIGHTS = { stone: 0xffc45e, fire: 0xff8a1f, holy: 0xffe066, arcane: 0xc07bff } as const

/** Darker towards the feet: the eye goes to the head and to the hands. */
export const fromAbove = ({ y }: Vector3): number => {
  const t = Math.max(0, Math.min(1, y / 1.35))
  return 0.68 + 0.36 * t * t * (3 - 2 * t)
}

/** A body on its bones, with the parts that all of them have. */
export class Body extends Toy {
  readonly human: Human

  constructor(build: Build, rig: Rig = characterRig(build), line = 0.014) {
    super({ rig, line, shade: fromAbove })
    this.human = new Human(build)
  }

  /** Points of a limb of the left side. */
  joint(name: string): Vector3 {
    return this.human.rest(`${name}.L`)
  }

  arms(sleeve: Dye, fore: Dye, hand: Dye, [r1, r2, r3]: readonly [number, number, number]): this {
    const [a, b, c] = [this.joint('arm'), this.joint('forearm'), this.joint('hand')]
    const knot = (p: Vector3, r: number): Knot => [p.x, p.y, p.z, r]
    const before = a.clone().lerp(b, -0.25)
    this.pair(trail([knot(before, r1 * 0.8), knot(a, r1), knot(b, r2)]), sleeve, { on: ['shoulder.L', 'arm.L', 'forearm.L'] })
    this.pair(trail([knot(b.clone().lerp(a, 0.12), r2 * 0.98), knot(c, r3)]), fore, { on: ['arm.L', 'forearm.L'] })
    // A fist, with its thumb on the front.
    const fist = c.clone().addScaledVector(c.clone().sub(b).normalize(), PALM * 0.9)
    this.pair(ball(0.074, 0.082, 0.07, 8), hand, { at: put([fist.x, fist.y, fist.z], [0, 0, 45]), on: 'hand.L' })
    return this
  }

  /** A guard around the forearm, from `from` to `to` along it. */
  cuff(dye: Dye, [from, to]: readonly [number, number], [r1, r2]: readonly [number, number], rim?: Dye): this {
    const at = this.human.frame('forearm.L')
    this.pair(lathe([[r1, from], [r2, to], [r2 * 0.7, to + 0.004]], { sides: 10 }), dye, { at, on: 'forearm.L' })
    if (rim) this.pair(ring(r2 * 0.98, 0.016, 12, 5), rim, { at: [at, put([0, to, 0], [90, 0, 0])], on: 'forearm.L', isBare: true })
    return this
  }

  legs(cloth: Dye, boot: Dye, [r1, r2, r3]: readonly [number, number, number], tall = 0.34, rim?: Dye): this {
    const [a, b, c] = [this.joint('thigh'), this.joint('calf'), this.joint('foot')]
    this.pair(trail([[a.x * 0.8, a.y + 0.06, 0, r1 * 0.9], [a.x, a.y - 0.08, 0, r1], [b.x, b.y, b.z, r2], [c.x, 0.2, 0, r2 * 0.85]]), cloth, { on: ['hips', 'thigh.L', 'calf.L'] })
    this.pair(lathe([[r3 * 0.88, 0.07], [r3 * 0.9, 0.16], [r3 * 1.08, tall], [r3 * 0.8, tall + 0.01]], { sides: 10 }), boot, { at: put([c.x - 0.006, 0, 0]), on: 'calf.L' })
    if (rim) this.pair(ring(r3 * 1.06, 0.017, 12, 5), rim, { at: put([c.x - 0.006, tall, 0], [90, 0, 0]), on: 'calf.L', isBare: true })
    this.pair(ball(r3 * 0.98, 0.075, r3 * 1.75, 10), boot, { at: put([c.x + 0.006, 0.068, 0.062], [0, 8, 0]), on: ['foot.L', 'toes.L'] })
    return this
  }

  /** A head with a face: large eyes are all that is seen of it. Brows that go down in the middle are of who fights. */
  face(skin: Dye, eyes: Dye, brow: Dye, frown = 10): this {
    this.put(ball(0.225, 0.215, 0.205, 12), skin, { at: put([0, 1.56, 0.015]), on: 'head' })
    this.pair(ball(0.038, 0.062, 0.018, 8), WHITE, { at: put([0.083, 1.55, 0.2], [0, 20, 0]), on: 'head', isBare: true })
    this.pair(ball(0.03, 0.05, 0.018, 8), eyes, { at: put([0.08, 1.548, 0.208], [0, 20, 0]), on: 'head', isBare: true })
    this.pair(ball(0.01, 0.014, 0.01, 5), WHITE, { at: put([0.072, 1.57, 0.226]), on: 'head', isBare: true })
    this.pair(block(0.075, 0.018, 0.02), brow, { at: put([0.085, 1.635, 0.2], [-12, 22, frown]), on: 'head', isBare: true })
    this.pair(ball(0.045, 0.06, 0.03, 6), skin, { at: put([0.222, 1.55, 0], [0, 60, 0]), on: 'head' })
    return this
  }

  /** Cloth down the back. */
  cape(dye: Dye, [top, bottom]: readonly [number, number], [narrow, wide]: readonly [number, number], out = 0): this {
    return this.put(sheet((u, t) => [
      u * (narrow + (wide - narrow) * t),
      top - (top - bottom) * t - 0.05 * t * Math.abs(Math.sin(u * 4.7)),
      -0.19 - out - 0.23 * t - 0.05 * (1 - u * u) + 0.02 * Math.cos(u * 9.4) * t,
    ], 8, 6, -0.018), dye, { on: ['cape.1', 'cape.2', 'cape.3'] })
  }

  /** Cloth between the legs, in front. Over a robe it has to follow the `bones` of the robe. */
  tabard(dye: Dye, [top, bottom]: readonly [number, number], wide: number, far: number, out = 0.05, bones: readonly string[] = ['hips', 'tabard.1', 'tabard.2']): this {
    return this.put(sheet((u, t) => [
      u * wide * (1 + 0.18 * t), top - (top - bottom) * t - (1 - Math.abs(u)) * 0.07 * t, far + out * t - 0.05 * u * u,
    ], 4, 4, 0.016), dye, { on: bones })
  }
}

/** Stone: a wall with legs. Round and very wide, two horns, a cape. */
export function tank(): Toy {
  const body = new Body(HEAVY)
  body.arms(DARK_STEEL, DARK_STEEL, NIGHT, [0.1, 0.085, 0.085])
  body.cuff(STEEL, [0.0, 0.25], [0.1, 0.135], GOLD)
  body.legs(DARK_STEEL, STEEL, [0.13, 0.105, 0.125], 0.38, GOLD)
  body.pair(ball(0.09, 0.09, 0.07, 8), GOLD, { at: put([0.17, 0.45, 0.075]), on: 'calf.L' })
  // The breastplate, over a belly of leather.
  body.put(lathe([[0.2, 0.72], [0.25, 0.8], [0.235, 0.92], [0.26, 1.0]], { deep: 0.82 }), LEATHER, { on: ['hips', 'spine'] })
  body.put(lathe([[0.24, 0.96], [0.33, 1.1], [0.35, 1.22], [0.27, 1.34], [0.14, 1.39]], { deep: 0.8, sides: 14 }), STEEL, { on: 'chest' })
  body.put(plate([[-0.17, 1.27], [0.17, 1.27], [0.13, 1.08], [0, 0.98], [-0.13, 1.08]], 0.07), DARK_STEEL, { at: put([0, 0, 0.27], [-4, 0, 0]), on: 'chest' })
  body.put(gem(0.062, 0.085, 0.05), glow(LIGHTS.stone), { at: put([0, 1.15, 0.315]), on: 'chest' })
  body.put(lathe([[0.262, 0.8], [0.275, 0.84], [0.262, 0.9]], { deep: 0.86, sides: 14 }), GOLD, { on: 'hips' })
  for (const side of [1, -1]) {
    body.put(plate([[-0.1, 0.02], [0.1, 0.02], [0.12, -0.14], [0, -0.23], [-0.12, -0.14]], 0.04), STEEL, {
      at: put([side * 0.225, 0.82, 0.06], [-14, side * 72, 0]), on: ['hips', side === 1 ? 'thigh.L' : 'thigh.R'],
    })
  }
  // The largest parts wear the colour of the side.
  const shoulder = put([0.365, 1.33, -0.01], [0, 0, -24])
  body.pair(lathe([[0.215, -0.08], [0.225, -0.02], [0.19, 0.09], [0.11, 0.155], [0.001, 0.175]], { sides: 12 }), team(1), { at: shoulder, on: ['shoulder.L', 'arm.L'] })
  body.pair(ring(0.218, 0.028, 14, 6), GOLD, { at: [shoulder, put([0, -0.06, 0], [90, 0, 0])], on: ['shoulder.L', 'arm.L'] })
  body.pair(spike(0.05, 0.13), IVORY, { at: [shoulder, put([0.02, 0.15, 0])], on: ['shoulder.L', 'arm.L'] })
  body.cape(team(0.82), [1.34, 0.2], [0.25, 0.42], 0.07)
  body.tabard(team(1), [0.86, 0.36], 0.13, 0.245)
  // A bucket for a helmet, with two lights inside.
  body.put(lathe([[0.19, 1.34], [0.245, 1.4], [0.255, 1.6], [0.215, 1.74], [0.11, 1.83], [0.001, 1.85]], { sides: 14 }), STEEL, { on: 'head' })
  body.put(ring(0.25, 0.026, 16, 6), GOLD, { at: put([0, 1.66, 0], [90, 0, 0]), on: 'head' })
  body.put(plate([[-0.17, 1.62], [0.17, 1.62], [0.16, 1.53], [0.05, 1.5], [0.035, 1.37], [-0.035, 1.37], [-0.05, 1.5], [-0.16, 1.53]], 0.07), NIGHT, { at: put([0, 0, 0.232]), on: 'head', isBare: true })
  body.pair(plate([[0.035, 1.56], [0.14, 1.605], [0.135, 1.555], [0.045, 1.525]], 0.03), glow(LIGHTS.stone), { at: put([0, 0, 0.265]), on: 'head', isBare: true })
  body.put(plate([[0.24, 1.5], [0.27, 1.72], [0.12, 1.92], [-0.1, 1.94], [-0.26, 1.78], [-0.1, 1.8], [0.1, 1.76]], 0.05), GOLD, { at: put([0, 0, 0], [0, -90, 0]), on: 'head' })
  body.pair(trail([[0.2, 1.68, 0, 0.07], [0.33, 1.71, 0.01, 0.066], [0.42, 1.82, 0.03, 0.05], [0.41, 1.98, 0.07, 0.006]], { steps: 2 }), IVORY, { on: 'head' })
  return body
}

/** Fire: quick and pointed. A hood, a mask, a head that burns, two tails of a scarf. */
export function fire(): Toy {
  const [jacket, trousers, boots, scarf] = [flat(0x443a6b), flat(0x5a4a80), flat(0x9a4a35), flat(0xff6a2b)]
  const body = new Body(LIGHT)
  body.arms(jacket, SKIN, NIGHT, [0.077, 0.066, 0.055])
  body.cuff(team(0.95), [0.08, 0.25], [0.07, 0.092], GOLD)
  body.legs(trousers, boots, [0.105, 0.085, 0.1], 0.36, GOLD)
  body.put(lathe([[0.165, 0.7], [0.19, 0.78], [0.155, 0.92], [0.185, 1.08], [0.215, 1.2], [0.17, 1.31], [0.08, 1.37]], { deep: 0.78 }), jacket, { on: ['hips', 'spine', 'chest'] })
  body.put(plate([[-0.19, 1.27], [-0.1, 1.3], [0.17, 0.92], [0.12, 0.86]], 0.05), LEATHER, { at: put([0, 0, 0.145], [-3, 0, 0]), on: ['chest', 'spine'] })
  body.put(lathe([[0.175, 0.83], [0.188, 0.87], [0.172, 0.93]], { deep: 0.84 }), scarf, { on: ['hips', 'spine'] })
  body.put(gem(0.045, 0.055, 0.03), glow(LIGHTS.fire), { at: put([0, 0.88, 0.165]), on: 'hips' })
  // The coat opens in front.
  body.pair(sheet((u, t) => {
    const angle = 0.75 + (u + 1) * 0.95
    const r = 0.185 + 0.13 * t
    return [Math.sin(angle) * r, 0.86 - 0.42 * t + 0.06 * u * t, Math.cos(angle) * r * 0.85]
  }, 5, 3, 0.016), team(1), { on: ['hips', 'thigh.L'] })
  // One shoulder only, made of flames.
  const guard = put([0.245, 1.32, 0], [0, 0, -28])
  body.put(lathe([[0.14, -0.05], [0.145, 0], [0.11, 0.08], [0.001, 0.115]], { sides: 10 }), GOLD, { at: guard, on: ['shoulder.L', 'arm.L'] })
  for (const [x, z, tall] of [[0.05, 0.07, 0.15], [0.09, -0.02, 0.19], [0.03, -0.09, 0.14]] as const) {
    body.put(spike(0.042, tall, 5), scarf, { at: [guard, put([x, 0.03, z], [0, 0, -34])], on: ['shoulder.L', 'arm.L'] })
  }
  body.put(ring(0.135, 0.058, 14, 7), scarf, { at: put([0, 1.345, 0.0], [82, 0, 0], [1.08, 1, 1]), on: ['chest', 'neck'] })
  body.pair(sheet((u, t) => [
    0.07 + 0.1 * t + u * (0.045 + 0.035 * t), 1.33 - 1.0 * t - (1 - Math.abs(u)) * 0.08 * t, -0.17 - 0.24 * t - 0.03 * Math.sin(t * 7),
  ], 2, 7, -0.016), scarf, { on: ['cape.1', 'cape.2', 'cape.3'] })
  // The hood, open in front on the dark.
  body.put(ball(0.262, 0.255, 0.262, 14), team(1), { at: put([0, 1.575, -0.02]), on: 'head' })
  body.put(trail([[0, 1.68, -0.12, 0.16], [0, 1.72, -0.27, 0.095], [0, 1.66, -0.4, 0.008]], { steps: 2 }), team(1), { on: 'head' })
  body.put(ring(0.185, 0.035, 16, 6), team(0.7), { at: put([0, 1.55, 0.155], [-8, 0, 0], [1, 1.05, 1]), on: 'head' })
  body.put(ball(0.18, 0.185, 0.1, 12), NIGHT, { at: put([0, 1.55, 0.165]), on: 'head', isBare: true })
  body.pair(plate([[0.025, 1.55], [0.135, 1.625], [0.145, 1.57], [0.085, 1.52]], 0.04), glow(0xffd23e), { at: put([0, 0, 0.268], [0, 14, 0]), on: 'head', isBare: true })
  body.put(plate([[-0.13, 1.5], [0, 1.52], [0.13, 1.5], [0.1, 1.4], [0, 1.36], [-0.1, 1.4]], 0.06), scarf, { at: put([0, 0, 0.24]), on: 'head', isBare: true })
  // Fire comes out of its top.
  for (const [x, z, r, tall, lean] of [[0, 0, 0.115, 0.4, -0.12], [0.085, 0.03, 0.075, 0.26, 0.02], [-0.085, -0.01, 0.078, 0.3, -0.06]] as const) {
    body.put(trail([[x * 0.7, 1.78, z, r * 0.8], [x, 1.78 + tall * 0.35, z - 0.02, r], [x * 1.3, 1.78 + tall * 0.7, z + lean * 0.6, r * 0.55], [x * 0.9, 1.78 + tall, z + lean, 0.004]], { steps: 2 }), glow(LIGHTS.fire), { on: 'head' })
  }
  body.put(trail([[0, 1.8, 0.05, 0.06], [0, 1.9, 0.05, 0.07], [0, 2.04, 0.0, 0.004]], { steps: 2 }), glow(0xffe27a), { on: 'head', isBare: true })
  return body
}

/** Holy: tall and light, a bell of white cloth and a ring of light over the head. */
export function holy(): Toy {
  const [robe, hair] = [flat(0xfbf4e6), flat(0xffe7a0)]
  const body = new Body(LIGHT)
  body.arms(robe, robe, SKIN, [0.078, 0.07, 0.055])
  body.cuff(robe, [0.02, 0.25], [0.075, 0.135], GOLD)
  body.legs(robe, GOLD, [0.09, 0.07, 0.085], 0.2)
  body.put(lathe([[0.36, 0.07], [0.35, 0.1], [0.285, 0.42], [0.2, 0.8], [0.165, 0.92]], { sides: 16, deep: 0.9 }), robe, { on: ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'] })
  body.put(ring(0.357, 0.026, 20, 6), GOLD, { at: put([0, 0.09, 0], [90, 0, 0], [1, 0.9, 1]), on: ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'] })
  body.put(lathe([[0.165, 0.88], [0.18, 1.05], [0.21, 1.2], [0.16, 1.32], [0.08, 1.37]], { deep: 0.8 }), robe, { on: ['spine', 'chest'] })
  body.put(lathe([[0.176, 0.86], [0.19, 0.9], [0.176, 0.95]], { deep: 0.86 }), GOLD, { on: ['hips', 'spine'] })
  // A short mantle, and a long stole, in the colour of the side.
  body.put(lathe([[0.335, 1.1], [0.325, 1.13], [0.25, 1.28], [0.12, 1.37]], { sides: 16, deep: 0.78 }), team(1), { on: ['chest', 'shoulder.L', 'shoulder.R'] })
  body.put(ring(0.33, 0.022, 20, 6), GOLD, { at: put([0, 1.115, 0], [90, 0, 0], [1, 0.78, 1]), on: ['chest', 'shoulder.L', 'shoulder.R'] })
  body.tabard(team(1), [0.9, 0.24], 0.12, 0.215, 0.14, ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'])
  body.put(plate([[0, 0.11], [0.03, 0.03], [0.11, 0], [0.03, -0.03], [0, -0.11], [-0.03, -0.03], [-0.11, 0], [-0.03, 0.03]], 0.035), GOLD, { at: put([0, 0.5, 0.318], [-12, 0, 0]), on: ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R'], isBare: true })
  body.put(gem(0.05, 0.065, 0.04), glow(LIGHTS.holy), { at: put([0, 1.24, 0.225]), on: 'chest' })
  body.cape(team(0.82), [1.28, 0.24], [0.2, 0.33])
  // Two wings of gold on the back.
  for (const [tall, turn, z] of [[0.46, -38, 0], [0.36, -64, 0.02], [0.27, -90, 0.04]] as const) {
    body.pair(plate([[-0.035, 0], [0.05, tall * 0.45], [0.02, tall], [-0.06, tall * 0.6]], 0.03, { isRound: true }), GOLD, { at: put([0.11, 1.2, -0.25 + z], [-12, 18, turn]), on: 'chest' })
  }
  body.face(SKIN, flat(0x2f6fd0), hair)
  body.put(ball(0.25, 0.215, 0.235, 12), hair, { at: put([0, 1.635, -0.045]), on: 'head' })
  body.put(trail([[0, 1.62, -0.2, 0.15], [0, 1.42, -0.24, 0.13], [0, 1.24, -0.25, 0.05]], { wide: 1.3, steps: 2 }), hair, { on: ['head', 'chest'] })
  for (const [x, turn, long] of [[-0.15, 34, 0.17], [-0.05, 12, 0.13], [0.07, -20, 0.15], [0.17, -40, 0.18]] as const) {
    body.put(spike(0.058, long, 5), hair, { at: put([x, 1.72, 0.165 - Math.abs(x) * 0.35], [168, 0, turn], [1, 1, 0.6]), on: 'head', isBare: true })
  }
  body.put(ring(0.25, 0.026, 24, 6), glow(LIGHTS.holy), { at: put([0, 1.99, -0.04], [80, 0, 0]), on: 'head' })
  for (let i = 0; i < 8; i++) {
    const angle = (i / 8) * Math.PI * 2
    body.put(gem(0.022, 0.05), glow(LIGHTS.holy), { at: put([Math.sin(angle) * 0.31, 1.99 + Math.cos(angle) * 0.05, -0.04 + Math.cos(angle) * 0.31], [90 - 10, 0, 0]), on: 'head', isBare: true })
  }
  return body
}

/** Arcane: a hat larger than who wears it, long hair, stones that float around. */
export function arcane(): Toy {
  const [dress, hair, boots] = [flat(0x4a3b9c), flat(0xb06bf0), flat(0x35296b)]
  const body = new Body(LIGHT)
  body.arms(dress, dress, SKIN, [0.075, 0.066, 0.055])
  body.cuff(dress, [0.02, 0.24], [0.07, 0.14], GOLD)
  body.legs(flat(0x6f5bc9), boots, [0.09, 0.075, 0.095], 0.34, GOLD)
  body.put(lathe([[0.335, 0.44], [0.32, 0.47], [0.24, 0.68], [0.165, 0.88]], { sides: 14, deep: 0.92 }), dress, { on: ['hips', 'thigh.L', 'thigh.R'] })
  body.put(ring(0.33, 0.024, 18, 6), GOLD, { at: put([0, 0.455, 0], [90, 0, 0], [1, 0.92, 1]), on: ['hips', 'thigh.L', 'thigh.R'] })
  body.put(lathe([[0.16, 0.84], [0.17, 1.02], [0.205, 1.19], [0.16, 1.31], [0.08, 1.37]], { deep: 0.8 }), dress, { on: ['spine', 'chest'] })
  body.put(lathe([[0.172, 0.83], [0.186, 0.87], [0.17, 0.92]], { deep: 0.86 }), GOLD, { on: ['hips', 'spine'] })
  body.tabard(team(1), [0.86, 0.5], 0.1, 0.2, 0.14, ['hips', 'thigh.L', 'thigh.R'])
  // A collar that stands behind the head.
  body.put(sheet((u, t) => {
    const angle = Math.PI + u * 1.75
    const r = 0.15 + 0.14 * t
    return [Math.sin(angle) * r, 1.25 + 0.2 * t + 0.07 * Math.abs(u) * t, Math.cos(angle) * r * 0.95]
  }, 8, 2, 0.02), team(0.9), { on: 'chest' })
  body.put(gem(0.048, 0.068, 0.04), glow(LIGHTS.arcane), { at: put([0, 1.22, 0.18]), on: 'chest' })
  body.face(SKIN, flat(0x7a2fd0), hair)
  body.put(ball(0.246, 0.215, 0.232, 12), hair, { at: put([0, 1.62, -0.045]), on: 'head' })
  body.put(trail([[0, 1.62, -0.19, 0.17], [0, 1.35, -0.25, 0.18], [0, 1.08, -0.29, 0.13], [0, 0.88, -0.31, 0.01]], { wide: 1.35, steps: 2 }), hair, { on: ['head', 'cape.1', 'cape.2'] })
  body.pair(trail([[0.2, 1.62, 0.08, 0.055], [0.225, 1.42, 0.11, 0.058], [0.19, 1.22, 0.14, 0.006]], { steps: 2 }), hair, { on: ['head', 'chest'] })
  for (const [x, turn, long] of [[-0.12, 30, 0.13], [0.0, -8, 0.11], [0.12, -32, 0.14]] as const) {
    body.put(spike(0.06, long, 5), hair, { at: put([x, 1.7, 0.18 - Math.abs(x) * 0.3], [168, 0, turn], [1, 1, 0.6]), on: 'head', isBare: true })
  }
  // The hat leans back, or the face would never be seen from above.
  const hat = put([0, 1.72, -0.05], [-13, 0, 4])
  body.put(lathe([[0.24, -0.02], [0.43, -0.045], [0.45, -0.02], [0.25, 0.035]], { sides: 18, edge: 70 }), team(1), { at: hat, on: 'head' })
  body.put(trail([[0, 0, 0, 0.245], [0, 0.14, 0, 0.19], [0.01, 0.3, -0.04, 0.125], [0.05, 0.43, -0.13, 0.07], [0.13, 0.46, -0.24, 0.006]], { sides: 12, steps: 2 }), team(1), { at: hat, on: 'head' })
  body.put(lathe([[0.246, 0.015], [0.25, 0.04], [0.226, 0.085]], { sides: 14 }), GOLD, { at: hat, on: 'head' })
  body.put(gem(0.055, 0.075, 0.035), glow(LIGHTS.arcane), { at: [hat, put([0, 0.07, 0.24])], on: 'head' })
  for (const [x, y, z, size] of [[0.36, 1.5, -0.22, 1], [-0.38, 1.38, -0.2, 0.85], [0.05, 1.72, -0.5, 0.7]] as const) {
    body.put(gem(0.055 * size, 0.1 * size), glow(LIGHTS.arcane), { at: put([x, y, z], [8, 20, 12]), on: 'cape.1' })
  }
  return body
}
