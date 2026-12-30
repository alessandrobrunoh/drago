/**
 * Arcana alters: precise and strange. Thin lines drawn with a compass, stars at
 * equal distances, and things that fall towards the middle and not away from it.
 */

import { reachOf, sizeOf } from '../area'
import { CELL, GLYPHS } from '../atlas'
import type { Kit } from '../kit'
import { COLUMN } from '../layers/columns'
import { PATTERN } from '../layers/decals'
import type { Kind } from '../layers/particles'
import { PALE_VIOLET, type Tint } from '../palette'
import { around, between, inside, middle, wander, type Place } from '../place'
import { fit, type Language, type Weight } from './language'

const STAR: Kind = { cell: CELL.star, grows: 0.25, turns: 2.4, glow: 0.8, pull: 0, drag: 0, stretch: 0, strength: 1 }
const THREAD: Kind = { cell: CELL.spark, grows: 0.5, turns: 0, glow: 0.9, pull: 0, drag: 0, stretch: 5, strength: 0.9 }
/** Its cell changes each time, among the signs. */
const GLYPH: Kind = { cell: CELL.glyph, grows: 1, turns: 0, glow: 0.55, pull: 0, drag: 1.5, stretch: 0, strength: 0.95 }

function glyph(kit: Kit, x: number, y: number, z: number, size: number, birth: number): void {
  GLYPH.cell = CELL.glyph + Math.floor(Math.random() * GLYPHS)
  kit.particles.emit(GLYPH, x, y, z, 0, between(0.7, 1.1), 0, birth, between(0.6, 0.9), size, PALE_VIOLET)
}

export const arcane: Language = {
  bed: PATTERN.sigil,
  lane: PATTERN.lane,
  curtain: COLUMN.beam,
  drawn: THREAD,

  blow(kit: Kit, place: Place, color: Tint, weight: Weight) {
    const { now, decals, particles, columns } = kit
    const size = sizeOf(place.area)
    decals.mark(PATTERN.sigil, place, now, 0.55 + weight * 0.25, color, 1)
    decals.mark(PATTERN.flash, place, now, 0.16, color, 0.3 + weight * 0.1)

    // From the border to the middle, all with the same step between them.
    const center = middle(place)
    const [toX, toZ] = [center.x, center.z]
    const stars = particles.many(fit(reachOf(place.area), 3, 6, 12 + weight * 8))
    const life = 0.28 + weight * 0.06
    for (let i = 0; i < stars; i++) {
      const { x, z } = around(place, (i + 0.5) / stars)
      particles.emit(STAR, x, 0.35, z, ((toX - x) / life) * 0.8, 0.8, ((toZ - z) / life) * 0.8, now, life, 0.34, color)
    }
    for (let i = particles.many(fit(size, 0.12, 1, 1 + weight * 3)); i > 0; i--) {
      const { x, z, far } = inside(place)
      glyph(kit, x, 0.5, z, between(0.4, 0.55) + weight * 0.08, now + far * 0.15)
    }
    if (!weight) return
    columns.put(COLUMN.beam, toX, toZ, 0.35 + weight * 0.12, 2.2 + weight, now, 0.45 + weight * 0.12, color, 0.95)
    if (weight < 2) return
    // Five beams on the border, as the points of a star.
    for (let i = 0; i < 5; i++) {
      const { x, z } = around(place, i / 5)
      columns.put(COLUMN.beam, x, z, 0.22, 1.9, now + i * 0.03, 0.5, color, 0.8)
    }
  },

  rise(kit, x, z, color, birth) {
    if (Math.random() < 0.35) glyph(kit, x, 0.3, z, between(0.28, 0.4), birth)
    else kit.particles.emit(STAR, x, between(0.2, 0.9), z, 0, 0.25, 0, birth, between(0.4, 0.7), between(0.2, 0.32), color)
  },

  hit(kit, x, y, z, color) {
    const turn = Math.random() * 6.28
    // A star of threads that closes on who is hit.
    for (let i = 0; i < 4; i++) {
      const angle = turn + (i * Math.PI) / 2
      const [goX, goZ] = [Math.cos(angle) * 5, Math.sin(angle) * 5]
      kit.particles.emit(THREAD, x + goX * 0.2, y, z + goZ * 0.2, -goX, 0, -goZ, kit.now, 0.2, 0.11, color)
    }
    kit.particles.emit(STAR, x, y, z, 0, 0.3, 0, kit.now, 0.28, 0.8, color)
  },

  trail(kit, x, y, z, wide, color) {
    // Still where they are born: the missile leaves a dotted line.
    kit.particles.emit(STAR, x + wander(wide), y, z + wander(wide), 0, 0, 0, kit.now, 0.45, 0.24 + wide * 0.1, color)
    if (wide > 0.6 && Math.random() < 0.4) glyph(kit, x + wander(wide), y, z + wander(wide), 0.4, kit.now)
  },
}
