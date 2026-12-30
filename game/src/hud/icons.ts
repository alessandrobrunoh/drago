import type { Look, Role, RuneKey } from '../protocol'

const paths: Record<Look, string> = {
  slash: 'M4 20L19 5l1-2-3 1L4 17m3-2 5 5M3 21l4-4',
  arrow: 'M4 20L20 4m-7 0h7v7M4 14v6h6',
  light: 'M10 3h4v7h7v4h-7v7h-4v-7H3v-4h7z',
  fire: 'M12 2c2 6 8 7 8 13a8 7 0 0 1-16 0c0-3 2-5 4-7 0 3 2 4 2 4 3-3 2-10 2-10z',
  frost: 'M12 2v20M3 7l18 10M3 17 21 7M9 4l3 3 3-3m-6 16 3-3 3 3',
  dark: 'M19 16A9 9 0 0 1 8 5a9 9 0 1 0 11 11z',
  stone: 'M4 5l8-2 8 2v8c0 3-4 7-8 9-4-2-8-6-8-9z',
  rage: 'M14 2 5 14h6l-1 8 9-12h-6z',
  leaf: 'M4 20C3 8 9 4 21 3c-1 12-5 18-17 17zm0 0L16 8',
  arcane: 'M12 2 22 12 12 22 2 12zM12 7l5 5-5 5-5-5z',
}

export const roleLook: Record<Role, Look> = {
  tank: 'stone', melee: 'slash', ranged: 'arrow', healer: 'light', support: 'arcane',
}
export const runeLook: Record<RuneKey, Look> = { fire: 'fire', stone: 'stone', holy: 'light', arcane: 'arcane' }

export function icon(parent: HTMLElement, look: Look) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  const path = document.createElementNS(svg.namespaceURI, 'path')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('aria-hidden', 'true')
  path.setAttribute('d', paths[look])
  svg.append(path)
  parent.append(svg)
  return path
}

export function setLook(path: Element, look: Look) {
  if (path.getAttribute('d') !== paths[look]) path.setAttribute('d', paths[look])
}

export function canvasIcons() {
  return new Map(Object.entries(paths).map(([look, path]) => [look, new Path2D(path)] as const))
}
