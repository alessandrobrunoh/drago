import { Matrix4, type BufferGeometry } from 'three'
import { FACELESS_CLIPS, KEEPER_CLIPS, SNUFFER_CLIPS } from './dweller-clips.ts'
import { folkRig, type Folk } from './goblin-clips.ts'
import { Body, DARK_STEEL, GOLD, IVORY, LEATHER, NIGHT, STEEL, WHITE } from './heroes.ts'
import { HEAVY, LIGHT } from './human.ts'
import type { Rig } from './rig.ts'
import { ball, block, flat, gem, glow, lathe, plate, put, ring, sheet, spike, trail, type Dye, type Toy } from './toy.ts'

/** The people of the dungeons, on the bones of a character: each has a hat that nobody else wears. */

/** A body like the ones of the heroes, with only six movements, all its own. */
class Dweller extends Body {
  private readonly moves: Rig
  private readonly held: Matrix4

  constructor(folk: Folk, line = 0.014) {
    super(folk.build, line)
    this.moves = folkRig(folk)
    this.held = this.human.skeleton().bones.get('weapon')!.matrixWorld.clone()
  }

  override get rig(): Rig {
    return this.moves
  }

  /** In the right hand: it stands along y, and its front is towards +x. */
  hold(shape: BufferGeometry, dye: Dye, at = new Matrix4(), isBare = false): this {
    return this.put(shape, dye, { at: [this.held, at], on: 'weapon', isBare })
  }
}

const SKIRT = ['hips', 'thigh.L', 'thigh.R', 'calf.L', 'calf.R']

/** Yellow from the hat to the knees, a cloth on his eyes, and the anchor of a ship. */
export function keeper(): Toy {
  const [oilskin, beard] = [flat(0xf2b42c), flat(0xd9dfee)]
  const body = new Dweller({ build: HEAVY, clips: KEEPER_CLIPS, blows: { attack: 0.5, cast: 0.5 }, larger: { 'hand.L': 1.35, 'hand.R': 1.35 } })
  body.arms(oilskin, oilskin, LEATHER, [0.115, 0.1, 0.08])
  body.legs(oilskin, NIGHT, [0.12, 0.1, 0.125], 0.3)
  body.put(lathe([[0.4, 0.3], [0.4, 0.34], [0.33, 0.62], [0.29, 0.84], [0.35, 1.12], [0.31, 1.28], [0.15, 1.4]], { sides: 11, deep: 0.86 }), oilskin, { on: [...SKIRT, 'spine', 'chest'] })
  body.put(lathe([[0.31, 0.77], [0.31, 0.86]], { sides: 11, deep: 0.9 }), LEATHER, { on: ['hips', 'spine'] })
  // The last light he has, on the side where he does not see it.
  const lamp = put([0.42, 0.64, 0.1], [0, 20, -8], 1.25)
  body.put(lathe([[0.085, -0.13], [0.085, -0.08]], { sides: 6 }), DARK_STEEL, { at: lamp, on: 'hips' })
  body.put(lathe([[0.075, -0.08], [0.075, 0.06]], { sides: 6 }), glow(0xffd860), { at: lamp, on: 'hips' })
  body.put(lathe([[0.1, 0.06], [0.02, 0.15]], { sides: 6 }), DARK_STEEL, { at: lamp, on: 'hips' })

  const skin = flat(0xe39a76)
  body.put(ball(0.215, 0.235, 0.205, 9), skin, { at: put([0, 1.55, 0.02]), on: 'head' })
  body.put(trail([[0, 1.4, 0.1, 0.17], [0, 1.3, 0.2, 0.17], [0, 1.14, 0.28, 0.1], [0, 1.02, 0.3, 0.01]], { sides: 6, wide: 1.15 }), beard, { on: ['head'] })
  body.put(ball(0.06, 0.055, 0.075, 6), skin, { at: put([0, 1.475, 0.27]), on: 'head' })
  // The bandage is the brightest thing of him, with its two ends behind.
  body.put(lathe([[0.236, 1.555], [0.24, 1.72]], { sides: 10 }), WHITE, { at: put([0, 0, 0.022]), on: 'head' })
  body.pair(plate([[0, 0], [0.05, -0.02], [0.13, -0.3], [0.05, -0.27]], 0.03, { cut: 0 }), WHITE, { at: put([0.02, 1.62, -0.24], [14, 0, 0]), on: 'head' })
  // The hat of who goes in the rain: thrown back, long on the neck.
  const hat = put([0, 1.74, -0.075], [-27, 0, 3])
  body.put(lathe([[0.23, -0.01], [0.36, -0.07], [0.37, -0.03], [0.24, 0.05]], { sides: 12, edge: 70 }), oilskin, { at: [hat, put([0, 0, -0.06], [0, 0, 0], [1, 1, 1.2])], on: 'head' })
  body.put(lathe([[0.245, 0], [0.235, 0.12], [0.16, 0.21], [0.001, 0.24]], { sides: 9, edge: 60 }), oilskin, { at: hat, on: 'head' })

  body.hold(trail([[0, -0.52, 0, 0.034], [0, 0.95, 0, 0.044]], { sides: 5 }), DARK_STEEL)
  body.hold(ring(0.085, 0.028, 7, 4), STEEL, put([0, -0.6, 0]))
  body.hold(block(0.42, 0.075, 0.075), LEATHER, put([0, 0.42, 0]))
  for (const side of [0, 180]) {
    const turn = put([0, 0, 0], [0, side, 0])
    body.hold(trail([[-0.02, 1.02, 0, 0.085], [0.2, 0.95, 0, 0.075], [0.36, 0.78, 0, 0.055], [0.4, 0.62, 0, 0.03]], { sides: 5 }), STEEL, turn)
    body.hold(plate([[0.24, 0.66], [0.4, 0.46], [0.52, 0.72], [0.4, 0.7]], 0.09, { cut: 0 }), STEEL, turn)
  }
  return body
}

/** Thin, in rags, under a snuffer as large as himself: only two eyes come out of it. */
export function snuffer(): Toy {
  const [rag, dark, brass] = [flat(0x6a4a9c), flat(0x3b2a63), flat(0xf0b03a)]
  const body = new Dweller({ build: { ...LIGHT, shoulders: 0.19 }, clips: SNUFFER_CLIPS, blows: { attack: 0.42, cast: 0.46 } })
  body.arms(rag, dark, flat(0xb9a8dc), [0.066, 0.055, 0.045])
  body.legs(rag, dark, [0.08, 0.06, 0.075], 0.2)
  body.put(lathe([[0.27, 0.4], [0.25, 0.52], [0.17, 0.86], [0.2, 1.12], [0.17, 1.28], [0.08, 1.36]], { sides: 9, deep: 0.88 }), rag, { on: [...SKIRT.slice(0, 3), 'spine', 'chest'] })
  // The rags end in points, all of a different length.
  for (let i = 0; i < 7; i++) {
    const tall = [0.27, 0.19, 0.24, 0.16, 0.28, 0.2, 0.23][i]!
    body.put(spike(0.115, tall, 4), i % 2 ? dark : rag, { at: [put([0, 0.47, 0], [0, i * (360 / 7) + 12, 0]), put([0, 0, 0.2], [168, 0, 0], [1, 1, 0.4])], on: SKIRT })
  }
  body.put(ring(0.15, 0.06, 10, 5), dark, { at: put([0, 1.32, 0], [84, 0, 0]), on: 'chest' })
  // The dark under the bell, and who lives in it.
  body.put(ball(0.21, 0.2, 0.2, 8), NIGHT, { at: put([0, 1.5, 0.01]), on: 'head' })
  body.pair(ball(0.062, 0.052, 0.03, 7), glow(0xfff07a), { at: put([0.088, 1.5, 0.19], [-6, 22, 14]), on: 'head', isBare: true })
  const hat = put([0, 1.6, -0.05], [-19, 0, 4])
  body.put(lathe([[0.35, -0.02], [0.37, 0.02], [0.3, 0.1], [0.2, 0.36], [0.075, 0.62], [0.06, 0.66]], { sides: 12, edge: 35 }), brass, { at: hat, on: 'head' })
  body.put(ring(0.07, 0.026, 8, 4), brass, { at: [hat, put([0, 0.73, 0])], on: 'head' })

  body.hold(trail([[0, -0.7, 0, 0.026], [0, 0.9, 0, 0.03], [0.05, 1.05, 0, 0.032], [0.2, 1.08, 0, 0.03]], { sides: 5 }), LEATHER)
  // Its bell opens to the front, and down when the pole is lowered.
  body.hold(lathe([[0.05, -0.12], [0.075, 0], [0.19, 0.24], [0.2, 0.28]], { sides: 9, edge: 35 }), brass, put([0.24, 1.08, 0], [0, 0, -90]))
  body.hold(lathe([[0.16, 0], [0.16, 0.012]], { sides: 9 }), NIGHT, put([0.515, 1.08, 0], [0, 0, -90]), true)
  return body
}

/** For the ball: a cloak like a curtain, a hat with three points, and nothing under it. */
export function faceless(): Toy {
  const [coat, velvet, lining, blank] = [flat(0xa8326e), flat(0x2f2350), flat(0xe0304a), flat(0xfbf8ff)]
  const up = 0.12
  const body = new Dweller({ build: { shoulders: 0.225, thighs: 0.1, low: -up }, clips: FACELESS_CLIPS, blows: { attack: 0.32, cast: 0.5 }, larger: { 'hand.L': 1.2, 'hand.R': 1.2 } })
  body.arms(coat, coat, WHITE, [0.076, 0.062, 0.05])
  body.cuff(GOLD, [0.03, 0.16], [0.07, 0.115])
  body.cuff(WHITE, [0.15, 0.25], [0.07, 0.1])
  body.legs(IVORY, velvet, [0.092, 0.075, 0.082], 0.46, GOLD)
  body.put(lathe([[0.17, 0.8], [0.175, 0.88], [0.135, 1.03], [0.175, 1.22], [0.205, 1.34], [0.15, 1.44], [0.075, 1.5]], { sides: 12, deep: 0.78 }), coat, { on: ['hips', 'spine', 'chest'] })
  // A waistcoat of gold, and lace at the throat.
  body.put(plate([[-0.07, 1.4], [0.07, 1.4], [0.085, 1.08], [0.1, 0.86], [0, 0.78], [-0.1, 0.86], [-0.085, 1.08]], 0.06), GOLD, { at: put([0, 0, 0.142]), on: ['hips', 'spine', 'chest'] })
  for (const [y, wide] of [[1.42, 0.1], [1.34, 0.08], [1.26, 0.055]] as const) {
    body.put(ball(wide, 0.05, 0.05, 7), WHITE, { at: put([0, y, 0.165 + (1.42 - y) * 0.2], [-20, 0, 0]), on: 'chest' })
  }
  // The coat opens on the legs and has two long tails.
  body.pair(sheet((u, t) => {
    const angle = 1.75 + u * 1.25
    const r = 0.165 + 0.17 * t
    return [Math.sin(angle) * r, 0.95 - (0.36 + 0.14 * (u + 1)) * t, Math.cos(angle) * r * 0.9]
  }, 6, 4, 0.02), coat, { on: ['hips', 'thigh.L', 'calf.L'] })

  // The cloak goes around the shoulders and down to the heels, dark outside and red inside.
  const cloak = (inside: number) => sheet((u, t) => {
    const angle = Math.PI + u * (1.75 - 0.75 * t)
    const r = 0.235 + 0.3 * t ** 0.8 + 0.045 * Math.cos(u * 12) * t - inside
    return [Math.sin(angle) * r, 1.47 - 1.33 * t - 0.12 * (1 - t) * Math.abs(u) ** 2, Math.cos(angle) * r * (0.8 + 0.25 * t) - 0.03]
  }, 14, 7, 0.02)
  body.put(cloak(0), velvet, { on: ['chest', 'cape.1', 'cape.2', 'cape.3'] })
  body.put(cloak(0.03), lining, { on: ['chest', 'cape.1', 'cape.2', 'cape.3'], isBare: true })
  // A collar that stands as high as the ears.
  const collar = (inside: number) => sheet((u, t) => {
    const angle = Math.PI + u * 1.9
    const r = 0.15 + 0.13 * t - inside
    return [Math.sin(angle) * r, 1.42 + (0.17 + 0.1 * Math.abs(u)) * t, Math.cos(angle) * r * 0.95]
  }, 8, 2, 0.02)
  body.put(collar(0), velvet, { on: 'chest' })
  body.put(collar(0.025), lining, { on: 'chest', isBare: true })
  body.put(gem(0.05, 0.06, 0.035), glow(0x7ae8ff), { at: put([0, 1.46, 0.18]), on: 'chest' })

  // An egg of porcelain: who looks for eyes does not find them.
  body.put(ball(0.185, 0.235, 0.18, 14), blank, { at: put([0, 1.67, 0.03]), on: 'head' })
  body.put(trail([[0, 1.72, -0.12, 0.11], [0, 1.56, -0.19, 0.08], [0, 1.42, -0.21, 0.05], [0, 1.34, -0.23, 0.004]], { sides: 7 }), velvet, { on: 'head' })
  // Three sides that go up make a hat with three points, one of them on the forehead.
  const hat = put([0, 1.83, -0.05], [20, 180, 5])
  body.put(lathe([[0.33, -0.01], [0.46, 0.03], [0.5, 0.16], [0.45, 0.16], [0.4, 0.05]], { sides: 3, edge: 20 }), velvet, { at: hat, on: 'head' })
  for (const turn of [0, 120, 240]) {
    // Low in the middle of each side, high at the points.
    body.put(trail([[-0.42, 0.17, 0.24, 0.032], [0, 0.155, 0.24, 0.026], [0.42, 0.17, 0.24, 0.032]], { sides: 5 }), GOLD, { at: [hat, put([0, 0, 0], [0, turn, 0])], on: 'head' })
  }
  body.put(ball(0.17, 0.2, 0.17, 9), velvet, { at: [hat, put([0, 0.06, 0])], on: 'head' })
  // The feather, the only thing of it that one sees from far away.
  body.put(trail([[0.16, 1.94, 0.1, 0.03], [0.22, 2.14, 0.0, 0.085], [0.24, 2.2, -0.2, 0.11], [0.22, 2.1, -0.42, 0.09], [0.18, 1.92, -0.56, 0.006]], { sides: 6, steps: 2, wide: 0.5 }), lining, { on: 'head' })

  body.hold(trail([[0, -0.14, 0, 0.03], [0, 0.08, 0, 0.026]], { sides: 6 }), velvet)
  body.hold(ball(0.042, 0.042, 0.042, 6), GOLD, put([0, -0.17, 0]))
  body.hold(lathe([[0.05, 0.12], [0.115, 0.06], [0.12, 0.075], [0.04, 0.14]], { sides: 9 }), GOLD)
  body.hold(trail([[0.04, -0.13, 0, 0.014], [0.12, -0.04, 0, 0.018], [0.1, 0.07, 0, 0.018]], { sides: 5 }), GOLD)
  body.hold(plate([[-0.032, 0.1], [0.032, 0.1], [0.024, 1.0], [0, 1.22], [-0.024, 1.0]], 0.032, { cut: 0.012 }), glow(0xbdf3ff))
  return body
}
