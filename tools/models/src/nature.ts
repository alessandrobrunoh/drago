import type { ToyModel } from './models.ts'
import { PLANTS } from './toy-plants.ts'
import { ROCKS } from './toy-rocks.ts'
import { TREES } from './toy-trees.ts'

/** Everything that grows or lies on the ground of the maps. */
export const NATURE: Record<string, ToyModel> = { ...TREES, ...ROCKS, ...PLANTS }
