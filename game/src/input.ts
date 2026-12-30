/** Mouse and keys of the hero, turned into orders for the rules. */

import type { Effects, Fighters, Hud, Stage } from './contracts'
import { FIELD, FLAG, SLOTS, STRIDE, type BattleInfo, type Frame, type Point, type Side, type Simulation, type Slot } from './protocol'

/** Tiles from the mouse within which somebody is under it. */
const UNDER = 1.3
/** The same for the nearest enemy, with the space bar. */
const NEAR = 12
/** Seconds between two orders while the button is held down. */
const REPEAT = 0.1

interface Context {
  canvas: HTMLCanvasElement
  simulation: Simulation
  stage: Stage
  fighters: Fighters
  effects: Effects
  hud: Hud
  info: BattleInfo
  now(): Frame
}

export interface Input {
  /** Called at each drawing. */
  update(): void
  press(slot: Slot): void
  stop(): void
}

export function listen({ canvas, simulation, stage, fighters, effects, hud, info, now }: Context): Input {
  const ending = new AbortController()
  const { signal } = ending
  const mouse = { x: innerWidth / 2, y: innerHeight / 2 }
  const hero = info.hero
  let walking = false
  let walkedAt = 0
  let aiming: { slot: Slot; first: Point | null } | null = null
  let target: number | null = null

  addEventListener('wheel', (event) => stage.zoom(Math.sign(event.deltaY)), { signal, passive: true })
  addEventListener('contextmenu', (event) => event.preventDefault(), { signal })
  addEventListener('pointermove', (event) => {
    mouse.x = event.clientX
    mouse.y = event.clientY
  }, { signal })

  if (hero === null) return { update() {}, press() {}, stop: () => ending.abort() }

  const own = info.fighters[hero]!
  const enemy: Side = own.side === 0 ? 1 : 0
  const pointed = () => stage.groundAt(mouse.x, mouse.y)
  const place = (): Point => {
    const { fighters: numbers } = now()
    return [numbers[hero * STRIDE + FIELD.x]!, numbers[hero * STRIDE + FIELD.y]!]
  }

  const select = (id: number | null) => {
    target = id
    fighters.highlight(id)
    hud.setTarget(id)
  }
  const aim = (next: typeof aiming) => {
    aiming = next
    hud.aiming(next?.slot ?? null)
    if (!next) effects.preview(null)
  }

  /** Who the spell is for: under the mouse, then the selected one. */
  const unit = (spell: number, at: Point): number | null => {
    const { targeting } = info.spells[spell]!
    if (targeting === 'ally') return fighters.nearest(at, own.side, UNDER) ?? hero
    if (targeting === 'enemy') return fighters.nearest(at, enemy, UNDER) ?? target ?? fighters.nearest(at, enemy, NEAR)
    return null
  }
  const cast = (slot: Slot, at: Point, second: Point | null) => {
    simulation.command({ type: 'cast', slot, at, second, target: unit(own.spells[slot], at) })
    aim(null)
  }

  const press = (slot: Slot) => {
    const at = pointed()
    if (!at) return
    const { targeting } = info.spells[own.spells[slot]]!
    if (targeting === 'caster') return cast(slot, place(), null)
    // The first press places the area, letting the key go or a click turns it.
    if (targeting === 'twoPoints') return aim({ slot, first: at })
    if (hud.settings.quickCast) return cast(slot, at, null)
    aim({ slot, first: null })
  }
  /** From the bar the mouse is on the key, not on the field: it is aimed after. */
  const pressOnBar = (slot: Slot) => {
    if (info.spells[own.spells[slot]]!.targeting === 'caster') press(slot)
    else aim({ slot, first: null })
  }
  /** Ends the aiming, with a click or with the key let go. */
  const confirm = () => {
    const at = pointed()
    if (!aiming || !at) return
    const { slot, first } = aiming
    if (first) cast(slot, first, at)
    // Chosen on the bar, it still has to be placed: the next click turns it.
    else if (info.spells[own.spells[slot]]!.targeting === 'twoPoints') aim({ slot, first: at })
    else cast(slot, at, null)
  }

  const walk = (held: boolean) => {
    const to = pointed()
    walkedAt = performance.now()
    if (to) simulation.command({ type: 'move', to, held })
  }
  const attack = (within: number) => {
    const at = pointed()
    const found = at && fighters.nearest(at, enemy, within)
    if (found === null || found === undefined) return
    select(found)
    simulation.command({ type: 'attack', target: found })
  }

  canvas.addEventListener('pointerdown', (event) => {
    if (event.button === 2) {
      if (aiming) return aim(null)
      walking = true
      walk(false)
    } else if (event.button === 0) {
      if (aiming) confirm()
      else attack(UNDER)
    }
  }, { signal })
  addEventListener('pointerup', (event) => {
    if (event.button === 2) walking = false
  }, { signal })
  addEventListener('blur', () => {
    walking = false
    aim(null)
  }, { signal })

  addEventListener('keydown', (event) => {
    if (event.repeat || event.ctrlKey || event.metaKey) return
    const slot = SLOTS.findIndex((key) => event.code === `Key${key}`)
    if (slot >= 0) press(slot as Slot)
    else if (event.code === 'KeyS') {
      aim(null)
      simulation.command({ type: 'stop' })
    } else if (event.code === 'Space') {
      event.preventDefault()
      attack(NEAR)
    } else if (event.code === 'Escape') {
      if (aiming) aim(null)
      else select(null)
    }
  }, { signal })
  addEventListener('keyup', (event) => {
    if (aiming?.first && event.code === `Key${SLOTS[aiming.slot]}`) confirm()
  }, { signal })

  return {
    update() {
      if (walking && performance.now() - walkedAt > REPEAT * 1000) walk(true)
      const isDead = (id: number) => (now().fighters[id * STRIDE + FIELD.flags]! & FLAG.dead) !== 0
      if (target !== null && isDead(target)) select(null)
      if (aiming && isDead(hero)) aim(null)
      if (!aiming) return
      const at = pointed()
      if (!at) return
      effects.preview({
        spell: own.spells[aiming.slot],
        from: place(),
        at: aiming.first ?? at,
        second: aiming.first ? at : null,
      })
    },
    press: pressOnBar,
    stop() {
      select(null)
      aim(null)
      ending.abort()
    },
  }
}
