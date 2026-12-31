import { mirrored } from './anatomy.ts'
import { cloth, gold, iron, leather, type Tones } from './materials.ts'
import { move, nail, spin } from './parts.ts'
import type { Piece } from './sculpture.ts'
import { ball, box, egg, limb, ring, Solid, trail } from './solid.ts'

/** What the mounts wear to be ridden. */

export interface Tack {
  /** The body under it. */
  skin: Solid
  /** Where the bone `saddle` is: the hips of the rider, `REST` above the seat. */
  at: readonly [y: number, z: number]
  colors: Tones
  /** How low the cloth goes, and how long it is before and behind the seat. */
  low: number
  front?: number
  back?: number
  /** The bones of the body under it: with others, the skin would come out of the cloth. */
  bones: readonly string[]
}

/** From the seat to the hips of who sits. */
const REST = 0.115

/** Only what is between two depths and over a height, with a point in the middle of the hem. */
const band = (z0: number, z1: number, low: number, point = 0) => {
  const [middle, half] = [(z0 + z1) / 2, (z1 - z0) / 2]
  return new Solid((_, y, z) => Math.max(Math.abs(z - middle) - half, (low - point * Math.max(0, 1 - Math.abs(z - middle) / half) - y) * 0.85), 9)
}

export function saddle(body: Piece, { skin, at: [y, z], colors, low, front = 0.33, back = 0.4, bones }: Tack): void {
  const [z0, z1] = [z - back, z + front]
  const point = 0.1
  const middle = (z0 + z1) / 2
  const half = (z1 - z0) / 2
  const hem = (_: number, b: number, c: number) => Math.min(half - Math.abs(c - middle), (b - low + point * Math.max(0, 1 - Math.abs(c - middle) / half)) * 0.85)
  // The cloth, then a skin of leather, then the girth that holds all.
  body.put(skin.grow(0.03).hollow(0.026).keep(band(z0, z1, low, point), 0.008), cloth({ colors, border: hem, trim: 0.034 }), bones)
  body.put(skin.grow(0.05).hollow(0.03).keep(band(z - 0.16, z + 0.2, y - 0.52, 0.06), 0.02), leather, bones)
  body.put(skin.grow(0.043).hollow(0.03).keep(new Solid((_, b, c) => Math.max(Math.abs(c - z + 0.07) - 0.042, b - y + 0.3), 9), 0.008), leather, bones)

  const seat = move(0, y - REST, z)
  // High before and behind: nobody falls from here.
  const pad = egg(0.175, 0.058, 0.27).bend((a, b, c) => [a, b + a * a * 2.4 - c * c * 1.5, c], 0.75, 0.08)
  body.put(pad, leather, 'saddle', seat)
  const cantle = egg(0.165, 0.1, 0.036).bend((a, b, c) => [a, b + a * a * 1.6, c - a * a * 1.5], 0.8, 0.04)
  const behind = move(0, y - REST + 0.085, z - 0.255).multiply(spin(-16, 0, 0))
  body.put(cantle, leather, 'saddle', behind)
  body.put(cantle.grow(0.012).keep(new Solid((_, b) => 0.055 - b, 9).bend((a, b, c) => [a, b + a * a * 1.6, c], 1), 0.006), gold, 'saddle', behind)
  const before = move(0, y - REST + 0.06, z + 0.245).multiply(spin(18, 0, 0))
  const pommel = egg(0.1, 0.095, 0.04).bend((a, b, c) => [a, b + a * a * 2.4, c], 0.8, 0.04)
  body.put(pommel, leather, 'saddle', before)
  body.put(limb([0, 0.07, 0], [0, 0.125, 0.018], 0.028, 0.022).add(ball(0.036).at(0, 0.135, 0.02), 0.01), gold, 'saddle', before)

  for (const side of [1, -1] as const) {
    const M = mirrored(side)
    body.put(nail(0.024), gold, 'saddle', mirrored(side, move(0.1, y - REST + 0.065, z + 0.275).multiply(spin(10, 30, 0))))
    // A stirrup where the foot of the rider is.
    const [fx, fy, fz] = [0.375, y - 0.53, z + 0.12]
    body.put(trail([[0.2, y - 0.16, z + 0.05, 0.02], [0.335, y - 0.28, z + 0.08, 0.018], [fx, fy + 0.15, fz, 0.015]], 0.01), leather, ['saddle'], M)
    body.put(ring(0.078, 0.0135).turn(90, 0, 0).cut(box(1, 0.05, 1).at(0, -0.095, 0), 0).add(box(0.066, 0.011, 0.042, 0.008).at(0, -0.045, 0), 0.01), iron, 'saddle', mirrored(side, move(fx, fy + 0.07, fz)))
  }
  // Something to sleep in, rolled behind the seat.
  const roll = limb([-0.21, 0, 0], [0.21, 0, 0], 0.068, 0.068).bend((a, b, c) => [a, b + a * a * 1.5, c], 0.8, 0.04)
  const on = move(0, y - REST + 0.075, z - 0.36)
  body.put(roll, cloth({ colors }), 'saddle', on)
  for (const x of [-0.12, 0.12]) body.put(ring(0.071, 0.013).turn(0, 0, 90).at(x, -x * x * 1.5, 0), leather, 'saddle', on)
}
