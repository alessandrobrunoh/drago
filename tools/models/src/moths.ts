import type { Group, Vector3 } from 'three'
import { FORE, GREAT, HIND, SMALL, greatMoth as greatShape, smallMoth as smallShape } from '../sculptures/moth.js'
import { Creature, squash, strike, sum, through, type Clip, type Point, type Pose, type Rest } from './creature.ts'
import type { Model } from './sculpted.ts'
import { held, shared, sideOf, type Hold } from './tissue.ts'

/**
 * The moths of the lighthouse. From above they are two pairs of wings that beat:
 * the body is only where they meet. Both are written at the size of the great
 * one, and the small one is made smaller by its file.
 */

/** `[x, z]` */
type Flat = readonly number[]

interface Plan {
  /** How high the body is. */
  high: number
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
  return [0, 1].map((e) => a[e]! + (b[e]! - a[e]!) * (at - i))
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

function winged(make: () => Group, { fore, hind }: typeof GREAT, plan: Plan, triangles: number): () => Model {
  const { high } = plan
  const at = ([x, y, z]: Flat, [dx, dz]: Flat = [0, 0]): Point => [x! + dx!, high + y!, z! + dz!]
  const middle = ({ lead, trail }: typeof GREAT.fore, t: number): Flat => {
    const [a, b] = [along(lead, t), along(trail, t)]
    return [(a[0]! + b[0]!) / 2, (a[1]! + b[1]!) / 2]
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
  const rig = new Creature({
    rests, clips: clips(plan).map((clip) => hurry(clip, plan.haste)),
    late: { 'fore.2.L': 0.02, 'hind.1.L': 0.03, 'hind.2.L': 0.06, abdomen: 0.04, legs: 0.06, 'antenna.L': 0.05 },
  })
  /** A wing bends across its bones: what counts is how far a point is from its root, not which bone is nearer. */
  const wing = (name: string, side: string, point: Vector3): Hold => {
    const [from, to] = rig.segment(`${name}.1.${side}`)
    const along = to.sub(from)
    const t = point.clone().sub(from).dot(along) / along.lengthSq()
    const [out, root] = [shared('one', 'two', (t - 0.7) / 0.6), shared('body', 'wing', (t + 0.12) / 0.25)]
    return { body: root.body!, [`${name}.1.${side}`]: root.wing! * out.one!, [`${name}.2.${side}`]: root.wing! * out.two! }
  }
  return held(make, {
    rig, triangles,
    kinds: { eyes: 'metal', glowEyes: 'glow', glowFore: 'glow', glowHind: 'glow' },
    whole: ['spotFore', 'spotHind', 'glowFore', 'glowHind'],
    hold(part, point) {
      const side = sideOf(point)
      if (part.endsWith('ore')) return wing('fore', side, point)
      if (part.endsWith('ind')) return wing('hind', side, point)
      if (part === 'abdomen') return shared('body', 'abdomen', (-0.16 - point.z) / 0.3)
      if (part === 'antennae') return { [`antenna.${side}`]: 1 }
      if (part === 'legs') return shared('body', 'legs', (high - 0.15 - point.y) / 0.18)
      return part === 'thorax' || part === 'fur' ? { body: 1 } : { head: 1 }
    },
  })
}

/** The boss: a carpet with four eyes that hangs in the air. */
export const greatMoth = winged(greatShape, GREAT, { high: GREAT.high, calm: 0.8, quick: 0.44, beats: 3, light: 0.09, death: 2.2, haste: 1 }, 12_000)

/** The small ones, that come many together. */
export const moth = winged(smallShape, SMALL, { high: SMALL.high, calm: 0.2, quick: 0.18, beats: 8, light: 0.16, death: 0.9, haste: 2 / 3 }, 4500)
