/** The warnings of the casts, one place for each fighter: none can be missing. */

import type { Vector3 } from 'three'
import type { EffectsContext } from '../contracts'
import { FIELD, FLAG, STRIDE, type SimEvent } from '../protocol'
import { areaOf } from './area'
import type { Kit } from './kit'
import { STYLE } from './layers/warnings'
import { emptyPlace, putAt, type Place } from './place'
import type { Eyes, Style } from './spells'

interface Cast {
  isOn: boolean
  spell: number
  born: number
  time: number
  place: Place
}

/** Seconds after its end when a warning goes away, if nobody says how it ended. */
const LATE = 0.1

export class Casts {
  private readonly casts: Cast[]

  constructor(
    private readonly kit: Kit,
    private readonly context: EffectsContext,
    private readonly styles: readonly Style[],
    private readonly eyes: Eyes,
  ) {
    this.casts = context.info.fighters.map(() => ({ isOn: false, spell: 0, born: 0, time: 1, place: emptyPlace() }))
  }

  begin({ who, spell, time, at, dir, shape }: Extract<SimEvent, { type: 'cast' }>): void {
    const cast = this.casts[who]
    if (!cast) return
    // A spell on a single character has no place on the ground to leave.
    cast.isOn = areaOf(shape, cast.place.area)
    cast.spell = spell
    cast.born = this.kit.now
    cast.time = Math.max(time, 0.01)
    putAt(cast.place, at, dir)
  }

  end(who: number, spell: number): void {
    const cast = this.casts[who]
    // Something thrown in the meantime does not end what goes on.
    if (cast && cast.spell === spell) cast.isOn = false
  }

  /** Who dies while casting says nothing: the numbers of the step do. */
  check(fighters: Float32Array): void {
    for (let who = 0; who < this.casts.length; who++) {
      const cast = this.casts[who]!
      if (!cast.isOn) continue
      const isCasting = (fighters[who * STRIDE + FIELD.flags]! & FLAG.casting) !== 0
      if (!isCasting || this.kit.now > cast.born + cast.time + LATE) cast.isOn = false
    }
  }

  /** Those of the enemies are drawn after, and so over the others. */
  draw(hostile: boolean, scratch: Vector3): void {
    const { kit, styles, eyes, context } = this
    for (let who = 0; who < this.casts.length; who++) {
      const { isOn, spell, born, time, place } = this.casts[who]!
      if (!isOn || eyes.isHostile(who) !== hostile) continue
      const style = styles[spell]!
      if (style.info.targeting === 'caster') {
        // It strikes where the caster will be, not where the cast began.
        context.anchor(who, 'feet', scratch)
        place.x = scratch.x
        place.z = scratch.z
      }
      const grown = Math.min(1, Math.max(0, (kit.now - born) / time))
      kit.warnings.put(STYLE.growing, place, eyes.borderColor(who, style), eyes.borderStrength(who, style), grown)
    }
  }
}
