import { Vector3 } from 'three'
import { SIDE_COLORS, RUNE_COLORS, type HudContext, type Moment } from '../contracts'
import { FIELD, FLAG, type BattleInfo, type Frame, type SimEvent } from '../protocol'
import { at, fraction } from './format'
import { canvasIcons, roleLook } from './icons'
import { color } from './menu'

type Pop = { id: number; source: number | null; time: number; label: string; ink: string; lane: number; heroEvent: boolean }
const LIFE = 0.9

export function overhead(canvas: HTMLCanvasElement, context: HudContext, info: BattleInfo) {
  const pen = canvas.getContext('2d')
  const point = new Vector3()
  const glyphs = canvasIcons()
  const sides = [color(SIDE_COLORS[0]), color(SIDE_COLORS[1])]
  const figures = info.fighters.map((fighter) => ({
    ...fighter, icon: glyphs.get(roleLook[fighter.role]), ink: color(RUNE_COLORS[fighter.rune]),
  }))
  const pops: Pop[] = []
  let lane = 0
  let width = 0
  let height = 0
  let scale = 1
  const observer = new ResizeObserver(([entry]) => {
    if (!entry) return
    width = entry.contentRect.width
    height = entry.contentRect.height
    scale = Math.min(window.devicePixelRatio || 1, 2)
    const w = Math.round(width * scale)
    const h = Math.round(height * scale)
    if (canvas.width !== w) canvas.width = w
    if (canvas.height !== h) canvas.height = h
  })
  if (pen) observer.observe(canvas)

  function project(id: number) {
    const p = context.toScreen(context.anchor(id, 'head', point))
    return p && p.x >= -48 && p.y >= -48 && p.x <= width + 48 && p.y <= height + 48 ? p : null
  }

  function record(event: SimEvent, frame: Frame, numbers: boolean) {
    if (event.type !== 'damage' && event.type !== 'heal' && event.type !== 'absorbed') return
    // The rules do not say whose shield stops a blow.
    const source = event.type === 'absorbed' ? null : event.who
    const heroEvent = info.hero !== null && (event.target === info.hero || source === info.hero)
    if ((!numbers && !heroEvent) || event.amount <= 0) return
    const ink = event.type === 'damage' ? '#ffd0aa' : event.type === 'heal' ? '#bdeaa1' : '#9fe4ff'
    const sign = event.type === 'damage' ? '−' : event.type === 'heal' ? '+' : ''
    pops.push({
      id: event.target, source, time: frame.clock,
      label: `${sign}${Math.round(event.amount)}`, ink, lane: lane++ % 5 - 2, heroEvent,
    })
    if (pops.length > 240) {
      const ambient = pops.findIndex((pop) => !pop.heroEvent)
      pops.splice(ambient < 0 ? 0 : ambient, 1)
    }
  }

  function update({ previous, next, alpha }: Moment, numbers: boolean) {
    if (!pen || !width || !height) return
    pen.setTransform(scale, 0, 0, scale, 0, 0)
    pen.clearRect(0, 0, width, height)
    for (const { id, side, icon, ink } of figures) {
      const flags = at(next, id, FIELD.flags)
      if (flags & FLAG.dead) continue
      const p = project(id)
      if (!p) continue
      const w = id === info.hero ? 46 : 36
      const x = Math.round(p.x - w / 2)
      const y = Math.round(p.y - 14)
      const max = at(next, id, FIELD.maxHealth)
      const hp = fraction(at(next, id, FIELD.health), max)
      const shield = fraction(at(next, id, FIELD.shield), max)
      pen.fillStyle = '#211813'
      pen.fillRect(x - 1, y - 1, w + 2, 7)
      pen.fillStyle = sides[side]!
      pen.fillRect(x, y, w * hp, 5)
      if (shield) {
        pen.fillStyle = '#d1eeff'
        pen.fillRect(x, y - 1, w * shield, 2)
      }
      if (flags & (FLAG.casting | FLAG.channelling)) {
        const progress = at(next, id, FIELD.progress)
        const same = at(previous, id, FIELD.spell) === at(next, id, FIELD.spell)
          && (at(previous, id, FIELD.flags) & (FLAG.casting | FLAG.channelling)) === (flags & (FLAG.casting | FLAG.channelling))
        const start = same ? at(previous, id, FIELD.progress) : progress
        pen.fillStyle = '#211813'
        pen.fillRect(x, y + 7, w, 4)
        pen.fillStyle = '#ffd478'
        pen.fillRect(x, y + 7, w * fraction(start + (progress - start) * alpha, 1), 3)
      }
      if (icon) {
        pen.save()
        pen.translate(x - 14, y - 3)
        pen.scale(0.48, 0.48)
        pen.lineWidth = 3
        pen.strokeStyle = ink
        pen.stroke(icon)
        pen.restore()
      }
    }
    const now = previous.clock + (next.clock - previous.clock) * alpha
    pen.font = 'bold 15px system-ui'
    pen.textAlign = 'center'
    pen.lineWidth = 3
    pen.strokeStyle = '#211813'
    while (pops[0] && now - pops[0].time >= LIFE) pops.shift()
    for (const pop of pops) {
      if (!numbers && !pop.heroEvent) continue
      const p = project(pop.id) ?? (pop.source === null ? null : project(pop.source))
      if (!p) continue
      const age = Math.max(0, now - pop.time)
      const x = p.x + pop.lane * 14
      const y = p.y - 23 - age * 45
      pen.globalAlpha = Math.min(1, (LIFE - age) * 3)
      pen.fillStyle = pop.ink
      pen.strokeText(pop.label, x, y)
      pen.fillText(pop.label, x, y)
    }
    pen.globalAlpha = 1
  }

  return { record, update, dispose: () => observer.disconnect() }
}
