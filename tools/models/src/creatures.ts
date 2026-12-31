import { cub, cubRig } from './cub.ts'
import { dragon, dragonRig } from './dragon.ts'
import { archerBody, goblin, goblinArcher, goblinBody, goblinShaman, shamanBody } from './goblins.ts'
import { horse, horseRig } from './horse.ts'
import type { Model } from './models.ts'
import { wolf, wolfRig } from './wolf.ts'

/** Many at once: light files. */
const small = { triangles: 9_000, far: 2_500, size: 1024, teams: 1, scale: 0.72 } as const
/** Seen from near, with somebody on it. */
const mount = { triangles: 14_000, far: 4_000, size: 2048, teams: 1 } as const

/** Everything alive that is not a character. */
export const CREATURES: Record<string, Model> = {
  dragon: { sculpt: dragon, rig: dragonRig, triangles: 25_000, far: 8_000, size: 2048, teams: 1, scale: 3 },
  goblin: { ...small, sculpt: goblin, rig: goblinBody },
  'goblin-archer': { ...small, sculpt: goblinArcher, rig: archerBody },
  'goblin-shaman': { ...small, sculpt: goblinShaman, rig: shamanBody },
  horse: { ...mount, sculpt: horse, rig: horseRig },
  'frost-wolf': { ...mount, sculpt: wolf, rig: wolfRig },
  'vharok-cub': { ...mount, sculpt: cub, rig: cubRig },
}
