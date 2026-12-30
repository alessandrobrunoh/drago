import type { Hud, HudContext } from '../contracts'
import type { BattleInfo } from '../protocol'
import { battle } from './battle'
import { element, hide, text } from './dom'
import { choose, createSettings } from './menu'
import { finish } from './results'
import './hud.css'

export function createHud(root: HTMLElement, context: HudContext): Hud {
  root.classList.add('drago-hud')
  const world = element(root, 'div')
  const loading = element(root, 'p', 'hud-loading hud-panel')
  loading.role = 'status'
  hide(loading, true)
  const panel = element(root, 'section', 'hud-screen hud-panel')
  hide(panel, true)
  const settings = createSettings(root)
  let live: ReturnType<typeof battle> | undefined
  let info: BattleInfo | undefined
  // The space bar works the control that has the focus, and does not attack. The
  // letters still cast.
  for (const type of ['keydown', 'keyup'] as const) root.addEventListener(type, (event) => {
    if (event.code !== 'Space' || !(event.target instanceof HTMLElement)) return
    if (event.target.closest('button, input, select, summary')) event.stopPropagation()
  })
  // After a click of the mouse in battle the space bar goes back to attacking.
  root.addEventListener('click', ({ detail }) => {
    if (live && detail > 0 && document.activeElement instanceof HTMLElement) document.activeElement.blur()
  })

  return {
    settings,
    choose() {
      panel.removeAttribute('aria-labelledby')
      hide(panel, false)
      return choose(panel)
    },
    loading(value) {
      text(loading, value ?? '')
      hide(loading, value === null)
    },
    start(next) {
      hide(panel, true)
      live?.dispose()
      info = next
      live = battle(world, context, next, settings)
    },
    handle(frame) { live?.handle(frame) },
    update(moment) { live?.update(moment) },
    aiming(slot) { live?.aiming(slot) },
    setTarget(id) { live?.setTarget(id) },
    finish(frame, scores) {
      live?.dispose()
      live = undefined
      if (!info) return Promise.resolve('menu')
      hide(panel, false)
      return finish(panel, info, frame, scores)
    },
  }
}
