import type { Group } from 'three'
import { deadDragon } from '../sculptures/dead-dragon.js'
import { lighthouse } from '../sculptures/lighthouse.js'
import { masquerade } from '../sculptures/masquerade.js'
import type { ToyModel } from './models.ts'
import { sculpted, type Slim } from './sculpted.ts'

/** What the parts of the sculptures are made of, when their name does not say it. */
const KINDS: Slim['kinds'] = { flesh: 'skin', sinew: 'skin', wax: 'skin', bone: 'stone', char: 'stone', ivory: 'stone', shell: 'stone', rust: 'stone' }

/** Triangles of each model: a post and an arm of the walls, then from `1` to `9`. */
const DRAGON = [900, 600, 2000, 1800, 2200, 2200, 1800, 900, 1000, 600, 350]
const LIGHT = [900, 600, 2400, 2200, 2200, 2400, 900, 1300, 1400, 350, 350]
const BALL = [1100, 750, 2200, 2500, 2500, 2500, 2500, 1200, 1300, 900, 350]

const all = (made: Readonly<Record<string, () => Group>>, budget: readonly number[]): [string, ToyModel][] =>
  Object.entries(made).map(([name, make], i) => [name, { toy: sculpted(make, { triangles: budget[i]!, kinds: KINDS }) }])

/** Walls and furniture of the three dungeons, from `1` to `9` as in their maps. */
export const DUNGEONS: Record<string, ToyModel> = Object.fromEntries([
  ...all(deadDragon, DRAGON), ...all(lighthouse, LIGHT), ...all(masquerade, BALL),
])
