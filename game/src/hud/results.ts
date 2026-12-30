import type { BattleInfo, FighterScore, Frame, Side } from '../protocol'
import { roles } from './choices'
import { button, element } from './dom'
import { sides, sortScores, type Metric } from './format'

const metrics: [Metric, string][] = [
  ['kills', 'Uccisioni'], ['deaths', 'Morti'], ['damage', 'Danni'], ['healing', 'Cure'], ['shielding', 'Scudi'],
]

export function finish(panel: HTMLElement, info: BattleInfo, frame: Frame, scores: FighterScore[]) {
  panel.replaceChildren()
  const { winner } = frame.score
  const heading = element(panel, 'h1', '', winner == null ? 'Pareggio' : `Vincono i ${sides[winner]}`)
  const actions = element(panel, 'div', 'hud-actions')
  const tables = element(panel, 'div', 'hud-tables')
  for (const side of [0, 1] as const) {
    scoreTable(tables, side, info, scores.filter(({ id }) => info.fighters[id]?.side === side))
  }
  return new Promise<'again' | 'menu'>((resolve) => {
    button(actions, 'Ancora', () => resolve('again'), 'hud-primary').focus()
    button(actions, 'Cambia ruolo', () => resolve('menu'))
    heading.id = 'hud-result'
    panel.setAttribute('aria-labelledby', heading.id)
  })
}

function scoreTable(parent: HTMLElement, side: Side, info: BattleInfo, scores: FighterScore[]) {
  const table = element(parent, 'table')
  element(table, 'caption', '', sides[side])
  const head = element(element(table, 'thead'), 'tr')
  element(head, 'th', '', 'Ruolo').scope = 'col'
  const body = element(table, 'tbody')
  const headers = new Map<Metric, HTMLTableCellElement>()
  let metric: Metric = 'kills'
  let ascending = false
  for (const [key, label] of metrics) {
    const th = element(head, 'th')
    th.scope = 'col'
    headers.set(key, th)
    button(th, label, () => {
      ascending = metric === key && !ascending
      metric = key
      render()
    })
  }
  function render() {
    for (const [key, th] of headers) {
      if (key === metric) th.setAttribute('aria-sort', ascending ? 'ascending' : 'descending')
      else th.removeAttribute('aria-sort')
    }
    body.replaceChildren()
    for (const score of sortScores(scores, metric, ascending)) {
      const fighter = info.fighters[score.id]
      if (!fighter) continue
      const own = score.id === info.hero
      const row = element(body, 'tr', own ? 'hud-own' : '')
      element(row, 'th', '', `${roles[fighter.role]} · ${own ? 'Tu' : fighter.id + 1}`).scope = 'row'
      for (const [key] of metrics) element(row, 'td', '', String(Math.round(score[key])))
    }
  }
  render()
}
