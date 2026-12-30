import { RUNE_COLORS, type HudSettings } from '../contracts'
import type { BattleOptions, RuneKey } from '../protocol'
import { choiceFrom, roleFor, runes, sizes, weapons, weaponOptions, type Choice } from './choices'
import { button, element, hide, readSaved, save } from './dom'
import { icon, runeLook } from './icons'

export const color = (value: number) => `#${value.toString(16).padStart(6, '0')}`

function field(parent: HTMLElement, name: string) {
  const group = element(parent, 'fieldset')
  element(group, 'legend', '', name)
  return group
}

function radio(parent: HTMLElement, name: string, value: string) {
  const label = element(parent, 'label', 'hud-choice')
  const input = element(label, 'input')
  input.type = 'radio'
  input.name = name
  input.value = value
  return { label, input }
}

export function choose(panel: HTMLElement): Promise<BattleOptions> {
  const last = choiceFrom(readSaved('choice'))
  const rune = last.role === 'tank' ? 'stone' : last.role === 'healer' ? 'holy' : last.role === 'support' ? 'arcane' : 'fire'
  panel.replaceChildren()
  element(panel, 'h1', '', 'Drago di Cenere')
  const form = element(panel, 'form')
  const cards = field(form, 'Scegli una runa')
  cards.className = 'hud-runes'
  for (const key of Object.keys(runes) as RuneKey[]) {
    const { input, label } = radio(cards, 'rune', key)
    const copy = runes[key]
    input.checked = rune === key
    label.style.setProperty('--rune', color(RUNE_COLORS[key]))
    icon(label, runeLook[key])
    element(label, 'strong', '', `${copy.name} · ${copy.role}`)
    element(label, 'b', '', copy.verb)
    element(label, 'span', '', copy.does)
    element(label, 'small', '', copy.never)
  }
  element(form, 'p', 'hud-note', 'Morsa e Mareggiata mantengono il proprio controllo, tranne dove Arcana lo cambia. Santuario è uguale per tutte le rune.')
  const equipment = element(form, 'div', 'hud-equipment')
  const range = field(equipment, 'Distanza')
  const near = radio(range, 'distance', 'melee')
  near.label.append('Da vicino')
  const far = radio(range, 'distance', 'ranged')
  far.label.append('Da lontano')
  far.input.checked = last.role === 'ranged'
  near.input.checked = !far.input.checked
  const gear = field(equipment, 'Arma')
  const select = element(gear, 'select')
  select.setAttribute('aria-label', 'Arma')
  const army = field(equipment, 'Combattenti per parte')
  for (const size of sizes) {
    const { input, label } = radio(army, 'size', String(size))
    label.append(String(size))
    input.checked = last.size === size
  }
  let choice: Choice = last
  const refresh = () => {
    const data = new FormData(form)
    const key = data.get('rune') as RuneKey
    const role = roleFor(key, data.get('distance') === 'ranged' ? 'ranged' : 'melee')
    hide(range, key !== 'fire')
    choice = choiceFrom({ role, weapon: select.value || choice.weapon, size: Number(data.get('size')) })
    if (select.dataset.role !== role) {
      select.dataset.role = role
      select.replaceChildren()
      for (const weapon of weaponOptions(role)) {
        const option = element(select, 'option', '', weapons[weapon])
        option.value = weapon
      }
    }
    select.value = choice.weapon
  }
  form.addEventListener('change', refresh)
  refresh()
  return new Promise((resolve) => {
    const start = (watch: boolean) => {
      refresh()
      save('choice', choice)
      resolve({
        size: choice.size, seed: Math.floor(Math.random() * 0x100000000),
        hero: watch ? null : { role: choice.role, weapon: choice.weapon },
      })
    }
    const actions = element(form, 'div', 'hud-actions')
    const fight = element(actions, 'button', 'hud-primary', 'Combatti')
    fight.type = 'submit'
    button(actions, 'Guarda soltanto', () => start(true))
    form.addEventListener('submit', (event) => {
      event.preventDefault()
      start(false)
    })
    panel.querySelector<HTMLInputElement>('input:checked')?.focus()
  })
}

export function createSettings(root: HTMLElement): HudSettings {
  const stored = readSaved('settings') as Partial<HudSettings> | null
  const settings: HudSettings = {
    shakes: stored?.shakes !== false, quickCast: stored?.quickCast === true, numbers: stored?.numbers === true,
  }
  const details = element(root, 'details', 'hud-settings hud-panel')
  element(details, 'summary', '', 'Impostazioni')
  const labels = { shakes: 'Vibrazione della camera', quickCast: 'Lancio rapido', numbers: 'Tutti i numeri' }
  for (const key of Object.keys(labels) as (keyof HudSettings)[]) {
    const label = element(details, 'label')
    const input = element(label, 'input')
    input.type = 'checkbox'
    input.checked = settings[key]
    label.append(labels[key])
    input.addEventListener('change', () => {
      settings[key] = input.checked
      save('settings', settings)
    })
  }
  return settings
}
