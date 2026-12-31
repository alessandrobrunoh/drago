import { gateArm, gatePost, palisadeArm, palisadePost } from '../sculptures/fences.js'
import { portal } from '../sculptures/strongholds.js'
import { brazier, chest, chestLid, climbingRope, hole, pile, sack, stairsDown, stairsUp, trapdoor, vault } from '../sculptures/things.js'
import { built } from './joinery.ts'
import type { ToyModel } from './models.ts'

/** Walls of wood, chests, ways between the floors and small things. */
export const OBJECTS: Record<string, ToyModel> = {
  'palisade-post': { toy: built(palisadePost, 1500) },
  'palisade-arm': { toy: built(palisadeArm, 2300) },
  'gate-post': { toy: built(gatePost, 1500) },
  'gate-arm': { toy: built(gateArm, 1700) },
  vault: { toy: built(vault, 4000) },
  chest: { toy: built(chest, 2500) },
  // Its zero is the hinge: `HINGE` in `objects.rs` says where that is on the chest.
  'chest-lid': { toy: built(chestLid, 1200) },
  portal: { toy: built(portal, 7000) },
  'stairs-down': { toy: built(stairsDown, 2500) },
  'stairs-up': { toy: built(stairsUp, 2500) },
  hole: { toy: built(hole, 2000) },
  rope: { toy: built(climbingRope, 2200) },
  trapdoor: { toy: built(trapdoor, 2200) },
  brazier: { toy: built(brazier, 2000) },
  sack: { toy: built(sack, 900) },
  pile: { toy: built(pile, 900) },
}
