import { arcane, crook } from './arcane.ts'
import { longbow, recurve } from './bows.ts'
import { BUILDINGS } from './buildings.ts'
import { CREATURES } from './creatures.ts'
import { DUNGEONS } from './dungeons.ts'
import { fire, sabre } from './fire.ts'
import { holy, rod } from './holy.ts'
import { HEAVY, LIGHT, type Build } from './human.ts'
import type { Leaves } from './foliage.ts'
import { NATURE } from './nature.ts'
import type { Rig } from './rig.ts'
import type { Piece } from './sculpture.ts'
import { OBJECTS } from './objects.ts'
import { flamberge, tank } from './tank.ts'

export interface Model {
  sculpt: () => Piece[]
  triangles: number
  /** Side of the pictures, in pixels. */
  size: number
  /** Two when it wears the colour of its side. */
  teams: 1 | 2
  /** The bones, for a character. */
  body?: Build
  /** The bones and the movements, for who is not a character. */
  rig?: () => Rig
  /**
   * How many times larger it is in the game than it was sculpted. Relief, edges
   * and strokes are made for things as big as a person: a house is sculpted
   * small and then grows, details included.
   */
  scale?: number
  /** Triangles of the skin for who is far: none for small things. A fifth, if nothing is said. */
  far?: number
  /** It stands on the ground: what is below zero is never seen, and is cut away. */
  isGrounded?: boolean
  /**
   * How far from the skin the sculpted surface is searched, in metres: more
   * where few triangles have to be round.
   */
  shell?: number
  /** Leaves at their true size, for who is near and for who is far. */
  leaves?: (isFar: boolean) => Leaves
}

const weapon = (sculpt: () => Piece[]): Model => ({ sculpt, triangles: 5_000, size: 1024, teams: 1 })
const character = (sculpt: () => Piece[], body: Build): Model => ({ sculpt, triangles: 26_000, size: 2048, teams: 2, body })

export const MODELS: Record<string, Model> = {
  tank: character(tank, HEAVY),
  fire: character(fire, LIGHT),
  holy: character(holy, LIGHT),
  arcane: character(arcane, LIGHT),
  flamberge: weapon(flamberge),
  sabre: weapon(sabre),
  rod: weapon(rod),
  crook: weapon(crook),
  longbow: weapon(longbow),
  recurve: weapon(recurve),
  ...CREATURES,
  ...NATURE,
  ...BUILDINGS,
  ...OBJECTS,
  ...DUNGEONS,
}
