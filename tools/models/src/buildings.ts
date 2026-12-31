import { freeShop, house, shop } from '../sculptures/houses.js'
import { banner, core, tower } from '../sculptures/strongholds.js'
import { built } from './joinery.ts'
import type { ToyModel } from './models.ts'

/** The houses of the city, the tower of the island, the flag of a base and the core of the territory. */
export const BUILDINGS: Record<string, ToyModel> = {
  house: { toy: built(house, 9000) },
  shop: { toy: built(shop, 9000) },
  'free-shop': { toy: built(freeShop, 9000) },
  tower: { toy: built(tower, 7000) },
  banner: { toy: built(banner, 2500) },
  core: { toy: built(core, 2500) },
}
