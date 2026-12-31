import { Beast } from './beast.ts'
import { Creature, squash, strike, sum, through, type Clip, type Point, type Pose, type Rest } from './creature.ts'
import { GOLD, IVORY, NIGHT } from './heroes.ts'
import { ball, flat, glow, lathe, plate, put, sheet, spike, trail, type Dye, type Toy } from './toy.ts'

/**
 * The moths of the lighthouse. From above they are two pairs of wings that beat:
 * the body is only where they meet. Both are written at the size of the great
 * one, and the small one is made smaller by its file.
 */

type Flat = readonly [x: number, z: number]

/** A wing lying flat, from its root: x goes out and z to the front. */
interface Wing {
  lead: readonly Flat[]
  trail: readonly Flat[]
}

interface Plan {
  /** How high the body is. */
  high: number
  fore: Wing
  hind: Wing
  /** Seconds of a beat of the wings while it stays in its place, and while it goes. */
  calm: number
  quick: number
  /** Beats in the movement `idle`. */
  beats: number
  /** Metres it goes up and down: more for who is light. */
  light: number
  death: number
  /** How long its blows are, for one of the great moth. */
  haste: number
}

const along = (line: readonly Flat[], t: number): Flat => {
  const at = Math.max(0, Math.min(1, t)) * (line.length - 1)
  const i = Math.min(line.length - 2, Math.floor(at))
  const [a, b] = [line[i]!, line[i + 1]!]
  return [a[0] + (b[0] - a[0]) * (at - i), a[1] + (b[1] - a[1]) * (at - i)]
}

const wave = (share: number, late = 0) => Math.sin((share - late) * Math.PI * 2)

/** Both pairs of wings: `up` lifts the tips, `back` sweeps them to the tail. */
const wings = (up: number, back = 0, bend = 0): Pose => ({
  'fore.1.*': [0, back, up], 'fore.2.*': [0, back * 0.3, bend], 'hind.1.*': [0, back * 0.4, up * 0.8], 'hind.2.*': [0, 0, bend],
})

/** One beat: the tips are late, and the body goes up when the wings go down. */
function flap(share: number, { wide, middle, light }: { wide: number; middle: number; light: number }): Pose {
  return sum(wings(middle + wave(share, -0.25) * wide, -4, wave(share, -0.08) * wide * 0.55), {
    '@body': [0, wave(share, 0.3) * light, 0], abdomen: [wave(share, 0.1) * 7, 0, 0], 'antenna.*': [wave(share, 0.2) * 6, 0, 0],
  })
}

const hurry = (clip: Clip, by: number): Clip =>
  clip.name === 'attack' || clip.name === 'cast' ? { ...clip, time: clip.time * by, pose: (time) => clip.pose(time / by) } : clip

function clips({ high, calm, quick, beats, light, death }: Plan): Clip[] {
  const idle = calm * beats
  const ground = -(high - 0.42)
  const flat = sum(wings(-6, 8, -5), { body: [2, 0, 8], '@body': [0, ground, 0.05], legs: [50, 0, 0], abdomen: [-8, 0, 0], 'antenna.*': [20, 0, 0], head: [16, 10, 0] })
  return [
    {
      name: 'idle', time: idle, isLoop: true,
      pose: (time) => sum(flap(time / calm, { wide: 26, middle: 14, light }), { '@body': [wave(time / idle) * light * 0.8, wave(time / idle, 0.3) * light * 0.6, 0], body: [0, 0, wave(time / idle, 0.1) * -3] }),
    },
    {
      name: 'run', time: quick * 2, isLoop: true,
      pose: (time) => sum(flap(time / quick, { wide: 40, middle: 16, light: light * 1.5 }), { body: [20, 0, wave(time / quick / 2) * 4], head: [-14, 0, 0], legs: [34, 0, 0], 'antenna.*': [-16, 0, 0] }),
    },
    strike({
      // High and still, with all of its wings open, and then a stone that falls.
      name: 'attack', time: 1.2,
      pose: through([
        [0, wings(14)],
        [0.4, sum(wings(58, -14, 16), { '@body': [0, 0.45, -0.55], body: [-34, 0, 0], head: [18, 0, 0], legs: [-40, 0, 0], abdomen: [24, 0, 0] })],
        [0.6, sum(wings(26, 52, 10), { '@body': [0, -0.62, 0.95], body: [36, 0, 0], head: [-24, 0, 0], legs: [-70, 0, 0], abdomen: [-16, 0, 0], 'antenna.*': [-30, 0, 0] })],
        [0.76, sum(wings(-14, 14, -14), { '@body': [0, -0.48, 0.75], body: [8, 0, 0], legs: [-30, 0, 0] })],
        [1.2, wings(14)],
      ]),
    }, [0.6], { more: 1.1, soft: 0.08 }),
    {
      // Upright, it beats twice towards who is in front, and stays with the wings open.
      name: 'cast', time: 1.3,
      pose: through([
        [0, wings(14)],
        [0.34, sum(wings(44, 46, 14), { '@body': [0, 0.3, -0.25], body: [-46, 0, 0], head: [34, 0, 0], legs: [-20, 0, 0], abdomen: [30, 0, 0] }, squash(-0.05))],
        [0.42, sum(wings(48, 48, 16), { '@body': [0, 0.32, -0.28], body: [-48, 0, 0], head: [34, 0, 0], legs: [-20, 0, 0], abdomen: [30, 0, 0] }, squash(-0.06))],
        [0.6, sum(wings(2, -36, -28), { '@body': [0, 0.2, 0.2], body: [-40, 0, 0], head: [26, 0, 0], legs: [-40, 0, 0], abdomen: [44, 0, 0], 'antenna.*': [-24, 0, 0] }, squash(0.08))],
        [0.86, sum(wings(36, 34, 10), { '@body': [0, 0.3, -0.15], body: [-46, 0, 0], head: [32, 0, 0], legs: [-20, 0, 0], abdomen: [28, 0, 0] })],
        [1.04, sum(wings(4, -32, -22), { '@body': [0, 0.22, 0.12], body: [-42, 0, 0], head: [28, 0, 0], legs: [-36, 0, 0], abdomen: [40, 0, 0], 'antenna.*': [-20, 0, 0] })],
        [1.3, sum(wings(12, -20, -8), { '@body': [0, 0.24, 0.02], body: [-42, 0, 0], head: [30, 0, 0], legs: [-28, 0, 0], abdomen: [34, 0, 0] })],
      ]),
    },
    {
      name: 'hit', time: 0.44,
      pose: through([
        [0, wings(14)],
        [0.09, sum(wings(50, -16, 20), { '@body': [0, 0.06, -0.34], body: [-26, 12, 14], head: [-14, 0, 0], legs: [-40, 0, 0] })],
        [0.24, sum(wings(-12, 6, -14), { '@body': [0, -0.06, -0.14], body: [8, 4, -6] })],
        [0.44, wings(14)],
      ]),
    },
    {
      // The wings stop, it turns around itself, and lies on the ground as a carpet.
      name: 'death', time: death,
      pose: (time) => through([
        [0, wings(14)],
        [0.1, sum(wings(64, -20, 24), { '@body': [0, 0.34, -0.3], body: [-40, 0, 20], legs: [-50, 0, 0], head: [-20, 0, 0] })],
        [0.26, sum(wings(30, 10, 34), { '@body': [0.2, 0.1, -0.2], body: [10, 60, -34], legs: [-30, 0, 0] })],
        [0.42, sum(wings(56, 0, 28), { '@body': [0, ground * 0.6, -0.05], body: [26, 30, 26], legs: [20, 0, 0] })],
        [0.54, sum(wings(34, 6, 40), { '@body': [0, ground - 0.06, 0.05], body: [6, 4, 10], legs: [50, 0, 0], head: [22, 0, 0] })],
        [0.63, sum(wings(-10, 8, -7), { '@body': [0, ground - 0.02, 0.05], body: [2, 0, 8], legs: [50, 0, 0], head: [10, 0, 0] })],
        [0.74, sum(flat, wings(9, 0, 7))],
        [0.85, flat],
        [1, flat],
      ])(time / death),
    },
  ]
}

const FORE: Point = [0.24, 0.2, 0.2]
const HIND: Point = [0.2, 0.1, -0.12]

class Moth extends Beast {
  private readonly plan: Plan

  constructor(plan: Plan, line: number) {
    const { high, fore, hind } = plan
    const at = ([x, y, z]: Point, [dx, dz]: Flat = [0, 0]): Point => [x + dx, high + y, z + dz]
    const middle = ({ lead, trail }: Wing, t: number): Flat => {
      const [a, b] = [along(lead, t), along(trail, t)]
      return [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
    }
    const rests: Rest[] = [
      ['root', null, [0, 0, 0]],
      ['body', 'root', [0, high, 0], [0, high, 0.3]],
      ['head', 'body', [0, high + 0.08, 0.42], [0, high + 0.1, 0.8]],
      ['antenna.L', 'head', [0.12, high + 0.28, 0.68], [0.6, high + 0.6, 1.2]],
      ['abdomen', 'body', [0, high, -0.3], [0, high - 0.2, -1.3]],
      ['legs', 'body', [0, high - 0.25, 0.1], [0, high - 0.8, 0.1]],
      ['fore.1.L', 'body', at(FORE), at(FORE, middle(fore, 0.5))],
      ['fore.2.L', 'fore.1.L', at(FORE, middle(fore, 0.5)), at(FORE, middle(fore, 1))],
      ['hind.1.L', 'body', at(HIND), at(HIND, middle(hind, 0.5))],
      ['hind.2.L', 'hind.1.L', at(HIND, middle(hind, 0.5)), at(HIND, middle(hind, 1))],
    ]
    super(new Creature({ rests, clips: clips(plan).map((clip) => hurry(clip, plan.haste)), late: { 'fore.2.L': 0.02, 'hind.1.L': 0.03, 'hind.2.L': 0.06, abdomen: 0.04, legs: 0.06, 'antenna.L': 0.05 } }), line, high)
    this.plan = plan
  }

  /** A layer of a wing. The ones over the first are smaller, and stick out of both its sides. */
  wing(name: 'fore' | 'hind', dye: Dye, [from, to]: readonly [number, number], [back, front]: readonly [number, number], thick: number, isBare = false): this {
    const { lead, trail } = this.plan[name]
    const [x, y, z] = name === 'fore' ? FORE : HIND
    return this.pair(sheet((u, v) => {
      const t = from + (to - from) * v
      const [a, b] = [along(trail, t), along(lead, t)]
      const s = back + (front - back) * ((u + 1) / 2)
      return [x + a[0] + (b[0] - a[0]) * s, this.plan.high + y + thick / 2, z + a[1] + (b[1] - a[1]) * s]
    }, 2, 2 * (Math.max(lead.length, trail.length) - 1), thick), dye, { on: ['body', `${name}.1.L`, `${name}.2.L`], isBare })
  }

  /** A false eye on a wing, seen from above and from below. It bends as the wing does. */
  eye(name: 'fore' | 'hind', [x, z]: Flat, r: number, dyes: readonly Dye[]): this {
    const root = name === 'fore' ? FORE : HIND
    dyes.forEach((dye, i) => {
      const size = r * [1, 0.76, 0.42][i]!
      this.pair(lathe([[size, -0.05 - i * 0.014], [size, 0.05 + i * 0.014]], { sides: 12 }), dye, { at: put([root[0] + x, this.plan.high + root[1], root[2] + z]), on: ['body', `${name}.1.L`, `${name}.2.L`], isBare: true })
    })
    return this
  }

  /** Two feathers on the forehead. */
  antennae(dye: Dye, long: number, wide: number): this {
    const at = put([0.12, this.plan.high + 0.26, 0.66], [70, 0, -36])
    return this.pair(plate([[-0.03, 0], [0.03, 0], [wide, long * 0.45], [wide * 0.5, long * 0.85], [0, long], [-wide * 0.5, long * 0.85], [-wide, long * 0.45]], 0.05), dye, { at, on: 'antenna.L' })
  }
}

/** The boss: a carpet with four eyes that hangs in the air. */
export function greatMoth(): Toy {
  const [night, wing, fur, plum] = [flat(0x4a3170), flat(0xc9b4e8), flat(0xfff0dc), flat(0x7d5bb0)]
  const plan: Plan = {
    high: 1.55, calm: 0.8, quick: 0.44, beats: 3, light: 0.09, death: 2.2, haste: 1,
    fore: {
      lead: [[0, 0.16], [0.6, 0.62], [1.2, 0.98], [1.8, 1.12], [2.3, 0.86]],
      trail: [[0, -0.24], [0.62, -0.46], [1.24, -0.5], [1.84, -0.42], [2.24, 0.14]],
    },
    hind: {
      lead: [[0, 0.1], [0.6, 0.02], [1.15, -0.28], [1.4, -0.85]],
      trail: [[0, -0.34], [0.16, -0.95], [0.36, -1.62], [0.88, -1.6]],
    },
  }
  const toy = new Moth(plan, 0.02)
  const y = plan.high
  toy.wing('hind', night, [0, 1], [0, 1], 0.05)
  toy.wing('hind', plum, [0.05, 0.86], [0.14, 0.86], 0.08, true)
  toy.wing('fore', night, [0, 1], [0, 1], 0.05)
  toy.wing('fore', wing, [0.05, 0.9], [0.16, 0.88], 0.085, true)
  toy.eye('fore', [1.3, 0.32], 0.4, [fur, glow(0xff7a22), NIGHT])
  toy.eye('hind', [0.8, -0.66], 0.24, [fur, glow(0xff7a22), NIGHT])
  // Gold along the border.
  for (const [x, z] of [[2.28, 0.62], [2.12, 0.0], [1.76, -0.32], [1.24, -0.4], [0.74, -0.37]] as const) {
    toy.pair(ball(0.075, 0.05, 0.075, 6), GOLD, { at: put([FORE[0] + x, y + FORE[1], FORE[2] + z]), on: ['body', 'fore.1.L', 'fore.2.L'], isBare: true })
  }
  // Rings of gold and night, down to a point.
  for (const [z, r, dye] of [[-0.42, 0.29, plum], [-0.62, 0.275, GOLD], [-0.82, 0.25, night], [-1.0, 0.215, GOLD], [-1.17, 0.17, night], [-1.31, 0.11, GOLD]] as const) {
    toy.put(ball(r, r * 0.95, 0.15, 9), dye, { at: put([0, y - 0.02 + (z + 0.4) * 0.2, z], [-10, 0, 0]), on: 'abdomen' })
  }
  toy.put(ball(0.36, 0.34, 0.46, 11), fur, { at: put([0, y + 0.06, 0.02]), on: 'body' })
  // A collar of fur, as wide as the shoulders of a king.
  for (let i = 0; i < 11; i++) {
    toy.put(spike(0.13, 0.4, 5), fur, { at: [put([0, y + 0.08, 0.3], [0, 0, i * (360 / 11)]), put([0, 0.2, 0], [-38, 0, 0], [1, 1, 0.7])], on: 'body' })
  }
  toy.put(ball(0.27, 0.24, 0.25, 10), night, { at: put([0, y + 0.1, 0.6]), on: 'head' })
  toy.pair(ball(0.15, 0.17, 0.13, 9), glow(0xff7a22), { at: put([0.19, y + 0.17, 0.7], [0, 30, 0]), on: 'head' })
  toy.pair(ball(0.045, 0.05, 0.03, 5), glow(0xffe9a0), { at: put([0.2, y + 0.27, 0.8]), on: 'head', isBare: true })
  toy.antennae(GOLD, 0.95, 0.15)
  for (const [z, out] of [[0.26, 0.34], [0, 0.4]] as const) {
    toy.pair(trail([[0.14, y - 0.2, z, 0.06], [out, y - 0.38, z + 0.12, 0.05], [out * 0.8, y - 0.72, z + 0.2, 0.012]], { sides: 5 }), night, { on: 'legs' })
  }
  return toy
}

/** The small ones: a ball of fur, two large eyes, wings too short for it. */
export function moth(): Toy {
  const [brown, sand, fur] = [flat(0x8a4f3c), flat(0xf0bb78), flat(0xfff0d6)]
  const plan: Plan = {
    high: 2.75, calm: 0.2, quick: 0.18, beats: 8, light: 0.16, death: 0.9, haste: 2 / 3,
    fore: { lead: [[0, 0.2], [0.6, 0.72], [1.2, 0.95], [1.62, 0.66]], trail: [[0, -0.24], [0.6, -0.5], [1.2, -0.5], [1.58, 0.04]] },
    hind: { lead: [[0, 0.06], [0.55, -0.04], [1.0, -0.42]], trail: [[0, -0.3], [0.3, -0.85], [0.78, -0.98]] },
  }
  const toy = new Moth(plan, 0.038)
  const y = plan.high
  toy.wing('hind', brown, [0, 1], [0, 1], 0.07)
  toy.wing('hind', sand, [0.1, 0.8], [0.2, 0.8], 0.11, true)
  toy.wing('fore', brown, [0, 1], [0, 1], 0.07)
  toy.wing('fore', sand, [0.06, 0.86], [0.18, 0.84], 0.11, true)
  toy.eye('fore', [0.98, 0.26], 0.27, [brown, fur])
  toy.put(ball(0.34, 0.32, 0.46, 8), sand, { at: put([0, y - 0.1, -0.55], [-16, 0, 0]), on: 'abdomen' })
  toy.put(ball(0.45, 0.42, 0.42, 9), fur, { at: put([0, y, 0.02]), on: 'body' })
  for (let i = 0; i < 7; i++) {
    toy.put(spike(0.16, 0.36, 4), fur, { at: [put([0, y + 0.02, 0.24], [0, 0, i * (360 / 7)]), put([0, 0.26, 0], [-32, 0, 0])], on: 'body' })
  }
  toy.put(ball(0.36, 0.32, 0.3, 9), brown, { at: put([0, y + 0.1, 0.55]), on: 'head' })
  toy.pair(ball(0.17, 0.2, 0.12, 8), NIGHT, { at: put([0.2, y + 0.16, 0.76], [-8, 24, 0]), on: 'head' })
  toy.pair(ball(0.055, 0.065, 0.04, 5), IVORY, { at: put([0.19, y + 0.26, 0.87]), on: 'head', isBare: true })
  toy.antennae(sand, 0.8, 0.15)
  toy.pair(trail([[0.16, y - 0.3, 0.2, 0.07], [0.24, y - 0.68, 0.3, 0.02]], { sides: 4 }), brown, { on: 'legs' })
  return toy
}
