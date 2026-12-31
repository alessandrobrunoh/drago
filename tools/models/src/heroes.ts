import { ARCANE } from '../sculptures/arcane.js'
import { FIRE } from '../sculptures/fire.js'
import { HOLY } from '../sculptures/holy.js'
import { TANK } from '../sculptures/tank.js'
import { SHARE } from './budget.ts'
import { personModel } from './person.ts'
import { flat } from './toy.ts'

/**
 * The four roles. From above, as tall as a finger, only three things are read: the
 * outline of the head and of the shoulders, the colour of the side, which is on
 * the largest parts, and the light of the rune. So most of the triangles are over the belt.
 */
const HERO = { triangles: 12_000, upper: 0.62, share: SHARE }
export const tank = personModel(TANK, HERO)
export const fire = personModel(FIRE, HERO)
export const holy = personModel(HOLY, HERO)
export const arcane = personModel(ARCANE, HERO)

export const IVORY = flat(0xf7ecd2)
