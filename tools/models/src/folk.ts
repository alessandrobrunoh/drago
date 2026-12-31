import type { BufferGeometry, Matrix4 } from 'three'
import { breathe, GROUND, recordPoses } from './clips.ts'
import { Body, DARK_STEEL, GOLD, IVORY, LEATHER, LIGHTS, NIGHT, SKIN, STEEL, WHITE } from './heroes.ts'
import { Human, PALM, type Build, type Pose } from './human.ts'
import type { Rig } from './rig.ts'
import {
  ball, block, flat, gem, glow, lathe, plate, put, ring, rock, sheet, spike, trail, type Dye, type Point, type Toy,
} from './toy.ts'

/**
 * The people of the city. They wear the colour of nobody, and each is known from
 * above by the head and by what is in the hands. They only stand and breathe.
 */

const SLIM: Build = { shoulders: 0.205, thighs: 0.1 }
const STOUT: Build = { shoulders: 0.25, thighs: 0.13 }

/** Relaxed, with the fists beside the legs. */
const STAND: Pose = {
  hips: [0, 0.745, 0], hipsTurn: [0, 0, 0], spine: [2, 0, 0], chest: [2, 0, 0], head: [2, 0, 0],
  left: [0.17, GROUND, 0.05, 0, 20], right: [-0.17, GROUND, -0.02, 0, -20],
  grip: [-0.37, 0.8, 0.1], aim: [0, 0.1, 1],
  isJoined: 0, second: 0, other: [0.37, 0.8, 0.1], otherAim: [0, 0.1, 1],
  cape: 4, tabard: 3,
}
const LEFT_ON_HIP: Partial<Pose> = { other: [0.29, 0.9, 0.09], otherAim: [0.2, 0.4, 1], chest: [2, -5, 0], hipsTurn: [0, 6, -3] }

/** Only the breath: who stands in the city does nothing else. */
function calmRig(build: Build, pose: Pose): Rig {
  const human = new Human(build)
  const { time, pose: at } = breathe(pose)
  return {
    names: human.names,
    larger: { 'hand.L': 1.2, 'hand.R': 1.2 },
    segment: (name) => human.segment(name),
    skeleton: () => human.skeleton(),
    clips: () => [recordPoses(human, 'idle', time, at)],
  }
}

class Folk extends Body {
  private readonly held: Matrix4
  private readonly heldLeft: Matrix4

  constructor(build: Build, pose: Partial<Pose>) {
    super(build, calmRig(build, { ...STAND, ...pose }))
    this.held = this.human.skeleton().bones.get('weapon')!.matrixWorld.clone()
    const fist = this.joint('hand').add(this.joint('hand').sub(this.joint('forearm')).setLength(PALM))
    this.heldLeft = put([fist.x, fist.y, fist.z], [90, 0, 0])
  }

  /** In the right hand: y goes where it points, x away from the wrist. */
  hold(shape: BufferGeometry, dye: Dye, at: Matrix4 = put(), isBare = false): this {
    return this.put(shape, dye, { at: [this.held, at], on: 'weapon', isBare })
  }

  /** In the left one. */
  carry(shape: BufferGeometry, dye: Dye, at: Matrix4 = put(), isBare = false): this {
    return this.put(shape, dye, { at: [this.heldLeft, at], on: 'hand.L', isBare })
  }

  /** From the hips to the neck, `wide` metres of belly. */
  shirt(dye: Dye, wide = 0.17): this {
    const chest = Math.max(0.2, wide * 0.95)
    return this.put(lathe([[wide * 0.9, 0.72], [wide * 1.08, 0.82], [wide, 0.98], [chest, 1.18], [0.165, 1.31], [0.08, 1.37]], { deep: 0.86, sides: 14 }), dye, { on: ['hips', 'spine', 'chest'] })
  }

  belt(dye: Dye, r: number, y = 0.86): this {
    this.put(lathe([[r, y - 0.035], [r + 0.012, y], [r, y + 0.035]], { deep: 0.88, sides: 14 }), dye, { on: ['hips', 'spine'] })
    return this.put(block(0.07, 0.07, 0.03), GOLD, { at: put([0, y, r * 0.9]), on: 'hips', isBare: true })
  }

  /** A bell of cloth down to `low`. */
  skirt(dye: Dye, wide: number, low: number, hem?: Dye): this {
    const on = ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R']
    this.put(lathe([[wide, low], [wide * 0.98, low + 0.04], [wide * 0.8, low + (0.88 - low) * 0.5], [0.17, 0.9]], { sides: 14, deep: 0.92 }), dye, { on })
    if (hem) this.put(ring(wide, 0.024, 18, 6), hem, { at: put([0, low + 0.02, 0], [90, 0, 0], [1, 0.92, 1]), on })
    return this
  }

  apron(dye: Dye, r: number, low = 0.42): this {
    this.put(plate([[-0.12, 1.24], [0.12, 1.24], [0.15, 0.95], [-0.15, 0.95]], 0.03), dye, { at: put([0, 0, r * 0.86 + 0.018], [-2, 0, 0]), on: ['chest', 'spine'] })
    return this.put(sheet((u, t) => {
      const angle = u * 1.05
      const wide = r + 0.03 + 0.05 * t
      return [Math.sin(angle) * wide, 0.96 - (0.96 - low) * t, Math.cos(angle) * wide * 0.9]
    }, 6, 3, 0.02), dye, { on: ['hips', 'thigh.L', 'thigh.R'] })
  }

  override face(skin: Dye, eyes: Dye, brow: Dye): this {
    return super.face(skin, eyes, brow, -9)
  }

  nose(size = 0.034): this {
    return this.put(ball(size, size * 0.9, size, 7), SKIN, { at: put([0, 1.505, 0.225]), on: 'head', isBare: true })
  }

  beard(dye: Dye, low: number): this {
    this.put(ball(0.205, 0.15, 0.14, 12), dye, { at: put([0, 1.41, 0.085]), on: 'head' })
    this.put(trail([[0, 1.42, 0.12, 0.13], [0, (1.42 + low) / 2, 0.19, 0.105], [0, low, 0.2, 0.012]], { wide: 1.2, steps: 2 }), dye, { on: 'head' })
    this.pair(trail([[0.005, 1.475, 0.235, 0.032], [0.08, 1.455, 0.225, 0.03], [0.15, 1.48, 0.17, 0.006]], { steps: 2 }), dye, { on: 'head', isBare: true })
    return this.nose(0.042)
  }

  /** The hair around the head, behind the face. */
  hair(dye: Dye, tufts: readonly (readonly [x: number, turn: number, long: number])[] = [[-0.13, 34, 0.14], [-0.02, 6, 0.11], [0.1, -26, 0.15]]): this {
    this.put(ball(0.247, 0.21, 0.232, 12), dye, { at: put([0, 1.63, -0.045]), on: 'head' })
    for (const [x, turn, long] of tufts) {
      this.put(spike(0.058, long, 5), dye, { at: put([x, 1.715, 0.17 - Math.abs(x) * 0.3], [168, 0, turn], [1, 1, 0.6]), on: 'head', isBare: true })
    }
    return this
  }
}

const RED = flat(0xe0463e)
const WOOD = flat(0xa2623a)
const BROWN = flat(0x6b3f2c)

const star = (r: number): readonly Point[] => Array.from({ length: 3 }, (_, i) => [Math.sin(i * 2.1) * r, 0, Math.cos(i * 2.1) * r] as const)

/** Bruna, who asks for materials: a smith, with the hammer on her shoulder. */
function crafter(): Toy {
  const [shirt, hair] = [flat(0xf2e2c4), flat(0x4b2f5e)]
  const body = new Folk(STOUT, { ...LEFT_ON_HIP, grip: [-0.25, 1.1, 0.27], aim: [-0.12, 0.72, -0.62] })
  body.arms(shirt, SKIN, flat(0x7a4a34), [0.09, 0.075, 0.062])
  body.legs(flat(0x4d4a7c), LEATHER, [0.115, 0.095, 0.11], 0.36)
  body.shirt(shirt, 0.185).apron(flat(0xb0683c), 0.2, 0.4).belt(NIGHT, 0.212)
  body.face(SKIN, flat(0x3a7d4f), hair).nose().hair(hair)
  // A knot on the top, and the band that holds it.
  body.put(ring(0.232, 0.032, 18, 6), RED, { at: put([0, 1.695, -0.02], [76, 0, 0]), on: 'head' })
  body.put(ball(0.115, 0.11, 0.115, 10), hair, { at: put([0, 1.89, -0.1]), on: 'head' })
  body.pair(plate([[0, 0], [0.14, 0.06], [0.13, -0.05]], 0.03), RED, { at: put([0.01, 1.74, -0.25], [0, 24, -18]), on: 'head' })
  body.hold(lathe([[0.027, -0.2], [0.03, 0.55]], { sides: 8 }), WOOD)
  body.hold(block(0.36, 0.2, 0.2, 0.035), STEEL, put([0, 0.6, 0]))
  body.hold(block(0.05, 0.22, 0.22, 0.02), DARK_STEEL, put([0.15, 0.6, 0]))
  return body.hold(block(0.05, 0.22, 0.22, 0.02), DARK_STEEL, put([-0.15, 0.6, 0]))
}

/** Oreste, who asks for nothing: a white beard down to the belt, and a present. */
function freeCrafter(): Toy {
  const blue = flat(0x3f7fe0)
  const body = new Folk(SLIM, { grip: [-0.17, 0.98, 0.37], aim: [0, 1, 0.05], other: [0.17, 0.98, 0.37], otherAim: [0, 1, 0.05], spine: [7, 0, 0] })
  body.arms(blue, blue, SKIN, [0.082, 0.072, 0.058]).cuff(blue, [0.02, 0.23], [0.075, 0.12], IVORY)
  body.legs(NIGHT, LEATHER, [0.09, 0.07, 0.09], 0.24)
  body.skirt(blue, 0.31, 0.16, IVORY).shirt(blue, 0.175).belt(LEATHER, 0.195, 0.9)
  body.face(SKIN, flat(0x2f6fd0), WHITE).beard(WHITE, 1.02)
  body.put(ball(0.236, 0.15, 0.225, 12), WHITE, { at: put([0, 1.6, -0.05]), on: 'head' })
  body.put(trail([[0, 1.72, -0.02, 0.2], [0, 1.84, -0.06, 0.15], [0.03, 1.94, -0.16, 0.09], [0.08, 1.88, -0.3, 0.035]], { sides: 12, steps: 2 }), blue, { on: 'head' })
  body.put(ring(0.222, 0.042, 18, 6), WHITE, { at: put([0, 1.71, -0.02], [84, 0, 0]), on: 'head' })
  body.put(ball(0.05, 0.05, 0.05, 7), WHITE, { at: put([0.09, 1.85, -0.34]), on: 'head' })
  const box = put([0.05, 0.05, -0.13])
  body.hold(block(0.24, 0.2, 0.25, 0.02), RED, box)
  body.hold(block(0.27, 0.06, 0.28, 0.015), flat(0xf46a50), put([0.05, 0.16, -0.13]))
  body.hold(block(0.055, 0.215, 0.29, 0.01), GOLD, put([0.05, 0.09, -0.13]), true)
  for (const side of [1, -1]) body.hold(ring(0.055, 0.02, 10, 5), GOLD, put([0.05, 0.235, -0.13 + side * 0.055], [0, 90, side * 30]))
  return body
}

/** Caronte, who brings into the dungeons: a skull in a hood, an oar and a lantern. */
function dungeonGuide(): Toy {
  const [robe, dark] = [flat(0x3d3566), flat(0x2f2a52)]
  const body = new Folk(SLIM, { grip: [-0.36, 1.2, 0.36], aim: [0, 1, 0], other: [0.38, 1.0, 0.18], otherAim: [0.06, 1, 0], head: [8, -8, 0] })
  body.arms(robe, robe, IVORY, [0.08, 0.075, 0.05]).cuff(robe, [0.02, 0.24], [0.08, 0.145], DARK_STEEL)
  body.legs(dark, dark, [0.08, 0.07, 0.08], 0.2)
  body.skirt(robe, 0.35, 0.08, flat(0x7a6bd0)).shirt(robe, 0.17).belt(LEATHER, 0.185, 0.9)
  body.cape(dark, [1.3, 0.12], [0.2, 0.36])
  body.put(ring(0.17, 0.07, 14, 7), dark, { at: put([0, 1.33, 0], [84, 0, 0], [1.1, 1, 1]), on: ['chest', 'neck'] })
  body.put(ball(0.27, 0.262, 0.262, 14), robe, { at: put([0, 1.585, -0.03]), on: 'head' })
  body.put(trail([[0, 1.72, -0.1, 0.16], [0, 1.79, -0.26, 0.09], [0, 1.7, -0.4, 0.008]], { steps: 2 }), robe, { on: 'head' })
  body.put(ring(0.195, 0.036, 16, 6), dark, { at: put([0, 1.555, 0.15], [-8, 0, 0], [1, 1.08, 1]), on: 'head' })
  body.put(ball(0.165, 0.16, 0.12, 12), IVORY, { at: put([0, 1.585, 0.15]), on: 'head', isBare: true })
  body.put(block(0.17, 0.09, 0.12), IVORY, { at: put([0, 1.44, 0.17]), on: 'head', isBare: true })
  body.pair(ball(0.052, 0.06, 0.03, 8), NIGHT, { at: put([0.068, 1.585, 0.25], [0, 14, 0]), on: 'head', isBare: true })
  body.pair(ball(0.022, 0.026, 0.02, 6), glow(0x7df0ff), { at: put([0.068, 1.585, 0.272]), on: 'head', isBare: true })
  body.put(spike(0.022, 0.045, 3), NIGHT, { at: put([0, 1.5, 0.26]), on: 'head', isBare: true })
  for (const x of [-0.045, 0, 0.045]) body.put(block(0.012, 0.06, 0.02), NIGHT, { at: put([x, 1.435, 0.232]), on: 'head', isBare: true })
  // The lantern hangs from the fist.
  body.hold(ring(0.07, 0.014, 12, 5), GOLD, put([0, -0.08, 0]))
  body.hold(lathe([[0.001, -0.14], [0.1, -0.2], [0.085, -0.22]], { sides: 6 }), GOLD)
  body.hold(lathe([[0.075, -0.22], [0.09, -0.3], [0.075, -0.4]], { sides: 6 }), glow(0x7df0ff))
  body.hold(lathe([[0.075, -0.4], [0.1, -0.42], [0.06, -0.47], [0.001, -0.47]], { sides: 6 }), GOLD)
  body.carry(lathe([[0.026, -0.8], [0.03, 0.75]], { sides: 8 }), WOOD)
  return body.carry(plate([[-0.03, 0.68], [0.03, 0.68], [0.11, 0.86], [0.1, 1.16], [0, 1.22], [-0.1, 1.16], [-0.11, 0.86]], 0.04), WOOD)
}

/** Ezio, in the middle of the city: a stout man with a red cap, and his scales. */
function merchant(): Toy {
  const [shirt, vest, hair] = [flat(0xf6e8cc), flat(0xc53a4c), flat(0x7a4326)]
  const body = new Folk(STOUT, { ...LEFT_ON_HIP, grip: [-0.36, 1.2, 0.33], aim: [0, 1, 0], other: [0.34, 0.92, 0.1] })
  body.arms(shirt, shirt, SKIN, [0.1, 0.09, 0.062]).cuff(GOLD, [0.19, 0.25], [0.075, 0.08])
  body.legs(flat(0x4b5a94), BROWN, [0.13, 0.095, 0.11], 0.3, GOLD)
  body.shirt(shirt, 0.255)
  body.pair(sheet((u, t) => {
    const angle = 1.62 + u * 1.28
    const r = [0.18, 0.255, 0.285, 0.275][Math.round(t * 3)]!
    return [Math.sin(angle) * r, 1.32 - 0.56 * t, Math.cos(angle) * r * 0.88]
  }, 7, 3, 0.02), vest, { on: ['hips', 'spine', 'chest'] })
  body.belt(LEATHER, 0.283, 0.82)
  body.face(SKIN, BROWN, hair).beard(hair, 1.22)
  body.put(ball(0.232, 0.15, 0.22, 12), hair, { at: put([0, 1.6, -0.05]), on: 'head' })
  body.put(ball(0.29, 0.1, 0.28, 14), RED, { at: put([0.05, 1.78, -0.03], [0, 0, -9]), on: 'head' })
  body.put(ring(0.215, 0.034, 18, 6), GOLD, { at: put([0, 1.72, -0.01], [86, 0, 0]), on: 'head' })
  body.put(trail([[0.13, 1.8, 0.1, 0.03], [0.24, 1.98, 0.05, 0.05], [0.3, 2.08, -0.08, 0.006]], { steps: 2 }), IVORY, { on: 'head' })
  // The scales: a bar over the fist, and a dish on each side.
  body.hold(lathe([[0.018, -0.1], [0.02, 0.2]], { sides: 6 }), GOLD)
  body.hold(gem(0.035, 0.06), GOLD, put([0, 0.24, 0]))
  body.hold(block(0.035, 0.035, 0.52, 0.01), GOLD, put([0, 0.17, 0]))
  for (const side of [1, -1]) {
    body.hold(lathe([[0.001, -0.08], [0.09, -0.05], [0.1, -0.03]], { sides: 10 }), GOLD, put([0, 0, side * 0.25]))
    for (const [x, , z] of star(0.08)) {
      body.hold(trail([[0, 0.17, side * 0.25, 0.007], [x, -0.03, side * 0.25 + z, 0.007]], { sides: 4 }), GOLD, put(), true)
    }
  }
  return body.hold(rock(0.055, 0.04, 0.055, 4), glow(0xffd23e), put([0, -0.02, 0.25]), true)
}

/** Livia, next to the south gate: a scarf on her hair, bread and apples. */
function gateMerchant(): Toy {
  const [dress, hair, cloth] = [flat(0x4fa84a), flat(0xc7652f), flat(0xfff1d0)]
  const body = new Folk(SLIM, { grip: [-0.19, 0.96, 0.32], aim: [0, 1, 0.05], other: [0.19, 0.96, 0.32], otherAim: [0, 1, 0.05], head: [0, 0, 6] })
  body.arms(cloth, SKIN, SKIN, [0.09, 0.062, 0.052])
  body.legs(cloth, LEATHER, [0.08, 0.065, 0.085], 0.24)
  body.skirt(dress, 0.32, 0.2, flat(0x377f3d)).shirt(dress, 0.165).apron(cloth, 0.19, 0.34)
  body.face(SKIN, flat(0x3a7d4f), hair).nose(0.028).hair(hair)
  body.put(ball(0.262, 0.2, 0.25, 12), RED, { at: put([0, 1.675, -0.065], [-10, 0, 0]), on: 'head' })
  body.pair(plate([[0, 0.02], [0.17, 0.08], [0.15, -0.08]], 0.035), RED, { at: put([0, 1.5, -0.27], [0, 26, 0]), on: 'head' })
  body.pair(trail([[0.16, 1.55, -0.16, 0.08], [0.21, 1.36, 0.06, 0.07], [0.17, 1.16, 0.14, 0.05], [0.16, 1.08, 0.15, 0.008]], { steps: 2 }), hair, { on: ['head', 'chest'] })
  const basket = (at: Point) => put([0.07 + at[0], at[1], -0.15 + at[2]])
  body.hold(lathe([[0.001, -0.09], [0.14, -0.08], [0.2, 0.06], [0.19, 0.075]], { sides: 12 }), flat(0xc98a45), basket([0, 0, 0]))
  body.hold(ring(0.2, 0.025, 16, 6), flat(0xe0a85a), basket([0, 0.065, 0]).multiply(put([0, 0, 0], [90, 0, 0])))
  for (const [x, z] of [[-0.09, 0.05], [0.02, 0.1], [0.1, 0.0], [-0.02, -0.02]] as const) body.hold(ball(0.062, 0.06, 0.062, 8), RED, basket([x, 0.09, z]))
  body.hold(trail([[0.06, 0.08, -0.12, 0.05], [-0.02, 0.2, -0.1, 0.06], [-0.1, 0.28, -0.08, 0.035]], { steps: 2 }), flat(0xe39a45), basket([0, 0, 0]))
  return body
}

/** Corvo, of the black market: a very wide hat, a beak under it, a bag of coins. */
function smuggler(): Toy {
  const [coat, hat, lining] = [flat(0x5b3a78), flat(0x33284d), flat(0xc14b7d)]
  const body = new Folk(SLIM, { grip: [-0.3, 1.1, 0.34], aim: [0, 1, 0], head: [10, 12, 0], other: [0.18, 1.02, 0.27], otherAim: [1, 0.2, 0.2] })
  body.arms(coat, coat, NIGHT, [0.085, 0.078, 0.055]).cuff(coat, [0.05, 0.24], [0.075, 0.11], lining)
  body.legs(flat(0x3b3560), NIGHT, [0.095, 0.078, 0.1], 0.38, GOLD)
  body.shirt(NIGHT, 0.165).belt(LEATHER, 0.182)
  body.pair(sheet((u, t) => {
    const angle = 1.72 + u * 1.3
    const r = 0.2 + 0.15 * t
    return [Math.sin(angle) * r, 1.3 - 1.02 * t, Math.cos(angle) * r * 0.86]
  }, 7, 5, 0.02), coat, { on: ['chest', 'hips', 'thigh.L', 'calf.L'] })
  body.put(ring(0.165, 0.07, 14, 7), lining, { at: put([0, 1.35, 0.01], [84, 0, 0], [1.1, 1, 1]), on: ['chest', 'neck'] })
  body.put(ball(0.22, 0.21, 0.2, 12), NIGHT, { at: put([0, 1.55, 0]), on: 'head' })
  body.pair(plate([[0.03, 1.555], [0.13, 1.6], [0.135, 1.56], [0.05, 1.525]], 0.03), glow(0xffd23e), { at: put([0, 0, 0.2], [0, 14, 0]), on: 'head', isBare: true })
  body.put(trail([[0, 1.5, 0.12, 0.1], [0, 1.47, 0.3, 0.055], [0, 1.39, 0.42, 0.006]], { steps: 2 }), IVORY, { on: 'head' })
  const brim = put([0, 1.71, -0.07], [-24, 0, -6])
  body.put(lathe([[0.2, -0.02], [0.46, -0.03], [0.48, 0], [0.22, 0.03]], { sides: 18, edge: 70 }), hat, { at: brim, on: 'head' })
  body.put(lathe([[0.22, 0], [0.205, 0.14], [0.15, 0.2], [0.001, 0.18]], { sides: 14 }), hat, { at: brim, on: 'head' })
  body.put(lathe([[0.226, 0.02], [0.222, 0.08]], { sides: 14 }), lining, { at: brim, on: 'head' })
  body.put(trail([[0.2, 0.05, -0.05, 0.02], [0.36, 0.22, -0.14, 0.055], [0.4, 0.4, -0.3, 0.006]], { steps: 2 }), NIGHT, { at: brim, on: 'head' })
  body.hold(ball(0.1, 0.1, 0.1, 9), LEATHER, put([0.02, 0.07, 0]))
  body.hold(lathe([[0.04, 0.15], [0.075, 0.22]], { sides: 8 }), LEATHER)
  for (const [x, y, z] of star(0.035)) body.hold(ball(0.035, 0.015, 0.035, 8), GOLD, put([0.02 + x, 0.225 + y, z], [20, 0, 15]), true)
  return body
}

/** Tullio, who sells horses: a red beard, a straw hat and a fork for the hay. */
function stableman(): Toy {
  const [shirt, hair, straw] = [flat(0x2f9c95), flat(0xd8592b), flat(0xf2c65a)]
  const body = new Folk(STOUT, { ...LEFT_ON_HIP, grip: [-0.4, 1.0, 0.2], aim: [-0.06, 1, 0] })
  body.arms(shirt, SKIN, SKIN, [0.1, 0.075, 0.064])
  body.legs(flat(0x7a5a45), BROWN, [0.12, 0.1, 0.12], 0.4)
  body.shirt(shirt, 0.2).apron(LEATHER, 0.215, 0.46).belt(BROWN, 0.226)
  body.face(SKIN, flat(0x3a6d9f), hair).beard(hair, 1.16)
  body.put(ball(0.24, 0.16, 0.225, 12), hair, { at: put([0, 1.6, -0.05]), on: 'head' })
  const hat = put([0, 1.7, -0.03], [-12, 0, 3])
  body.put(lathe([[0.22, -0.02], [0.39, -0.03], [0.41, -0.005], [0.23, 0.03]], { sides: 16, edge: 70 }), straw, { at: hat, on: 'head' })
  body.put(lathe([[0.23, 0], [0.205, 0.12], [0.12, 0.17], [0.001, 0.175]], { sides: 14 }), straw, { at: hat, on: 'head' })
  body.put(lathe([[0.236, 0.015], [0.226, 0.07]], { sides: 14 }), RED, { at: hat, on: 'head' })
  body.hold(lathe([[0.026, -0.78], [0.028, 0.62]], { sides: 8 }), WOOD)
  body.hold(trail([[0, 0.8, -0.13, 0.018], [0, 0.66, -0.12, 0.022], [0, 0.61, 0, 0.026], [0, 0.66, 0.12, 0.022], [0, 0.8, 0.13, 0.018]], { steps: 2 }), STEEL)
  for (const z of [-0.13, 0, 0.13]) body.hold(spike(0.02, z ? 0.2 : 0.38, 5), STEEL, put([0, z ? 0.78 : 0.6, z]))
  for (const [turn, lean] of [[0, 20], [70, -24], [140, 34], [200, -12]] as const) {
    body.hold(rock(0.05, 0.11, 0.09, turn + 3), straw, put([0, 0.84, 0], [lean, turn, 0]).multiply(put([0.03, 0.03, 0])))
  }
  return body
}

/** Agata, who sells runes: four stones that glow, around a great turban. */
function runeMerchant(): Toy {
  const [dress, shawl, hair] = [flat(0x8e4bc9), flat(0xf07fb0), flat(0x3b2a52)]
  const body = new Folk(SLIM, { grip: [-0.34, 1.06, 0.32], aim: [0, 1, 0.1], other: [0.34, 1.06, 0.32], otherAim: [0, 1, 0.1], head: [-2, 0, -4] })
  body.arms(dress, dress, SKIN, [0.08, 0.072, 0.054]).cuff(dress, [0.02, 0.24], [0.075, 0.14], GOLD)
  body.legs(dress, GOLD, [0.08, 0.065, 0.08], 0.18)
  body.skirt(dress, 0.34, 0.09, GOLD).shirt(dress, 0.168).belt(GOLD, 0.182, 0.9)
  body.put(lathe([[0.315, 1.08], [0.3, 1.12], [0.24, 1.27], [0.12, 1.37]], { sides: 7, deep: 0.8, edge: 20 }), shawl, { on: ['chest', 'shoulder.L', 'shoulder.R'] })
  body.face(SKIN, flat(0x7a2fd0), hair).nose(0.028).hair(hair)
  body.pair(ring(0.045, 0.012, 12, 5), GOLD, { at: put([0.235, 1.46, 0.02], [0, 70, 0]), on: 'head' })
  body.put(ball(0.27, 0.15, 0.26, 14), shawl, { at: put([0, 1.77, -0.05], [-10, 0, 0]), on: 'head' })
  body.put(trail([[-0.24, 1.7, 0.02, 0.05], [0, 1.77, 0.19, 0.075], [0.24, 1.7, 0.02, 0.05]], { steps: 3 }), shawl, { on: 'head' })
  body.put(ball(0.13, 0.11, 0.13, 10), shawl, { at: put([0, 1.92, -0.1]), on: 'head' })
  body.put(gem(0.05, 0.07, 0.035), glow(LIGHTS.arcane), { at: put([0, 1.79, 0.255]), on: 'head' })
  const stone = plate([[-0.06, -0.08], [0.06, -0.08], [0.08, 0.02], [0, 0.11], [-0.08, 0.02]], 0.05)
  const lights = [LIGHTS.fire, LIGHTS.stone, LIGHTS.holy, LIGHTS.arcane]
  body.hold(stone, glow(LIGHTS.arcane), put([0.05, 0.2, 0], [0, 90, 0]))
  body.carry(stone, glow(LIGHTS.fire), put([0, 0.2, 0]))
  lights.forEach((light, i) => {
    const angle = (i / 4) * Math.PI * 2 + 0.8
    body.put(stone, glow(light), { at: put([Math.sin(angle) * 0.46, 1.5 + (i % 2) * 0.16, Math.cos(angle) * 0.3 - 0.2], [0, i * 40, 14]), on: 'cape.1' })
  })
  return body
}

/** Selce, who changes the runes: half of rock, with a chisel and a mallet. */
function runeKeeper(): Toy {
  const [stone, dark, cloth] = [flat(0x9a97b8), flat(0x6d6a92), flat(0xd98a2f)]
  const body = new Folk({ shoulders: 0.29, thighs: 0.145 }, { grip: [-0.34, 1.0, 0.32], aim: [0.2, 0.8, 0.5], other: [0.26, 1.05, 0.36], otherAim: [-0.3, -0.8, 0.4], hips: [0, 0.725, 0] })
  body.arms(stone, dark, stone, [0.115, 0.105, 0.09])
  body.legs(dark, stone, [0.13, 0.11, 0.13], 0.3)
  body.shirt(stone, 0.25)
  body.pair(rock(0.17, 0.13, 0.17, 7), dark, { at: put([0.33, 1.31, 0], [0, 0, -20]), on: ['shoulder.L', 'arm.L'] })
  body.pair(gem(0.04, 0.09, 0.04), glow(LIGHTS.stone), { at: put([0.36, 1.45, 0.02], [0, 0, -20]), on: ['shoulder.L', 'arm.L'] })
  body.apron(cloth, 0.26, 0.42).belt(LEATHER, 0.272)
  body.put(rock(0.25, 0.235, 0.225, 11, 0.12), stone, { at: put([0, 1.57, 0]), on: 'head' })
  body.put(block(0.36, 0.075, 0.1, 0.02), dark, { at: put([0, 1.645, 0.175], [-10, 0, 0]), on: 'head' })
  body.pair(ball(0.045, 0.04, 0.03, 7), glow(LIGHTS.stone), { at: put([0.085, 1.575, 0.21]), on: 'head', isBare: true })
  body.put(rock(0.17, 0.11, 0.09, 5, 0.15), dark, { at: put([0, 1.42, 0.16]), on: 'head' })
  for (const [x, z, tall] of [[0, -0.02, 0.2], [0.1, -0.08, 0.13], [-0.11, -0.05, 0.15]] as const) body.put(gem(0.06, tall, 0.05), glow(LIGHTS.stone), { at: put([x, 1.8, z], [-14, 0, -x * 160]), on: 'head' })
  body.hold(lathe([[0.024, -0.12], [0.026, 0.3]], { sides: 7 }), WOOD)
  body.hold(lathe([[0.1, 0.26], [0.115, 0.3], [0.115, 0.46], [0.1, 0.5]], { sides: 10 }), flat(0xc98a45))
  body.carry(lathe([[0.024, -0.12], [0.026, 0.1]], { sides: 7 }), RED)
  return body.carry(plate([[-0.03, 0.1], [0.03, 0.1], [0.045, 0.32], [-0.045, 0.32]], 0.025), STEEL)
}

/** Martino, who repairs: no hair, great moustaches, goggles, a wrench. */
function repairer(): Toy {
  const [shirt, hair, trousers] = [flat(0xf5e6c8), flat(0x3b2a44), flat(0xe0a02c)]
  const body = new Folk(STOUT, { ...LEFT_ON_HIP, grip: [-0.33, 1.06, 0.3], aim: [-0.25, 0.9, -0.1] })
  body.arms(shirt, SKIN, LEATHER, [0.095, 0.075, 0.066])
  body.legs(trousers, BROWN, [0.125, 0.1, 0.115], 0.3)
  body.shirt(shirt, 0.21).apron(trousers, 0.222, 0.5).belt(LEATHER, 0.236)
  body.pair(trail([[0.1, 1.2, 0.2, 0.024], [0.13, 1.33, 0.06, 0.024], [0.1, 1.2, -0.19, 0.024], [0.08, 0.95, -0.19, 0.024]], { steps: 2 }), trousers, { on: ['chest', 'spine'] })
  body.face(SKIN, flat(0x4a6fd0), hair).nose(0.05)
  body.pair(trail([[0.0, 1.455, 0.24, 0.04], [0.1, 1.43, 0.23, 0.04], [0.2, 1.47, 0.17, 0.028], [0.23, 1.53, 0.15, 0.005]], { steps: 2 }), hair, { on: 'head' })
  body.put(ring(0.232, 0.024, 18, 6), LEATHER, { at: put([0, 1.69, 0.0], [72, 0, 0]), on: 'head' })
  body.pair(lathe([[0.066, 0], [0.07, 0.03], [0.055, 0.05]], { sides: 10 }), GOLD, { at: put([0.08, 1.725, 0.165], [58, 14, 0]), on: 'head' })
  body.pair(ball(0.052, 0.02, 0.052, 8), glow(0x8fe6ff), { at: put([0.082, 1.752, 0.2], [58, 14, 0]), on: 'head', isBare: true })
  body.hold(lathe([[0.034, -0.16], [0.03, 0], [0.034, 0.36]], { sides: 8 }), STEEL)
  return body.hold(plate([[-0.05, 0.3], [0.05, 0.3], [0.13, 0.42], [0.13, 0.6], [0.05, 0.62], [0.055, 0.48], [-0.055, 0.48], [-0.05, 0.62], [-0.13, 0.6], [-0.13, 0.42]], 0.07), STEEL)
}

/** By the name of their file. */
export const FOLK = {
  crafter: { toy: crafter },
  'free-crafter': { toy: freeCrafter },
  'dungeon-guide': { toy: dungeonGuide },
  merchant: { toy: merchant },
  'gate-merchant': { toy: gateMerchant },
  smuggler: { toy: smuggler },
  stableman: { toy: stableman },
  'rune-merchant': { toy: runeMerchant },
  'rune-keeper': { toy: runeKeeper },
  repairer: { toy: repairer },
}
