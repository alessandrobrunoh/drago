import type { Piece } from './sculpture.ts'
import { flamberge, tank } from './tank.ts'

export interface Model {
  sculpt: () => Piece[]
  triangles: number
  /** Side of the pictures, in pixels. */
  size: number
  isHuman: boolean
  /** Two when it wears the colour of its side. */
  teams: 1 | 2
}

export const MODELS: Record<string, Model> = {
  tank: { sculpt: tank, triangles: 26_000, size: 2048, isHuman: true, teams: 2 },
  flamberge: { sculpt: flamberge, triangles: 5_000, size: 1024, isHuman: false, teams: 1 },
}
