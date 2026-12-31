import { heart as heartShape, RIBS, way } from '../sculptures/heart.js'
import { Creature, sum, through, type Clip, type Pose, type Rest } from './creature.ts'
import { held, shared, sideOf } from './tissue.ts'

/**
 * What is left alive of the mother of Vharok: a heart as large as a cart, in a cage
 * of ribs, with a fire inside. It never goes away from its place.
 */

const RESTS: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['heart', 'root', [0, 0.35, 0], [0, 1.7, 0]],
  ['top', 'heart', [0, 1.8, 0], [0, 2.2, 0]],
  ['aorta', 'top', [0, 2.15, -0.1], [-0.3, 2.9, -0.1]],
  ['lobe.L', 'heart', [0.5, 1.85, 0.1], [0.85, 2.1, 0.1]],
  ...RIBS.map((angle, i): Rest => [`rib.${i + 1}.L`, 'root', way(angle, 1.5, 0), way(angle, 1.5, 2)]),
]

/** Larger or smaller, all of it: the top is late, and the lobes do the contrary. */
const swell = (by: number, tall = by * 0.7): Pose => ({ '*heart': [by, tall, by], '*lobe.*': [-by * 0.5, -by * 0.5, -by * 0.5], '*aorta': [by * 0.8, by * 0.3, by * 0.8] })

/** The ribs fall outwards by so many degrees. */
const open = (by: number): Pose => Object.fromEntries(RIBS.map((angle, i) => {
  const k = (angle * Math.PI) / 180
  return [`rib.${i + 1}.*`, [Math.cos(k) * by, 0, -Math.sin(k) * by]]
}))

/** Two knocks, as a true heart: a strong one and its echo. */
const beating: Clip['pose'] = (time) => {
  const knock = (at: number, long: number) => {
    const t = (time - at) / long
    return t < 0 || t > 1 ? 0 : Math.sin(Math.PI * t ** 0.55) * (1 - t * 0.3)
  }
  const by = knock(0.05, 0.42) * 0.13 + knock(0.42, 0.5) * 0.075
  return sum(swell(by - 0.03), open(by * 22), { aorta: [0, 0, -by * 60] })
}

const CLIPS: readonly Clip[] = [
  { name: 'idle', time: 1.2, isLoop: true, pose: beating },
  { name: 'run', time: 1.2, isLoop: true, pose: beating },
  {
    // It squeezes itself, and embers come out of its open vessel.
    name: 'attack', time: 1,
    pose: through([
      [0, swell(-0.03)],
      [0.26, sum(swell(0.16, 0.02), { aorta: [-14, 0, 22], '@top': [0, -0.08, 0] })],
      [0.42, sum(swell(-0.17, 0.1), { aorta: [14, 0, -34], '*aorta': [0.4, 0.5, 0.4], '@top': [0, 0.1, 0] }, open(3))],
      [0.6, sum(swell(0.06), { aorta: [0, 0, 8] })],
      [1, swell(-0.03)],
    ]),
  },
  {
    // It fills with fire until the ribs cannot hold it, and then the wave goes.
    name: 'cast', time: 2.1,
    pose: (time) => {
      const tremble = time > 0.7 && time < 1.34 ? Math.sin(time * 74) * 0.016 * ((time - 0.7) / 0.6) : 0
      return sum(through([
        [0, swell(-0.03)],
        [0.16, swell(-0.12)],
        [0.5, sum(swell(0.12), open(4))],
        [0.7, sum(swell(0.09), open(3))],
        [1.02, sum(swell(0.25), open(9), { aorta: [0, 0, 10] })],
        [1.32, sum(swell(0.34, 0.2), open(14), { aorta: [0, 0, 18] })],
        [1.4, sum(swell(-0.22, -0.1), open(-7), { aorta: [0, 0, -36], '*root': [0.05, -0.03, 0.05] })],
        [1.56, sum(swell(0.18), open(6), { aorta: [0, 0, 14] })],
        [1.8, swell(-0.09)],
        [2.1, swell(-0.03)],
      ])(time), { '@heart': [tremble, 0, -tremble], '*heart': [tremble, tremble, tremble] })
    },
  },
  {
    name: 'hit', time: 0.45,
    pose: through([
      [0, swell(-0.03)],
      [0.08, sum(swell(-0.12, 0.02), { heart: [-7, 0, 5], top: [-8, 0, 5], aorta: [-14, 0, 12] }, open(3))],
      [0.22, sum(swell(0.06), { heart: [3, 0, -2], top: [4, 0, -2] })],
      [0.45, swell(-0.03)],
    ]),
  },
  {
    // Three beats without order, one that opens the cage, and it falls on itself.
    name: 'death', time: 2.4,
    pose: through([
      [0, swell(-0.03)],
      [0.14, sum(swell(0.2), open(5), { heart: [0, 0, 5] })],
      [0.28, sum(swell(-0.12), { heart: [0, 0, -5] })],
      [0.42, sum(swell(0.26), open(8), { heart: [4, 0, -4] })],
      [0.56, sum(swell(-0.1), open(3), { heart: [-4, 0, 4] })],
      [0.86, sum(swell(0.42, 0.26), open(18), { aorta: [0, 0, 24] })],
      [1.0, sum(swell(-0.2, -0.24), open(26), { aorta: [20, 0, -40] })],
      [1.3, sum(swell(0.08, -0.44), open(56), { heart: [4, 0, -6], aorta: [20, 0, 34], '*lobe.*': [0, -0.2, 0] })],
      [1.5, sum(swell(0.14, -0.5), open(70), { heart: [5, 0, -8], aorta: [24, 0, 46], '*lobe.*': [0, -0.2, 0] })],
      [1.64, sum(swell(0.11, -0.46), open(63), { heart: [5, 0, -8], aorta: [24, 0, 42], '*lobe.*': [0, -0.2, 0] })],
      [1.85, sum(swell(0.15, -0.56), open(70), { heart: [6, 0, -9], aorta: [26, 0, 50], '*lobe.*': [0, -0.2, 0] })],
      [2.4, sum(swell(0.16, -0.6), open(70), { heart: [6, 0, -9], aorta: [26, 0, 52], '*lobe.*': [0, -0.2, 0] })],
    ]),
  },
]

export const heart = held(heartShape, {
  rig: new Creature({ rests: RESTS, clips: CLIPS, late: { top: 0.03, aorta: 0.06, 'lobe.L': 0.05 } }),
  triangles: 12_000,
  kinds: { muscle: 'skin', lobes: 'skin', vessels: 'skin', stumps: 'skin', roots: 'skin', ribs: 'stone' },
  hold(part, at) {
    if (part === 'roots') return { root: 1 }
    if (part === 'lobes') return { [`lobe.${sideOf(at)}`]: 1 }
    if (part === 'ribs') {
      const angle = (Math.atan2(Math.abs(at.x), at.z) * 180) / Math.PI
      const [near] = RIBS.map((rib, i) => [Math.abs(rib - angle), i + 1] as const).sort(([a], [b]) => a - b)
      return { [`rib.${near![1]}.${sideOf(at)}`]: 1 }
    }
    if (part === 'vessels' || at.y > 2.45) return shared('top', 'aorta', (at.y - 2.05) / 0.5)
    return part === 'stumps' ? { top: 1 } : shared('heart', 'top', (at.y - 1.5) / 0.55)
  },
})
