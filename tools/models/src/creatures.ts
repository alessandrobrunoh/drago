import { cub } from './cub.ts'
import { dragon } from './dragon.ts'
import { goblin, goblinArcher, goblinShaman } from './goblins.ts'
import { horse } from './horse.ts'
import type { ToyModel } from './models.ts'
import { wolf } from './wolf.ts'

/** Everything alive that is not a character. Skeletons and movements of some are written at another size. */
export const CREATURES: Record<string, ToyModel> = {
  dragon: { toy: dragon, scale: 3 },
  goblin: { toy: goblin, scale: 0.72 },
  'goblin-archer': { toy: goblinArcher, scale: 0.72 },
  'goblin-shaman': { toy: goblinShaman, scale: 0.72 },
  horse: { toy: horse },
  'frost-wolf': { toy: wolf },
  'vharok-cub': { toy: cub },
}
