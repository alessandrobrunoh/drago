import { STRIDE, type FighterScore, type Frame } from '../protocol'

export function clockText(seconds: number) {
  const whole = Math.max(0, Math.floor(seconds))
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`
}

export function secondsText(seconds: number) {
  return `${(Math.ceil(Math.max(0, seconds) * 10) / 10).toString().replace('.', ',')} s`
}

export function fraction(value: number, max: number) {
  return max > 0 ? Math.max(0, Math.min(1, value / max)) : 0
}

export function at(frame: Frame, id: number, field: number) {
  return frame.fighters[id * STRIDE + field] ?? 0
}

export type Metric = Exclude<keyof FighterScore, 'id'>
export function sortScores(scores: readonly FighterScore[], metric: Metric, ascending: boolean) {
  return [...scores].sort((a, b) => (ascending ? 1 : -1) * (a[metric] - b[metric]) || a.id - b.id)
}

export const sides = ['Azzurri', 'Rossi'] as const
