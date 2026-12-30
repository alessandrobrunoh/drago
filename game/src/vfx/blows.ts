/** What is seen when something strikes: the areas of the spells, and who is hit. */

import { Vector3 } from 'three'
import type { EffectsContext } from '../contracts'
import type { SimEvent } from '../protocol'
import { areaOf, KIND, sizeOf } from './area'
import { CELL } from './atlas'
import type { Kit } from './kit'
import { PATTERN } from './layers/decals'
import type { Kind } from './layers/particles'
import { HEAL, RUNES, WHITE, type Tint } from './palette'
import { between, emptyPlace, inside, putAt, wander, type Place } from './place'
import { fit, gather } from './runes/language'
import { LANGUAGES, type Style } from './spells'

type Step = Extract<SimEvent, { type: 'step' }>

/** Their first step only pulls or stops: the blow is the second. */
const TWO_BEATS = new Set(['runic_grip', 'runic_tidal_pull'])
const GATHERS = 0.3
const RAIN = 'runic_sky_rain'
const SLOTS_EACH = 6
/** Seconds between two signs on the same fighter, so that they do not pile up. */
const HIT_EVERY = 0.07
const HEAL_EVERY = 0.3

const DROP: Kind = { cell: CELL.spark, grows: 1, turns: 0, glow: 0.55, pull: 0, drag: 0, stretch: 7, strength: 1 }
const CROSS: Kind = { cell: CELL.cross, grows: 0.7, turns: 0, glow: 0.45, pull: 0, drag: 0.8, stretch: 0, strength: 1 }
const SPARK: Kind = { cell: CELL.spark, grows: 0.4, turns: 0, glow: 0.8, pull: -8, drag: 1, stretch: 3, strength: 0.9 }

export class Blows {
  /** Steps done by each key of each fighter since it was last pressed. */
  private readonly beats: Uint8Array
  private readonly hitAt: Float32Array
  private readonly healedAt: Float32Array
  private readonly place: Place = emptyPlace()
  private readonly point = new Vector3()

  constructor(
    private readonly kit: Kit,
    private readonly context: EffectsContext,
    private readonly styles: readonly Style[],
  ) {
    const count = context.info.fighters.length
    this.beats = new Uint8Array(count * SLOTS_EACH)
    this.hitAt = new Float32Array(count).fill(-10)
    this.healedAt = new Float32Array(count).fill(-10)
  }

  released(who: number, spell: number): void {
    this.beats[this.keyOf(who, spell)] = 0
  }

  step({ who, spell, at, dir, shape }: Step): void {
    const style = this.styles[spell]
    if (!style) return
    const { kit, place } = this
    const { info, language, color, weight, isGreat } = style
    putAt(place, at, dir)
    if (!areaOf(shape, place.area)) {
      // What flies says so for everybody it touches, and that is seen already.
      if (info.shape.kind === 'unit') this.aura(at[0], at[1], style)
      return
    }
    const key = this.keyOf(who, spell)
    const beat = this.beats[key]!
    this.beats[key] = Math.min(255, beat + 1)
    const isFirstOfTwo = TWO_BEATS.has(info.key) && beat === 0
    const isBlow = beat === (TWO_BEATS.has(info.key) ? 1 : 0)

    if (isGreat && isBlow) {
      const strength = Math.min(0.6, 0.25 + sizeOf(place.area) / 75)
      // The rain is many small blows, and not a large one.
      this.context.shakeAt(at, info.key === RAIN ? 0.25 : strength)
    }
    if (info.key === RAIN) return this.rain(style)
    if (isFirstOfTwo) gather(kit, language, place, color, GATHERS)
    else if (isBlow) language.blow(kit, place, color, weight)
    else this.pulse(style)

    if (isBlow && info.look === 'slash' && place.area.kind === KIND.cone) {
      kit.decals.swing(at[0], 0.9, at[1], dir[0], dir[1], place.area.a, place.area.b, kit.now, 0.26 + weight * 0.05, color)
    }
  }

  /** The explosion around somebody, such as the one of the explosive arrows. */
  burst(who: number, x: number, z: number, radius: number): void {
    const { rune } = this.context.info.fighters[who]!
    const { place } = this
    place.x = x
    place.z = z
    place.area.kind = KIND.circle
    place.area.a = radius
    place.area.b = 0
    LANGUAGES[rune].blow(this.kit, place, RUNES[rune], 0)
  }

  hit(target: number, spell: number | null): void {
    const { kit, point } = this
    if (kit.now - this.hitAt[target]! < HIT_EVERY) return
    this.hitAt[target] = kit.now
    this.context.anchor(target, 'chest', point)
    const style = spell === null ? undefined : this.styles[spell]
    if (style) {
      style.language.hit(kit, point.x, point.y, point.z, style.color)
      return
    }
    // A simple attack, or something that hurts little by little.
    for (let i = 0; i < 2; i++) {
      kit.particles.emit(
        SPARK, point.x, point.y, point.z, wander(3), between(1, 3), wander(3), kit.now, between(0.18, 0.3), 0.08, WHITE,
      )
    }
  }

  healed(target: number): void {
    const { kit, point } = this
    if (kit.now - this.healedAt[target]! < HEAL_EVERY) return
    this.healedAt[target] = kit.now
    this.context.anchor(target, 'chest', point)
    for (let i = 0; i < 3; i++) {
      kit.particles.emit(
        CROSS, point.x + wander(0.45), point.y + wander(0.3), point.z + wander(0.45), 0, between(0.7, 1.2), 0,
        kit.now + i * 0.07, between(0.6, 0.85), between(0.2, 0.3), HEAL,
      )
    }
  }

  cleansed(target: number): void {
    const { kit, point } = this
    this.context.anchor(target, 'feet', point)
    kit.decals.round(PATTERN.ring, point.x, point.z, 1.3, kit.now, 0.6, WHITE, 0.8)
    for (let i = kit.particles.many(5); i > 0; i--) {
      LANGUAGES.holy.rise(kit, point.x + wander(0.5), point.z + wander(0.5), WHITE, kit.now)
    }
  }

  shoved(target: number): void {
    const { kit, point } = this
    this.context.anchor(target, 'feet', point)
    for (let i = kit.particles.many(3); i > 0; i--) LANGUAGES.stone.trail(kit, point.x, 0.35, point.z, 0.35, RUNES.stone)
  }

  /** The blade of a simple attack. */
  swing(who: number, target: number, color: Tint): void {
    const { kit, point } = this
    this.context.anchor(target, 'feet', point)
    const [toX, toZ] = [point.x, point.z]
    this.context.anchor(who, 'feet', point)
    const away = Math.hypot(toX - point.x, toZ - point.z)
    if (away < 0.01) return
    const [dirX, dirZ] = [(toX - point.x) / away, (toZ - point.z) / away]
    kit.decals.swing(point.x, 0.95, point.z, dirX, dirZ, 1.8, 1, kit.now, 0.22, color)
  }

  /** The same area struck again and again: a beat, not a new explosion. */
  private pulse({ language, color }: Style): void {
    const { kit, place } = this
    kit.decals.mark(PATTERN.flash, place, kit.now, 0.4, color, 0.2)
    for (let i = kit.particles.many(fit(sizeOf(place.area), 0.25, 2, 7)); i > 0; i--) {
      const { x, z, far } = inside(place)
      language.rise(kit, x, z, color, kit.now + far * 0.1)
    }
  }

  private rain({ language, color }: Style): void {
    const { kit, place } = this
    for (let i = kit.particles.many(13); i > 0; i--) {
      const { x, z } = inside(place)
      const birth = kit.now + Math.random() * 0.3
      // They come from a little to the left, all together.
      kit.particles.emit(DROP, x - 1.1, 5, z + 1.1, 5.5, -24, -5.5, birth, 0.2, 0.15, color)
      if (i % 2) language.rise(kit, x, z, color, birth + 0.17)
    }
    kit.decals.mark(PATTERN.flash, place, kit.now + 0.1, 0.35, color, 0.18)
  }

  /** On who strengthens itself, or is helped by somebody. */
  private aura(x: number, z: number, { language, color }: Style): void {
    const { kit } = this
    kit.decals.round(PATTERN.ring, x, z, 1.25, kit.now, 0.5, color, 0.85)
    for (let i = kit.particles.many(6); i > 0; i--) {
      language.rise(kit, x + wander(0.6), z + wander(0.6), color, kit.now + Math.random() * 0.2)
    }
  }

  private keyOf(who: number, spell: number): number {
    const slot = this.context.info.fighters[who]?.spells.indexOf(spell) ?? 0
    return who * SLOTS_EACH + Math.max(0, slot)
  }
}
