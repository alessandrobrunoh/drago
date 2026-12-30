/** An area with its place on the field, and random points of it. */

import type { Point } from '../protocol'
import { emptyArea, middleOf, pointIn, pointOn, reachOf, type Area } from './area'

export interface Place {
  x: number
  z: number
  /** The direction of the spell, a unit vector. */
  dirX: number
  dirZ: number
  area: Area
}

export const emptyPlace = (): Place => ({ x: 0, z: 0, dirX: 1, dirZ: 0, area: emptyArea() })

export function putAt(place: Place, at: Point, dir: Point): void {
  place.x = at[0]
  place.z = at[1]
  place.dirX = dir[0]
  place.dirZ = dir[1]
}

export interface Spot {
  x: number
  z: number
  /** From 0 to 1, how far from where the spell comes from. */
  far: number
}

/** The answer of the functions below: read it before asking again. */
const spot: Spot = { x: 0, z: 0, far: 0 }
const local: Point = [0, 0]

export const inside = (place: Place): Spot => locate(place, pointIn(place.area, Math.random(), Math.random(), local))
export const around = (place: Place, share: number): Spot => locate(place, pointOn(place.area, share, local))
export const middle = (place: Place): Spot => locate(place, middleOf(place.area, local))

/** A point `along` the direction and `aside` of it. */
export function beside(place: Place, along: number, aside: number): Spot {
  local[0] = along
  local[1] = aside
  return locate(place, local)
}

function locate({ x, z, dirX, dirZ, area }: Place, [along, aside]: Point): Spot {
  spot.x = x + dirX * along - dirZ * aside
  spot.z = z + dirZ * along + dirX * aside
  spot.far = Math.min(1, Math.hypot(along, aside) / Math.max(0.01, reachOf(area)))
  return spot
}

export const between = (low: number, high: number) => low + Math.random() * (high - low)
/** Around zero, as far as this on both sides. */
export const wander = (reach: number) => (Math.random() * 2 - 1) * reach
