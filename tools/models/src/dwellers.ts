import { FACELESS, faceless as masked, KEEPER, keeper as blind, SNUFFER, snuffer as belled } from '../sculptures/dwellers.js'
import { FACELESS_CLIPS, KEEPER_CLIPS, SNUFFER_CLIPS } from './dweller-clips.ts'
import { dressed } from './goblins.ts'

/** The people of the dungeons: `../sculptures/dwellers.js`, on the bones of a character, with six movements of their own. */

export const keeper = dressed(blind, { build: KEEPER, clips: KEEPER_CLIPS, blows: { attack: 0.5, cast: 0.5 } }, 9000)
export const snuffer = dressed(belled, { build: SNUFFER, clips: SNUFFER_CLIPS, blows: { attack: 0.42, cast: 0.46 } }, 9000)
export const faceless = dressed(masked, { build: FACELESS, clips: FACELESS_CLIPS, blows: { attack: 0.32, cast: 0.5 } }, 9000)
