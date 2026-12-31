import { Group } from 'three'
import { FORMS, maple } from '../maple.js'
import { birch, deadTree, pine, stump } from '../sculptures/trees.js'
import { bones, boulder, crystal, ore, pebbles, pillar, rubble, ruinArm, ruinPost } from '../sculptures/rocks.js'
import { bush, fern, flowers, grass, mushrooms } from '../sculptures/plants.js'
import type { ToyModel } from './models.ts'
import { gathered, slim, type Slim } from './sculpted.ts'
import type { Built } from './toy.ts'

/** Everything that grows or lies on the ground of the maps. */

/** What is made of few triangles already: to take some away would only spoil it. */
const FOLDED = ['leaves', 'maple-leaves', 'strips', 'glow']
const KINDS: Slim['kinds'] = { 'maple-wood': 'wood', rocks: 'stone' }

function joined(a: Built, b: Built): Built {
  const list = (one: Float32Array, two: Float32Array) => Float32Array.from([...one, ...two])
  const first = a.position.length / 3
  return { position: list(a.position, b.position), normal: list(a.normal, b.normal), color: list(a.color, b.color), index: [...a.index, ...b.index.map((i) => i + first)] }
}

/** What is sculpted is left with `triangles`; leaves and crystals stay as they are. */
const grown = (make: () => Group, triangles: number): ToyModel => ({
  toy: () => ({
    build() {
      const [solid, folded] = [new Group(), new Group()]
      for (const part of [...make().children]) (FOLDED.includes(part.name) ? folded : solid).add(part)
      const [sculpted, rest] = [gathered(solid, KINDS), gathered(folded, KINDS)]
      return joined(sculpted.index.length > triangles * 3 ? slim(sculpted, triangles) : sculpted, rest)
    },
  }),
})

const TREES: Record<string, ToyModel> = {
  'oak-1': grown(() => maple(37, FORMS.tall), 1500),
  'oak-2': grown(() => maple(5, FORMS.forked), 1500),
  'birch-1': grown(() => birch(1), 1500),
  'birch-2': grown(() => birch(2), 1500),
  'pine-1': grown(() => pine(1), 1300),
  'pine-2': grown(() => pine(2), 1300),
  'dead-tree-1': grown(() => deadTree(1), 3000),
  'dead-tree-2': grown(() => deadTree(2), 3000),
  stump: grown(stump, 1000),
}

const ROCKS: Record<string, ToyModel> = {
  'boulder-1': grown(() => boulder(1), 900),
  'boulder-2': grown(() => boulder(2), 900),
  'boulder-3': grown(() => boulder(3), 900),
  rubble: grown(rubble, 350),
  'ore-1': grown(() => ore(1), 1200),
  'ore-2': grown(() => ore(2), 1200),
  'ore-3': grown(() => ore(3), 750),
  crystal: grown(crystal, 700),
  'pillar-1': grown(() => pillar(1), 1500),
  'pillar-2': grown(() => pillar(2), 1600),
  'ruin-post': grown(ruinPost, 1000),
  'ruin-arm': grown(ruinArm, 600),
  pebbles: grown(pebbles, 240),
  bones: grown(bones, 500),
}

const PLANTS: Record<string, ToyModel> = {
  'bush-1': grown(() => bush(1), 200),
  'bush-2': grown(() => bush(2), 300),
  fern: grown(fern, 0),
  'grass-1': grown(() => grass(1), 0),
  'grass-2': grown(() => grass(2), 0),
  'flowers-1': grown(() => flowers(1), 120),
  'flowers-2': grown(() => flowers(2), 120),
  mushrooms: grown(mushrooms, 210),
}

export const NATURE: Record<string, ToyModel> = { ...TREES, ...ROCKS, ...PLANTS }
