import { crook, flamberge, longbow, recurve, rod, sabre } from './arms.ts'
import { BUILDINGS } from './buildings.ts'
import { CREATURES } from './creatures.ts'
import { DUNGEONS } from './dungeons.ts'
import { FOLK } from './folk.ts'
import type { Leaves } from './foliage.ts'
import { arcane, fire, holy, tank } from './heroes.ts'
import type { Build } from './human.ts'
import { NATURE } from './nature.ts'
import { OBJECTS } from './objects.ts'
import type { Rig } from './rig.ts'
import type { Piece } from './sculpture.ts'
import type { Toy } from './toy.ts'

/** Flat colours on clean shapes: see `toy.ts`. */
export interface ToyModel {
  toy: () => Toy
  /** How many times larger it is in the game than it was made. */
  scale?: number
}

/** Sculpted and painted. What is still made so has to become a [`ToyModel`]. */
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

const toys = (all: Readonly<Record<string, () => Toy>>): Record<string, ToyModel> =>
  Object.fromEntries(Object.entries(all).map(([name, toy]) => [name, { toy }]))

export const MODELS: Record<string, Model | ToyModel> = {
  ...toys({ tank, fire, holy, arcane }),
  ...toys({ flamberge, sabre, rod, crook, longbow, recurve }),
  ...FOLK,
  ...CREATURES,
  ...NATURE,
  ...BUILDINGS,
  ...OBJECTS,
  ...DUNGEONS,
}
