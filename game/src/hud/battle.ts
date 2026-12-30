import { RUNE_COLORS, SIDE_COLORS, type HudContext, type HudSettings, type Moment } from '../contracts'
import { FIELD, FLAG, SLOTS, type BattleInfo, type FighterInfo, type Frame, type Slot, type SpellInfo } from '../protocol'
import { roles, runes } from './choices'
import { attr, button, element, hide, property, text } from './dom'
import { at, clockText, fraction, secondsText, sides } from './format'
import { icon, roleLook, setLook } from './icons'
import { color } from './menu'
import { overhead } from './overhead'

function gauge(parent: HTMLElement, label: string, kind: string) {
  const bar = element(parent, 'div', `hud-gauge hud-${kind}`)
  const value = element(bar, 'span')
  return (amount: number, max: number, caption = `${label} ${Math.round(amount)} / ${Math.round(max)}`) => {
    property(bar, '--fill', `${Math.round(fraction(amount, max) * 100)}%`)
    text(value, caption)
  }
}

function fighterName(fighter: FighterInfo | undefined) {
  return !fighter ? '—' : fighter.isHero ? 'Tu' : `${sides[fighter.side]} · ${fighter.id + 1}`
}

function unitRow(root: HTMLElement, fighter: FighterInfo) {
  const row = element(root, 'div', 'hud-unit')
  row.style.setProperty('--rune', color(RUNE_COLORS[fighter.rune]))
  icon(row, roleLook[fighter.role])
  const detail = element(row, 'div')
  element(detail, 'strong', '', fighterName(fighter))
  element(detail, 'small', '', `${roles[fighter.role]} · ${runes[fighter.rune].name}`)
  const health = gauge(detail, 'Vita', 'health')
  return (frame: Frame) => health(at(frame, fighter.id, FIELD.health), at(frame, fighter.id, FIELD.maxHealth))
}

function ability(parent: HTMLElement, slot: Slot, press: HudContext['press']) {
  const cell = element(parent, 'div', 'hud-ability')
  const key = button(cell, '', () => press(slot), 'hud-key')
  const glyph = icon(key, 'arcane')
  element(key, 'kbd', '', SLOTS[slot])
  const name = element(key, 'strong')
  const state = element(key, 'small', 'hud-key-state')
  const tooltip = element(cell, 'div', 'hud-tip hud-panel')
  tooltip.id = `hud-tip-${slot}`
  tooltip.role = 'tooltip'
  attr(key, 'aria-describedby', tooltip.id)
  const description = element(tooltip, 'p')
  const cost = element(tooltip, 'p')
  let shown: SpellInfo | undefined
  return (spell: SpellInfo | undefined, left: number, total: number, blocked: string, on: boolean, aimed: boolean) => {
    if (spell !== shown) {
      shown = spell
      if (spell) {
        setLook(glyph, spell.look)
        property(key, '--rune', spell.rune ? color(RUNE_COLORS[spell.rune]) : '#eaca91')
        text(name, spell.name)
        text(description, spell.description)
        text(cost, `Mana: ${spell.mana} · Ricarica: ${secondsText(spell.cooldown)} · Lancio: ${spell.castTime ? secondsText(spell.castTime) : 'istantaneo'}`)
      }
    }
    hide(cell, !spell)
    const timer = left > 0 ? secondsText(left) : ''
    const mode = blocked || (aimed ? 'In mira' : on ? 'Attiva' : '')
    text(state, [timer, mode].filter(Boolean).join(' · '))
    attr(key, 'data-blocked', String(Boolean(blocked)))
    attr(key, 'data-aimed', String(aimed))
    attr(key, 'data-on', String(on))
    attr(key, 'aria-label', [SLOTS[slot], spell?.name, mode].filter(Boolean).join(' · '))
    property(key, '--sweep', `${Math.round(fraction(left, total) * 100)}%`)
  }
}

export function battle(root: HTMLElement, context: HudContext, info: BattleInfo, settings: HudSettings) {
  const layer = element(root, 'div', 'hud-battle')
  const canvas = element(layer, 'canvas', 'hud-overhead')
  canvas.setAttribute('aria-hidden', 'true')
  const sky = overhead(canvas, context, info)
  const top = element(layer, 'div', 'hud-top')
  const score = element(top, 'div', 'hud-score hud-panel')
  const blue = element(score, 'strong')
  blue.style.color = color(SIDE_COLORS[0])
  const clock = element(score, 'time')
  const red = element(score, 'strong')
  red.style.color = color(SIDE_COLORS[1])
  const countdown = element(top, 'div', 'hud-countdown')
  const targetPanel = element(top, 'div', 'hud-target hud-panel')
  const targetHealth = gauge(targetPanel, 'Vita', 'health')
  const targetName = element(targetPanel, 'strong')
  hide(targetPanel, true)
  const feed = element(layer, 'ol', 'hud-feed')
  feed.setAttribute('aria-label', 'Ultime cadute')
  const hero = info.hero === null ? undefined : info.fighters[info.hero]
  const bottom = element(layer, 'div', 'hud-bottom')
  const refusal = element(bottom, 'p', 'hud-refusal')
  refusal.role = 'status'
  const statuses = element(bottom, 'div', 'hud-statuses')
  statuses.setAttribute('aria-label', 'Effetti in corso')
  const cast = element(bottom, 'div', 'hud-cast hud-panel')
  const castBar = gauge(cast, '', 'casting')
  hide(cast, true)
  const tray = element(bottom, 'div', 'hud-tray hud-panel')
  const resources = element(tray, 'div', 'hud-resources')
  const health = gauge(resources, 'Vita', 'health')
  const mana = gauge(resources, 'Mana', 'mana')
  const shield = gauge(resources, 'Scudo', 'shield')
  const keys = element(tray, 'div', 'hud-keys')
  const updateKeys = SLOTS.map((_, slot) => ability(keys, slot as Slot, context.press))
  const party = element(layer, 'aside', 'hud-party hud-panel')
  element(party, 'h2', '', 'Gruppo')
  const allies = hero ? info.fighters.filter((f) => f.side === hero.side && f.party === hero.party) : []
  const updateParty = allies.map((fighter) => unitRow(party, fighter))
  hide(party, !hero)
  hide(bottom, !hero)
  let aimed: Slot | null = null
  let target: number | null = null
  let message = ''
  let messageUntil = 0
  const chips = new Map<number, { node: HTMLElement; label: HTMLElement }>()

  function handle(frame: Frame) {
    for (const event of frame.events) {
      sky.record(event, frame, settings.numbers)
      if (event.type === 'refused') {
        message = event.text
        messageUntil = frame.clock + 2.2
      } else if (event.type === 'died') {
        const victim = fighterName(info.fighters[event.who])
        const killer = event.by === null ? null : fighterName(info.fighters[event.by])
        const item = document.createElement('li')
        item.textContent = killer ? `${killer} → ${victim}` : `${victim} cade`
        feed.prepend(item)
        if (feed.childElementCount > 5) feed.lastElementChild?.remove()
      }
    }
  }

  function update(moment: Moment) {
    const frame = moment.next
    sky.update(moment, settings.numbers)
    text(blue, `${sides[0]} ${frame.score.alive[0]}`)
    text(red, `${frame.score.alive[1]} ${sides[1]}`)
    text(clock, clockText(frame.clock))
    const left = Math.ceil(info.lineup - frame.clock)
    text(countdown, left > 0 ? `Si parte tra ${left}` : '')
    const selected = target === null ? undefined : info.fighters[target]
    hide(targetPanel, !selected)
    if (selected) {
      text(targetName, `${fighterName(selected)} · ${roles[selected.role]}`)
      property(targetName, '--side', color(SIDE_COLORS[selected.side]))
      targetHealth(at(frame, selected.id, FIELD.health), at(frame, selected.id, FIELD.maxHealth))
    }
    if (!hero) return
    for (const render of updateParty) render(frame)
    const id = hero.id
    const maxHealth = at(frame, id, FIELD.maxHealth)
    const shieldPoints = at(frame, id, FIELD.shield)
    health(at(frame, id, FIELD.health), maxHealth)
    mana(at(frame, id, FIELD.mana), at(frame, id, FIELD.maxMana))
    shield(shieldPoints, maxHealth, `Scudo ${Math.round(shieldPoints)}`)
    text(refusal, frame.clock < messageUntil ? message : '')
    const flags = at(frame, id, FIELD.flags)
    const lock = flags & FLAG.dead ? 'Caduto' : flags & FLAG.stunned ? 'Stordito' : flags & FLAG.silenced ? 'Silenziato' : ''
    const casting = Boolean(flags & (FLAG.casting | FLAG.channelling))
    hide(cast, !casting)
    if (casting) {
      const current = info.spells[at(frame, id, FIELD.spell)]
      castBar(at(frame, id, FIELD.progress), 1, current?.name ?? 'Lancio')
    }
    updateKeys.forEach((render, slot) => {
      const state = frame.hero?.slots[slot]
      const spell = info.spells[state?.spell ?? hero.spells[slot]!]
      render(spell, state?.left ?? 0, state?.total ?? 0, lock || (state?.canAfford === false ? 'Mana insufficiente' : ''),
        state?.isOn ?? false, aimed === slot)
    })
    const active = frame.hero?.statuses ?? []
    for (const [id, chip] of chips) {
      if (!active.some(({ status }) => status === id)) {
        chip.node.remove()
        chips.delete(id)
      }
    }
    for (const state of active) {
      const status = info.statuses[state.status]
      if (!status) continue
      let chip = chips.get(state.status)
      if (!chip) {
        const node = element(statuses, 'span', `hud-status ${status.isDebuff ? 'hud-debuff' : ''}`)
        icon(node, status.isDebuff ? 'dark' : 'light')
        chip = { node, label: element(node, 'span') }
        chips.set(state.status, chip)
      }
      text(chip.label, `${status.name} · ${secondsText(state.left)}${state.stacks > 1 ? ` · ×${state.stacks}` : ''}`)
    }
  }

  return {
    handle, update,
    aiming(slot: Slot | null) { aimed = slot },
    setTarget(id: number | null) { target = id },
    dispose() { sky.dispose(); layer.remove() },
  }
}
