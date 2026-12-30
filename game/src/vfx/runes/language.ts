/**
 * How a rune speaks. Each one has the same few words, and says them with a
 * movement of its own: they must be told apart without the colours.
 */

import type { Kit } from '../kit'
import { PATTERN } from '../layers/decals'
import type { Kind } from '../layers/particles'
import type { Tint } from '../palette'
import { around, between, type Place } from '../place'

/** 0 for a spell that comes every moment, 1 for a stronger one, 2 for the E. */
export type Weight = 0 | 1 | 2

export interface Language {
  /** Patterns of `Decals` for what stays on the ground. */
  bed: number
  /** The same for a strip with a direction. */
  lane: number
  /** Kind of `Columns` for a wall, or `null` when it is made of slabs. */
  curtain: number | null
  /** What rushes in when the spell pulls towards its middle. */
  drawn: Kind
  /** The spell strikes this area. */
  blow(kit: Kit, place: Place, color: Tint, weight: Weight): void
  /** One small thing that keeps moving over a bed, or at each of its pulses. */
  rise(kit: Kit, x: number, z: number, color: Tint, birth: number): void
  /** Somebody is hit. */
  hit(kit: Kit, x: number, y: number, z: number, color: Tint): void
  /** What a missile leaves behind, at each half tile. */
  trail(kit: Kit, x: number, y: number, z: number, wide: number, color: Tint): void
}

/** Everything rushes to where the spell comes from, before its real blow. */
export function gather(kit: Kit, { drawn }: Language, place: Place, color: Tint, time: number): void {
  kit.decals.mark(PATTERN.implosion, place, kit.now, time, color, 1)
  const count = kit.particles.many(26)
  for (let i = 0; i < count; i++) {
    const { x, z } = around(place, (i + Math.random()) / count)
    const life = time * between(0.75, 1.1)
    const y = between(0.3, 1.4)
    kit.particles.emit(
      drawn, x, y, z, (place.x - x) / life, (0.7 - y) / life, (place.z - z) / life,
      kit.now, life, between(0.22, 0.4), color,
    )
  }
}

/** How many of something for an area, between two limits. */
export const fit = (size: number, each: number, least: number, most: number) =>
  Math.min(most, Math.max(least, size * each))
