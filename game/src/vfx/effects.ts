/** Gives each event of the battle to who draws it. */

import { Vector3, type Object3D } from 'three'
import type { Effects, EffectsContext, Moment } from '../contracts'
import type { Frame, SimEvent } from '../protocol'
import { Blows } from './blows'
import { Casts } from './casts'
import { Kit } from './kit'
import { Missiles, MISSILES_EACH, NEAR, SHOTS_EACH } from './missiles'
import { RUNES } from './palette'
import { Preview } from './preview'
import { Eyes, styleOf, type Style } from './spells'
import { Statuses } from './statuses'
import { Zones, ZONES_EACH } from './zones'

/** The arrow of the dragon shakes as it leaves: it has no area to strike. */
const DRAGON_WIDTH = 1.5
const DRAGON_SHAKE = 0.35

export class BattleEffects implements Effects {
  private readonly kit: Kit
  private readonly styles: Style[]
  private readonly casts: Casts
  private readonly zones: Zones
  private readonly missiles: Missiles
  private readonly blows: Blows
  private readonly statuses: Statuses
  private readonly aiming: Preview
  private readonly here = new Vector3()
  private readonly there = new Vector3()

  constructor(private readonly context: EffectsContext) {
    const { info } = context
    const fighters = info.fighters.length
    const zones = fighters * ZONES_EACH
    const missiles = fighters * MISSILES_EACH
    const shots = fighters * SHOTS_EACH
    this.kit = new Kit({ fighters, zones, missiles, shots })
    this.styles = info.spells.map((spell, number) => styleOf(spell, number, info))
    const eyes = new Eyes(info)
    this.casts = new Casts(this.kit, context, this.styles, eyes)
    this.zones = new Zones(this.kit, context, this.styles, eyes, zones)
    this.missiles = new Missiles(this.kit, context, this.styles, eyes, missiles, shots)
    this.blows = new Blows(this.kit, context, this.styles)
    this.statuses = new Statuses(this.kit, context)
    this.aiming = new Preview(this.kit, this.styles, info.hero)
  }

  get root(): Object3D {
    return this.kit.root
  }

  handle(frame: Frame): void {
    this.kit.now = frame.clock
    for (const event of frame.events) this.receive(event)
    this.casts.check(frame.fighters)
    this.statuses.handle(frame.fighters)
  }

  update({ previous, next, alpha, delta }: Moment): void {
    const { kit, casts, zones, here } = this
    const { fighters } = next
    // The clock of the rules, so that a missile is where they say it is.
    kit.begin(previous.clock + (next.clock - previous.clock) * alpha, delta)
    zones.update(fighters, delta, here)
    this.statuses.update(fighters, delta)
    // The order is the one in which they cover each other.
    zones.draw(false)
    casts.draw(false, here)
    this.missiles.update()
    zones.draw(true)
    casts.draw(true, here)
    this.aiming.draw(fighters)
    kit.flush()
  }

  preview(aim: Parameters<Effects['preview']>[0]): void {
    this.aiming.set(aim)
  }

  dispose(): void {
    this.kit.root.removeFromParent()
    this.kit.dispose()
  }

  private receive(event: SimEvent): void {
    const { casts, zones, missiles, blows, statuses, context } = this
    switch (event.type) {
      case 'cast':
        casts.begin(event)
        break
      case 'released':
        casts.end(event.who, event.spell)
        blows.released(event.who, event.spell)
        break
      case 'interrupted':
        casts.end(event.who, event.spell)
        break
      case 'step':
        blows.step(event)
        break
      case 'zone':
        zones.add(event)
        break
      case 'missile':
        missiles.add(event)
        if (event.width > DRAGON_WIDTH && this.styles[event.spell]?.isGreat) context.shakeAt(event.from, DRAGON_SHAKE)
        break
      case 'gone':
        if (!zones.end(event.id)) missiles.end(event.id)
        break
      case 'burst':
        blows.burst(event.who, event.at[0], event.at[1], event.radius)
        break
      case 'attack':
        this.attack(event.who, event.target)
        break
      case 'damage':
        blows.hit(event.target, event.spell)
        break
      case 'absorbed':
        statuses.absorbed(event.target)
        break
      case 'heal':
        blows.healed(event.target)
        break
      case 'shoved':
        blows.shoved(event.target)
        break
      case 'cleansed':
        blows.cleansed(event.target)
        break
      case 'purged':
        statuses.purged(event.target)
        break
    }
  }

  /** A blade, an arrow, or what a staff throws at who is not near. */
  private attack(who: number, target: number): void {
    const { context, here, there } = this
    const { weapon, rune } = context.info.fighters[who]!
    const isBow = weapon === 'recurve' || weapon === 'longbow'
    const isStaff = weapon === 'crook' || weapon === 'rod'
    context.anchor(who, 'feet', here)
    context.anchor(target, 'feet', there)
    if (isBow || (isStaff && here.distanceTo(there) > NEAR)) this.missiles.shoot(who, target, isBow)
    else this.blows.swing(who, target, RUNES[rune])
  }
}
