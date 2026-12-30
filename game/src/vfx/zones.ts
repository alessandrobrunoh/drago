/** What stays on the ground, or around who carries it with them. */

import type { Vector3 } from 'three'
import type { EffectsContext } from '../contracts'
import { FIELD, STRIDE, type SimEvent } from '../protocol'
import { areaOf, KIND, sizeOf } from './area'
import type { Kit } from './kit'
import { STYLE } from './layers/warnings'
import { emptyPlace, inside, putAt, type Place } from './place'
import { Pool } from './pool'
import { fit } from './runes/language'
import { raiseWall } from './runes/stone'
import type { Eyes, Style } from './spells'

interface Zone {
  id: number
  who: number
  spell: number
  born: number
  until: number
  follows: boolean
  /** Only the wait before a blow: no bed, but a border that beats. */
  isBrief: boolean
  place: Place
  seed: number
  /** Small things still to be born, with the part of one that is left. */
  owed: number
  /** Serial numbers of the slabs of a wall, to take them away. */
  slabs: [from: number, to: number]
}

export const ZONES_EACH = 6
const BRIEF = 0.6
const FADE_IN = 0.2
const FADE_OUT = 0.3

export class Zones {
  private readonly pool: Pool<Zone>

  constructor(
    private readonly kit: Kit,
    private readonly context: EffectsContext,
    private readonly styles: readonly Style[],
    private readonly eyes: Eyes,
    size: number,
  ) {
    this.pool = new Pool(size, () => ({
      id: 0, who: 0, spell: 0, born: 0, until: 0, follows: false, isBrief: false,
      place: emptyPlace(), seed: 0, owed: 0, slabs: [0, 0],
    }))
  }

  add({ id, who, spell, at, dir, shape, time, follows }: Extract<SimEvent, { type: 'zone' }>): void {
    const style = this.styles[spell]
    if (!style || shape.kind === 'unit') return
    if (this.pool.isFull) this.makeRoom()
    const zone = this.pool.take()
    if (!zone) return
    const { kit } = this
    areaOf(shape, zone.place.area)
    putAt(zone.place, at, dir)
    zone.id = id
    zone.who = who
    zone.spell = spell
    zone.born = kit.now
    zone.until = kit.now + time
    zone.follows = follows
    zone.isBrief = time <= BRIEF
    zone.seed = Math.random()
    zone.owed = 0
    zone.slabs[0] = zone.slabs[1] = 0
    if (shape.kind === 'wall' && !zone.isBrief && style.language.curtain === null) {
      zone.slabs[0] = kit.solids.batch.next
      raiseWall(kit, zone.place, style.color, time + 0.2)
      zone.slabs[1] = kit.solids.batch.next
    }
  }

  /** False when the number is not of a zone. */
  end(id: number): boolean {
    for (let i = 0; i < this.pool.count; i++) {
      const zone = this.pool.at(i)
      if (zone.id !== id) continue
      const { now, solids } = this.kit
      // It is no longer dangerous, so its border goes at once.
      if (zone.until - now > 0.1) solids.sink(zone.slabs[0], zone.slabs[1], now)
      zone.until = Math.min(zone.until, now)
      return true
    }
    return false
  }

  update(numbers: Float32Array, delta: number, scratch: Vector3): void {
    const { kit, pool, context, styles } = this
    for (let i = pool.count - 1; i >= 0; i--) {
      const zone = pool.at(i)
      const { place, born, until, follows, who } = zone
      const left = until - kit.now
      if (left < (zone.isBrief ? 0 : -FADE_OUT)) {
        pool.release(i)
        continue
      }
      if (follows) {
        context.anchor(who, 'feet', scratch)
        place.x = scratch.x
        place.z = scratch.z
        if (place.area.kind !== KIND.circle) {
          place.dirX = numbers[who * STRIDE + FIELD.facingX]!
          place.dirZ = numbers[who * STRIDE + FIELD.facingY]!
        }
      }
      if (zone.isBrief) continue

      const { language, color } = styles[zone.spell]!
      const opened = Math.min(1, Math.max(0, (kit.now - born) / FADE_IN))
      const strength = opened * Math.min(1, 1 + left / FADE_OUT)
      const isWall = place.area.kind === KIND.wall
      if (isWall && language.curtain !== null) {
        kit.columns.curtain(language.curtain, place, born, zone.seed, color, strength)
      } else if (!isWall) {
        const pattern = place.area.kind === KIND.line ? language.lane : language.bed
        // Lighter under who walks around with it: there may be many together.
        kit.decals.bed(pattern, place, born, zone.seed, color, strength * (follows ? 0.5 : 0.9))
      }
      if (left <= 0) continue
      zone.owed += delta * fit(sizeOf(place.area), 0.45, 3, follows ? 5 : 10)
      while (zone.owed >= 1) {
        zone.owed -= 1
        const { x, z } = inside(place)
        language.rise(kit, x, z, color, kit.now)
      }
    }
  }

  /** The borders. The enemies come after, over the others. */
  draw(hostile: boolean): void {
    const { kit, pool, eyes, styles } = this
    for (let i = 0; i < pool.count; i++) {
      const { who, spell, until, isBrief, place } = pool.at(i)
      if (kit.now > until || eyes.isHostile(who) !== hostile) continue
      const style = styles[spell]!
      const look = isBrief ? STYLE.due : STYLE.staying
      kit.warnings.put(look, place, eyes.borderColor(who, style), eyes.borderStrength(who, style))
    }
  }

  /** The zone of a friend that ends first goes, and one of an enemy only after. */
  private makeRoom(): void {
    const { pool, eyes } = this
    let worst = 0
    let least = Infinity
    for (let i = 0; i < pool.count; i++) {
      const { who, until } = pool.at(i)
      const worth = until + (eyes.isHostile(who) ? 1e6 : 0)
      if (worth >= least) continue
      least = worth
      worst = i
    }
    pool.release(worst)
  }
}
