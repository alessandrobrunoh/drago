/** Fire consumes: fast and sharp, always upwards, and the ground stays burnt. */

import { reachOf, sizeOf } from '../area'
import { CELL } from '../atlas'
import type { Kit } from '../kit'
import { COLUMN } from '../layers/columns'
import { PATTERN } from '../layers/decals'
import type { Kind } from '../layers/particles'
import { HOT, type Tint } from '../palette'
import { between, inside, middle, wander, type Place } from '../place'
import { fit, type Language, type Weight } from './language'

const FLAME: Kind = { cell: CELL.flame, grows: 0.35, turns: 0, glow: 0.9, pull: 2, drag: 1.2, stretch: 0, strength: 0.95 }
const EMBER: Kind = { cell: CELL.spark, grows: 0.3, turns: 0, glow: 1, pull: 1.5, drag: 1.6, stretch: 2.6, strength: 1 }
const SOOT: Kind = { cell: CELL.puff, grows: 2, turns: 0.8, glow: 0, pull: 0.6, drag: 1, stretch: 0, strength: 0.32 }
const BLACK: Tint = [0.12, 0.09, 0.09]
/** Tiles in a second of the fire that runs along the ground. */
const RUNS = 0.13

function ember(kit: Kit, x: number, y: number, z: number, force: number, birth: number, color: Tint): void {
  kit.particles.emit(
    EMBER, x, y, z, wander(force * 0.5), between(0.6, 1.2) * force, wander(force * 0.5),
    birth, between(0.45, 0.95), between(0.07, 0.13), color,
  )
}

export const fire: Language = {
  bed: PATTERN.flames,
  lane: PATTERN.flames,
  curtain: COLUMN.fire,
  drawn: EMBER,

  blow(kit: Kit, place: Place, color: Tint, weight: Weight) {
    const { now, decals, particles, columns } = kit
    const size = sizeOf(place.area)
    decals.mark(PATTERN.scorch, place, now, 2 + weight * 1.6, color, 0.7 + weight * 0.12)
    decals.mark(PATTERN.flash, place, now, 0.24 + weight * 0.06, HOT, 0.6 + weight * 0.15)

    const flames = particles.many(fit(size, 1.7 + weight, 8, 26 + weight * 22))
    for (let i = 0; i < flames; i++) {
      const { x, z, far } = inside(place)
      const birth = now + far * RUNS
      particles.emit(
        FLAME, x, 0.3, z, wander(0.4), between(1.4, 3 + weight), wander(0.4),
        birth, between(0.26, 0.5) + weight * 0.06, between(0.5, 0.85) + weight * 0.16, color,
      )
      if (i % 2) ember(kit, x, 0.2, z, 3.4 + weight, birth, color)
    }
    if (!weight) return
    for (let i = particles.many(weight * 3); i > 0; i--) {
      const { x, z } = inside(place)
      particles.emit(SOOT, x, 0.7, z, wander(0.3), 1.6, wander(0.3), now + 0.18, between(0.6, 0.9), 0.7, BLACK)
    }
    const { x, z } = middle(place)
    const height = 1.6 + weight * 0.8
    columns.put(COLUMN.fire, x, z, 0.55 + weight * 0.3, height, now, 0.4 + weight * 0.12, color, 0.95)
    if (weight < 2) return
    for (let i = fit(reachOf(place.area), 0.8, 2, 5); i >= 1; i--) {
      const other = inside(place)
      columns.put(COLUMN.fire, other.x, other.z, 0.5, between(1.4, 2.4), now + other.far * RUNS, 0.45, color, 0.9)
    }
  },

  rise(kit, x, z, color, birth) {
    kit.particles.emit(FLAME, x, 0.25, z, wander(0.2), between(1, 1.9), wander(0.2), birth, between(0.35, 0.6), between(0.4, 0.65), color)
    if (Math.random() < 0.4) ember(kit, x, 0.2, z, 2.4, birth, color)
  },

  hit(kit, x, y, z, color) {
    kit.particles.emit(FLAME, x, y, z, 0, 1.6, 0, kit.now, 0.26, 0.85, color)
    for (let i = kit.particles.many(4); i > 0; i--) ember(kit, x, y, z, 3, kit.now, color)
  },

  trail(kit, x, y, z, wide, color) {
    kit.particles.emit(FLAME, x + wander(wide), y, z + wander(wide), 0, between(0.6, 1.2), 0, kit.now, 0.3, 0.32 + wide * 0.35, color)
    if (Math.random() < 0.5) ember(kit, x + wander(wide), y, z + wander(wide), 1.6, kit.now, color)
  },
}
