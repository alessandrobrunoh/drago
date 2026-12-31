/** What the heroes hold: see `../sculptures/weapons.js`. */
import * as weapons from '../sculptures/weapons.js'
import { SHARE } from './budget.ts'
import { thingModel } from './person.ts'

const TRIANGLES = Math.round(2400 * SHARE)
export const sabre = thingModel(weapons.sabre, TRIANGLES)
export const rod = thingModel(weapons.rod, TRIANGLES)
export const longbow = thingModel(weapons.longbow, TRIANGLES)
