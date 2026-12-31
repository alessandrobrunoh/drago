import { crook, flamberge, longbow, recurve, rod, sabre } from './arms.ts'
import { BUILDINGS } from './buildings.ts'
import { CREATURES } from './creatures.ts'
import { DUNGEONS } from './dungeons.ts'
import { FOLK } from './folk.ts'
import { arcane, fire, holy, tank } from './heroes.ts'
import { NATURE } from './nature.ts'
import { OBJECTS } from './objects.ts'
import type { Toy } from './toy.ts'

/** Flat colours on clean shapes: see `toy.ts`. */
export interface ToyModel {
  toy: () => Toy
  /** How many times larger it is in the game than it was made. */
  scale?: number
}

const toys = (all: Readonly<Record<string, () => Toy>>): Record<string, ToyModel> =>
  Object.fromEntries(Object.entries(all).map(([name, toy]) => [name, { toy }]))

export const MODELS: Record<string, ToyModel> = {
  ...toys({ tank, fire, holy, arcane }),
  ...toys({ flamberge, sabre, rod, crook, longbow, recurve }),
  ...FOLK,
  ...CREATURES,
  ...NATURE,
  ...BUILDINGS,
  ...OBJECTS,
  ...DUNGEONS,
}
