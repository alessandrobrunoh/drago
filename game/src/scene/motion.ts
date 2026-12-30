/** Where the fighters are between two steps of the rules. Only numbers. */

import { FIELD, FLAG, STRIDE, type FighterInfo, type Side } from '../protocol'

/** Tiles in one step beyond which it is a blink, not a movement. */
export const BLINK = 1.5

export interface Place {
  x: number
  z: number
  /** Turn around the vertical axis. The models look along +z. */
  yaw: number
}

const TURN = Math.PI * 2

/** The shortest way from an angle to another, from -PI to PI. */
export function turnBetween(from: number, to: number): number {
  const turn = (to - from) % TURN
  if (turn > Math.PI) return turn - TURN
  return turn < -Math.PI ? turn + TURN : turn
}

export function hasBlinked(previous: Float32Array, next: Float32Array, id: number): boolean {
  const at = id * STRIDE
  const x = next[at + FIELD.x]! - previous[at + FIELD.x]!
  const y = next[at + FIELD.y]! - previous[at + FIELD.y]!
  return x * x + y * y > BLINK * BLINK
}

/** Between the two steps, or at the second one after a blink. */
export function placeBetween(
  previous: Float32Array,
  next: Float32Array,
  id: number,
  alpha: number,
  out: Place,
): Place {
  const at = id * STRIDE
  const share = hasBlinked(previous, next, id) ? 1 : alpha
  const x = previous[at + FIELD.x]!
  const y = previous[at + FIELD.y]!
  out.x = x + (next[at + FIELD.x]! - x) * share
  out.z = y + (next[at + FIELD.y]! - y) * share
  const before = Math.atan2(previous[at + FIELD.facingX]!, previous[at + FIELD.facingY]!)
  const after = Math.atan2(next[at + FIELD.facingX]!, next[at + FIELD.facingY]!)
  out.yaw = before + turnBetween(before, after) * share
  return out
}

/** The nearest living fighter of a side to a tile, where it is drawn. */
export function pick(
  fighters: readonly FighterInfo[],
  places: readonly Place[],
  numbers: Float32Array,
  x: number,
  z: number,
  side: Side,
  within: number,
): number | null {
  let found: number | null = null
  let best = within * within
  for (const { id, side: own } of fighters) {
    if (own !== side || numbers[id * STRIDE + FIELD.flags]! & FLAG.dead) continue
    const place = places[id]!
    const distance = (place.x - x) ** 2 + (place.z - z) ** 2
    if (distance > best) continue
    best = distance
    found = id
  }
  return found
}
