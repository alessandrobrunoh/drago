/** Stone blocks: heavy, low and short. It comes from below and falls back. */

import { sizeOf } from '../area'
import { CELL } from '../atlas'
import type { Kit } from '../kit'
import { PATTERN } from '../layers/decals'
import type { Kind } from '../layers/particles'
import { DUST, ROCK, type Tint } from '../palette'
import { beside, between, inside, wander, type Place } from '../place'
import { fit, type Language, type Weight } from './language'

const PUFF: Kind = { cell: CELL.puff, grows: 1.9, turns: 0.5, glow: 0, pull: 0, drag: 3.5, stretch: 0, strength: 0.42 }
/** Seconds that a crack takes to reach the end of the area. */
const OPENS = 0.1

/** The spells of the armour have other colours: the rock follows them by half. */
const blend: [number, number, number] = [0, 0, 0]
function rock(color: Tint): Tint {
  for (let i = 0; i < 3; i++) blend[i] = (ROCK[i]! + color[i]!) / 2
  return blend
}

function dust(kit: Kit, x: number, y: number, z: number, push: number, size: number, birth: number): void {
  kit.particles.emit(PUFF, x, y, z, wander(push), between(0.2, 0.7), wander(push), birth, between(0.4, 0.75), size, DUST)
}

function shard(kit: Kit, x: number, y: number, z: number, force: number, size: number, birth: number, color: Tint): void {
  kit.solids.shard(x, y, z, wander(force), between(2.4, 4.4), wander(force), size, birth, between(0.5, 0.8), rock(color))
}

/** Slabs along a wall, for as long as it stays. They tell where it is closed. */
export function raiseWall(kit: Kit, place: Place, color: Tint, time: number): void {
  const half = place.area.b
  const count = Math.max(2, Math.round((half * 2) / 0.62))
  const step = (half * 2) / count
  const yaw = Math.atan2(place.dirX, place.dirZ)
  for (let i = 0; i < count; i++) {
    const aside = (i + 0.5) * step - half
    const { x, z } = beside(place, wander(0.05), aside)
    kit.solids.slab(
      x, z, step * 0.62, between(1, 1.45), Math.max(0.16, place.area.a), yaw + wander(0.12),
      wander(0.08), wander(0.08), kit.now + Math.abs(aside) * 0.03, time, rock(color),
    )
    if (i % 2) dust(kit, x, 0.2, z, 1, 0.6, kit.now)
  }
}

export const stone: Language = {
  bed: PATTERN.rubble,
  lane: PATTERN.rubble,
  curtain: null,
  drawn: PUFF,

  blow(kit: Kit, place: Place, color: Tint, weight: Weight) {
    const { now, decals, particles, solids } = kit
    const size = sizeOf(place.area)
    decals.mark(PATTERN.cracks, place, now, 1.6 + weight * 0.9, color, 0.85)

    const slabs = particles.many(fit(size, 0.5 + weight * 0.15, 3, 8 + weight * 7))
    for (let i = 0; i < slabs; i++) {
      const { x, z, far } = inside(place)
      const birth = now + far * OPENS
      // They lean away from the blow, as if something had pushed from below.
      const lean = 0.25 + far * 0.35
      solids.slab(
        x, z, between(0.16, 0.3) + weight * 0.05, between(0.22, 0.5) + weight * 0.14, between(0.1, 0.2), Math.random() * 6.28,
        wander(lean), wander(lean), birth, between(0.45, 0.75) + weight * 0.2, rock(color),
      )
      if (i % 2 === 0) dust(kit, x, 0.15, z, 1.4, between(0.5, 0.8) + weight * 0.15, birth)
      if (i % 3 === 0) shard(kit, x, 0.2, z, 1.8, between(0.06, 0.11) + weight * 0.02, birth, color)
    }
  },

  rise(kit, x, z, color, birth) {
    dust(kit, x, 0.12, z, 0.5, between(0.4, 0.7), birth)
    if (Math.random() < 0.35) {
      kit.solids.slab(
        x, z, between(0.1, 0.18), between(0.12, 0.26), 0.1, Math.random() * 6.28,
        wander(0.4), wander(0.4), birth, 0.6, rock(color),
      )
    }
  },

  hit(kit, x, y, z, color) {
    dust(kit, x, y, z, 1.6, 0.6, kit.now)
    for (let i = kit.particles.many(3); i > 0; i--) shard(kit, x, y, z, 2.4, between(0.05, 0.09), kit.now, color)
  },

  trail(kit, x, y, z, wide, color) {
    dust(kit, x + wander(wide), y - 0.2, z + wander(wide), 0.3, 0.35 + wide * 0.3, kit.now)
    if (Math.random() < 0.3) shard(kit, x + wander(wide), y, z + wander(wide), 0.8, 0.05 + wide * 0.03, kit.now, color)
  },
}
