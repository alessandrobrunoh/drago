import { Beast } from './beast.ts'
import { Creature, sum, through, type Clip, type Pose, type Rest } from './creature.ts'
import { IVORY, NIGHT } from './heroes.ts'
import { ball, flat, glow, lathe, put, ring, trail, type Knot, type Toy } from './toy.ts'

/**
 * What is left alive of the mother of Vharok: a heart as large as a cart, in a cage
 * of ribs, with a fire inside. It never goes away from its place.
 */

/** Where the ribs come out of the floor, in degrees from the front. The front is open. */
const RIBS = [52, 98, 144] as const
const way = (degrees: number, far: number, y: number): [number, number, number] => {
  const angle = (degrees * Math.PI) / 180
  return [Math.sin(angle) * far, y, Math.cos(angle) * far]
}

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

/** Its outline, from the point to the top. */
const SIDE = [[0.24, 0.2], [0.62, 0.42], [0.98, 0.95], [1.1, 1.45], [0.98, 1.9], [0.62, 2.18], [0.25, 2.28]] as const

/** A point of the skin, `out` metres over it. */
function skin(degrees: number, y: number, out: number): [number, number, number] {
  const next = Math.max(1, SIDE.findIndex(([, high]) => high >= y))
  const [[r0, y0], [r1, y1]] = [SIDE[next - 1]!, SIDE[next]!]
  const [x, , z] = way(degrees, r0 + ((r1 - r0) * (y - y0)) / (y1 - y0) + out, 0)
  return [x, y, z * 0.92]
}

export function heart(): Toy {
  const [muscle, pale, vessel] = [flat(0xe0383f), flat(0xf4706a), flat(0x86264f)]
  const [fire, hot] = [glow(0xff8a24), glow(0xffe070)]
  const toy = new Beast(new Creature({ rests: RESTS, clips: CLIPS, late: { top: 0.03, aorta: 0.06, 'lobe.L': 0.05 } }), 0.022, 1.9)
  const flesh = ['heart', 'top']
  toy.put(lathe(SIDE, { sides: 14, deep: 0.92, edge: 60 }), muscle, { on: flesh })
  toy.pair(ball(0.52, 0.42, 0.5, 11), pale, { at: put([0.62, 1.98, 0.12], [0, 0, -24]), on: 'lobe.L' })

  // The fire is seen where the muscle opens, one large window in front and a small one on each side.
  const window = (degrees: number, y: number, wide: number, tall: number) => {
    const at = put(skin(degrees, y, -0.09), [-4, degrees, 0])
    toy.put(ball(wide, tall, 0.2, 10), fire, { at, on: flesh })
    toy.put(ball(wide * 0.58, tall * 0.62, 0.05, 8), hot, { at: [at, put([0, -tall * 0.05, 0.18])], on: flesh, isBare: true })
  }
  window(4, 1.28, 0.46, 0.56)
  window(118, 1.35, 0.24, 0.36)
  window(-112, 1.2, 0.26, 0.34)
  // The large one has a lip, as the mouth of an oven.
  toy.put(ring(0.44, 0.1, 12, 6), vessel, { at: put(skin(4, 1.28, 0.02), [-4, 4, 8], [1, 1.22, 1]), on: flesh })

  // Vessels that hold it like fingers.
  for (const [start, turn, r] of [[48, 26, 0.1], [-46, -34, 0.095], [82, 40, 0.085], [160, -30, 0.1], [-150, 34, 0.09], [-88, -20, 0.08]] as const) {
    const at = (t: number, y: number, k: number): Knot => [...skin(start + turn * t, y, r * 0.15), r * k]
    toy.put(trail([at(0, 2.12, 1.1), at(0.25, 1.75, 1), at(0.7, 1.35, 0.8), at(0.75, 0.95, 0.6), at(1.1, 0.55, 0.08)], { sides: 6, steps: 2 }), vessel, { on: flesh })
  }

  // The large vessel goes up and turns, cut and still open.
  toy.put(trail([[0.05, 2.05, -0.12, 0.36], [0.08, 2.45, -0.14, 0.31], [-0.06, 2.86, -0.12, 0.29], [-0.44, 3.02, -0.04, 0.27], [-0.8, 2.82, 0.06, 0.27]], { sides: 10, steps: 2 }), vessel, { on: ['top', 'aorta'] })
  const mouth = put([-0.84, 2.78, 0.07], [36, -84, 0])
  toy.put(ring(0.24, 0.075, 12, 6), pale, { at: mouth, on: 'aorta' })
  toy.put(ball(0.21, 0.21, 0.05, 9), fire, { at: mouth, on: 'aorta', isBare: true })
  for (const [x, z, lean] of [[0.42, -0.24, -28], [-0.36, -0.4, 22]] as const) {
    const stub = put([x, 2.1, z], [-14, 0, lean])
    toy.put(lathe([[0.2, 0], [0.17, 0.42], [0.21, 0.5], [0.2, 0.56]], { sides: 9 }), pale, { at: stub, on: 'top' })
    toy.put(lathe([[0.13, 0.555], [0.13, 0.575]], { sides: 9 }), NIGHT, { at: stub, on: 'top', isBare: true })
  }

  // The ribs of the mother, that close over it like a hand.
  RIBS.forEach((angle, i) => {
    const tall = [0.86, 1, 0.94][i]!
    const at = (far: number, y: number, r: number): Knot => [...way(angle, far, y * tall), r]
    toy.pair(trail([at(1.42, -0.1, 0.17), at(1.74, 0.6, 0.15), at(1.78, 1.35, 0.13), at(1.5, 2.1, 0.105), at(0.98, 2.62, 0.02)], { sides: 6, steps: 2 }), IVORY, { on: `rib.${i + 1}.L` })
  })
  // Its roots, on the floor where the ribs are not.
  for (const [angle, far] of [[0, 1.75], [28, 1.35], [-26, 1.9], [75, 1.95], [-75, 1.6], [122, 1.7], [-120, 1.95], [170, 1.8]] as const) {
    toy.put(trail([
      [...way(angle, 0.1, 0.5), 0.2], [...way(angle, 0.55, 0.2), 0.17], [...way(angle + 7, far * 0.65, 0.07), 0.11], [...way(angle - 5, far, 0.02), 0.012],
    ], { sides: 6, steps: 2 }), vessel, { on: 'root' })
  }
  return toy
}
