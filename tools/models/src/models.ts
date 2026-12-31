import { longbow, rod, sabre } from './arms.ts'
import { BUILDINGS } from './buildings.ts'
import { CREATURES } from './creatures.ts'
import { DUNGEONS } from './dungeons.ts'
import { FOLK } from './folk.ts'
import { arcane, fire, holy, tank } from './heroes.ts'
import { NATURE } from './nature.ts'
import { OBJECTS } from './objects.ts'
import type { Model } from './sculpted.ts'

/** Flat colours on clean shapes: see `toy.ts`. */
export interface ToyModel {
  toy: () => Model
  /** How many times larger it is in the game than it was made. */
  scale?: number
}

const toys = (all: Readonly<Record<string, () => Model>>): Record<string, ToyModel> =>
  Object.fromEntries(Object.entries(all).map(([name, toy]) => [name, { toy }]))

export const MODELS: Record<string, ToyModel> = {
  ...toys({ tank, fire, holy, arcane }),
  ...toys({ sabre, rod, longbow }),
  ...FOLK,
  ...CREATURES,
  ...NATURE,
  ...BUILDINGS,
  ...OBJECTS,
  ...DUNGEONS,
}
