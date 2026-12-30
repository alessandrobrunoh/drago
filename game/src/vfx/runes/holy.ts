/** Holy mends: slow and round. The light comes down and widens, feathers follow. */

import { reachOf, sizeOf } from '../area'
import { CELL } from '../atlas'
import type { Kit } from '../kit'
import { COLUMN } from '../layers/columns'
import { PATTERN } from '../layers/decals'
import type { Kind } from '../layers/particles'
import { WHITE, type Tint } from '../palette'
import { between, inside, middle, wander, type Place } from '../place'
import { fit, type Language, type Weight } from './language'

const FEATHER: Kind = { cell: CELL.feather, grows: 1, turns: 0.9, glow: 0.2, pull: 0, drag: 0.4, stretch: 0, strength: 0.9 }
const MOTE: Kind = { cell: CELL.dot, grows: 0.5, turns: 0, glow: 1, pull: 0, drag: 0.6, stretch: 0, strength: 0.9 }

function feather(kit: Kit, x: number, z: number, height: number, birth: number): void {
  kit.particles.emit(
    FEATHER, x, height, z, wander(0.5), -between(0.45, 0.8), wander(0.5),
    birth, between(1.3, 2), between(0.24, 0.36), WHITE,
  )
}

function mote(kit: Kit, x: number, y: number, z: number, birth: number, color: Tint): void {
  kit.particles.emit(
    MOTE, x, y, z, wander(0.15), between(0.5, 1), wander(0.15),
    birth, between(0.8, 1.4), between(0.12, 0.22), color,
  )
}

export const holy: Language = {
  bed: PATTERN.light,
  lane: PATTERN.light,
  curtain: COLUMN.light,
  drawn: MOTE,

  blow(kit: Kit, place: Place, color: Tint, weight: Weight) {
    const { now, decals, particles, columns } = kit
    const size = sizeOf(place.area)
    const reach = reachOf(place.area)
    decals.mark(PATTERN.ring, place, now, 0.65 + weight * 0.15, color, 0.85)
    decals.mark(PATTERN.flash, place, now, 0.5 + weight * 0.15, color, 0.32 + weight * 0.08)

    const { x, z } = middle(place)
    const wide = Math.min(1.5, 0.35 + reach * 0.14 + weight * 0.2)
    columns.put(COLUMN.light, x, z, wide, 3.2 + weight * 1.6, now, 0.7 + weight * 0.25, color, 0.75 + weight * 0.1)
    if (weight === 2) {
      for (let i = fit(size, 0.16, 2, 5); i >= 1; i--) {
        const other = inside(place)
        columns.put(COLUMN.light, other.x, other.z, between(0.3, 0.5), 4, now + other.far * 0.3, 0.8, color, 0.7)
      }
    }
    for (let i = particles.many(fit(size, 0.5, 4, 10 + weight * 8)); i > 0; i--) {
      const at = inside(place)
      mote(kit, at.x, between(0.1, 0.5), at.z, now + at.far * 0.25, color)
    }
    for (let i = particles.many(1 + weight * 4); i > 0; i--) {
      const at = inside(place)
      feather(kit, at.x, at.z, between(1.4, 2.4), now + at.far * 0.2)
    }
  },

  rise(kit, x, z, color, birth) {
    mote(kit, x, 0.15, z, birth, color)
    if (Math.random() < 0.12) feather(kit, x, z, between(1.3, 2), birth)
  },

  hit(kit, x, y, z, color) {
    kit.decals.round(PATTERN.ring, x, z, 0.8, kit.now, 0.5, color, 0.6)
    for (let i = kit.particles.many(3); i > 0; i--) mote(kit, x + wander(0.4), y - 0.3, z + wander(0.4), kit.now, color)
  },

  trail(kit, x, y, z, wide, color) {
    mote(kit, x + wander(wide), y, z + wander(wide), kit.now, color)
    if (wide > 0.6 && Math.random() < 0.4) feather(kit, x + wander(wide), z + wander(wide), y, kit.now)
  },
}
