import type { Model } from './models.ts'
import { PLANTS } from './plants.ts'
import { ROCKS } from './rocks.ts'
import { TREES } from './trees.ts'

/** Everything that grows or lies on the ground of the maps. */
export const NATURE: Record<string, Model> = { ...TREES, ...ROCKS, ...PLANTS }
