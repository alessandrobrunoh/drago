/** What each fighter carries: shield, ice, and a sign for each status that matters. */

import { Vector3 } from 'three'
import type { EffectsContext } from '../contracts'
import { FIELD, FLAG, STRIDE } from '../protocol'
import { CELL } from './atlas'
import type { Kit } from './kit'
import { PATTERN } from './layers/decals'
import { ICE, PALE_VIOLET, ROOTS, RUNES, SHIELD, STUN } from './palette'
import { between, wander } from './place'
import { arcane } from './runes/arcane'
import { fire } from './runes/fire'

/** Flames in a second on who burns. */
const BURNS = 7
/** Share of the health at which a shield is as bright as it gets. */
const THICK = 0.25
/** The right of the screen, which never turns. */
const RIGHT = Math.SQRT1_2
const SHAKE = 0.35

export class Statuses {
  private readonly flags: Int32Array
  private readonly shields: Float32Array
  /** When each one was hit on the shield, and when it was rooted. */
  private readonly struck: Float32Array
  private readonly rooted: Float32Array
  private readonly owed: Float32Array
  private readonly feet = new Vector3()
  private readonly head = new Vector3()

  constructor(private readonly kit: Kit, private readonly context: EffectsContext) {
    const count = context.info.fighters.length
    this.flags = new Int32Array(count)
    this.shields = new Float32Array(count)
    this.struck = new Float32Array(count).fill(-10)
    this.rooted = new Float32Array(count)
    this.owed = new Float32Array(count)
  }

  absorbed(id: number): void {
    this.struck[id] = this.kit.now
  }

  /** What has just begun or ended, at each step. */
  handle(numbers: Float32Array): void {
    const { kit, context, feet } = this
    for (let id = 0; id < this.flags.length; id++) {
      const flags = numbers[id * STRIDE + FIELD.flags]!
      const fresh = flags & ~this.flags[id]!
      this.flags[id] = flags
      if (fresh & FLAG.rooted) this.rooted[id] = kit.now
      if (fresh & FLAG.stunned) {
        context.shakeAt([numbers[id * STRIDE + FIELD.x]!, numbers[id * STRIDE + FIELD.y]!], SHAKE)
      }

      const shield = numbers[id * STRIDE + FIELD.shield]!
      const isBroken = this.shields[id]! > 0 && shield <= 0 && !(flags & FLAG.dead)
      this.shields[id] = shield
      if (!isBroken) continue
      context.anchor(id, 'feet', feet)
      kit.decals.round(PATTERN.ring, feet.x, feet.z, 1.2, kit.now, 0.35, SHIELD, 0.6)
    }
  }

  update(numbers: Float32Array, delta: number): void {
    const { kit, context, feet, head } = this
    const { now, bubbles, decals } = kit
    for (let id = 0; id < this.flags.length; id++) {
      const at = id * STRIDE
      const flags = this.flags[id]!
      const shield = numbers[at + FIELD.shield]!
      if (flags & FLAG.dead || !(shield > 0 || flags & SHOWN)) continue
      context.anchor(id, 'feet', feet)
      context.anchor(id, 'head', head)
      const { x, z } = feet
      const top = head.y

      if (flags & FLAG.untouchable) {
        bubbles.put(x, top * 0.5, z, top * 0.58, ICE, 1, 0, true)
      } else if (shield > 0) {
        const thick = Math.min(1, shield / (numbers[at + FIELD.maxHealth]! * THICK))
        const blow = Math.exp(-Math.max(0, now - this.struck[id]!) * 7)
        bubbles.put(x, top * 0.5, z, top * 0.56, SHIELD, 0.6 + 0.4 * thick, blow, false)
      }
      if (flags & FLAG.rooted) decals.under(PATTERN.roots, x, z, 0.95, this.rooted[id]!, ROOTS, 0.95)
      if (flags & FLAG.marked) decals.under(PATTERN.mark, x, z, 1.05, 0, RUNES.arcane, 0.95)
      if (flags & FLAG.stunned) this.stars(x, top + 0.22, z)
      if (flags & FLAG.silenced) {
        const size = 0.62 + 0.04 * Math.sin(now * 6)
        kit.particles.sign(CELL.silenced, x, top + (flags & FLAG.stunned ? 0.85 : 0.5), z, size, PALE_VIOLET, 1)
      }
      if (flags & FLAG.surging) this.chevrons(id, x, z)
      if (flags & FLAG.burning) this.burn(id, x, top, z, delta)
    }
  }

  /** Three stars that go around the head. */
  private stars(x: number, y: number, z: number): void {
    for (let i = 0; i < 3; i++) {
      const angle = this.kit.now * 4.2 + (i * Math.PI * 2) / 3
      this.kit.particles.sign(CELL.star, x + Math.cos(angle) * 0.42, y, z + Math.sin(angle) * 0.42, 0.36, STUN, 1)
    }
  }

  /** Two arrows that go up, one on each side of the body. */
  private chevrons(id: number, x: number, z: number): void {
    for (let i = 0; i < 2; i++) {
      const share = (this.kit.now * 0.9 + i * 0.5 + id * 0.37) % 1
      const aside = (i ? 0.58 : -0.58) * RIGHT
      const strength = Math.sin(share * Math.PI) * 0.85
      this.kit.particles.sign(CELL.chevron, x + aside, 0.3 + share * 1.4, z - aside, 0.34, PALE_VIOLET, strength)
    }
  }

  private burn(id: number, x: number, top: number, z: number, delta: number): void {
    this.owed[id]! += delta * BURNS
    while (this.owed[id]! >= 1) {
      this.owed[id]! -= 1
      fire.trail(this.kit, x + wander(0.2), between(0.25, top * 0.75), z + wander(0.2), 0.12, RUNES.fire)
    }
  }

  /** Lost all at once: the buffs of who is hit by a purge. */
  purged(id: number): void {
    const { kit, context, feet, head } = this
    context.anchor(id, 'feet', feet)
    context.anchor(id, 'chest', head)
    kit.decals.round(PATTERN.implosion, feet.x, feet.z, 1.2, kit.now, 0.4, RUNES.arcane, 0.9)
    arcane.hit(kit, head.x, head.y, head.z, RUNES.arcane)
  }
}
const SHOWN =
  FLAG.stunned | FLAG.silenced | FLAG.rooted | FLAG.burning | FLAG.marked | FLAG.surging | FLAG.untouchable
