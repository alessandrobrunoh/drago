import { GOLD, LEATHER } from './heroes.ts'
import { put, ring, sheet, team, trail, type Toy } from './toy.ts'

/** What the mounts wear to be ridden: the colour of the side is here, and it goes beyond who rides. */

export interface Tack {
  /** The seat, a little under the bone `saddle`. */
  at: readonly [y: number, z: number]
  /** The body under the cloth: the height of its middle, and half its width and height. */
  body: readonly [y: number, wide: number, tall: number]
  /** Metres of cloth in front of the seat and behind it. */
  front: number
  back: number
  /** How far around the body the cloth goes, in degrees from the top. */
  around?: number
  bones: readonly string[]
}

/** From the bone, which is the hips of the rider, to the seat. */
const REST = 0.115

export function saddle(toy: Toy, { at: [y, z], body: [middle, wide, tall], front, back, around = 92, bones }: Tack): void {
  const seat = y - REST
  const cloth = (grow: number, from: number, to: number, degrees: number) => sheet((u, t) => {
    const angle = (u * degrees * Math.PI) / 180
    // It hangs away from the body at its lower edge.
    const out = grow + 0.075 * u * u
    return [Math.sin(angle) * (wide + out), middle + Math.cos(angle) * (tall + out), from + (to - from) * t]
  }, 8, 2, -0.02)
  toy.put(cloth(0.025, z - back - 0.045, z + front + 0.045, around + 9), GOLD, { on: bones })
  toy.put(cloth(0.05, z - back, z + front, around), team(1), { on: bones })
  toy.put(trail([
    [0, seat + 0.13, z - 0.29, 0.05], [0, seat + 0.05, z - 0.21, 0.085], [0, seat - 0.06, z - 0.06, 0.09], [0, seat - 0.05, z + 0.1, 0.085], [0, seat + 0.05, z + 0.2, 0.06],
  ], { wide: 2, up: [0, 1, 0] }), LEATHER, { on: 'spine' })
  toy.put(ring(0.05, 0.022, 8, 5), GOLD, { at: put([0, seat + 0.1, z + 0.22]), on: 'spine', isBare: true })
}
