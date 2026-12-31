import type { ToyModel } from './models.ts'
import { BALL } from './toy-ball.ts'
import { DRAGON } from './toy-dragon.ts'
import { LIGHT } from './toy-light.ts'

/** Walls and furniture of the three dungeons, from `1` to `9` as in their maps. */
export const DUNGEONS: Record<string, ToyModel> = Object.fromEntries(
  Object.entries({ ...DRAGON, ...LIGHT, ...BALL }).map(([name, toy]) => [name, { toy }]),
)
