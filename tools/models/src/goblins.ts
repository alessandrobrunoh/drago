import type { Group } from 'three'
import { archer, ARCHER, CLUBBER, EAR, goblin as clubber, shaman, SHAMAN } from '../sculptures/goblins.js'
import { BOW_CLIPS, CLUB_CLIPS, folkRig, goblinFolk, STAFF_CLIPS, type Folk } from './goblin-clips.ts'
import type { Build, Triple } from './human.ts'
import { rigged, type Model } from './sculpted.ts'
import type { KIND } from './toy.ts'

/** The goblins of the camps: `../sculptures/goblins.js`, on their bones. */

const SIDES = ['L', 'R'] as const
const pair = (...names: string[]) => SIDES.flatMap((side) => names.map((name) => `${name}.${side}`))

/** The bones that each part of a sculpture follows. A mesh is called `matter.where`. */
const PLACES: Readonly<Record<string, readonly string[]>> = {
  body: ['hips', 'spine', 'chest', 'neck', 'head', ...pair('shoulder', 'arm', 'forearm', 'hand', 'thigh', 'calf', 'foot', 'toes')],
  head: ['head'],
  ear: ['head', ...pair('ear')],
  beard: ['head'],
  collar: ['chest', 'neck'],
  chest: ['spine', 'chest'],
  cowl: ['chest', 'neck', ...pair('shoulder', 'arm')],
  quiver: ['chest'],
  arm: ['shoulder.L', 'arm.L'],
  forearm: pair('forearm'),
  hand: pair('hand'),
  belt: ['hips'],
  skirt: ['hips', 'tabard.1', 'tabard.2', ...pair('thigh')],
  front: ['hips', 'tabard.1', 'tabard.2'],
  robe: ['hips', 'spine', 'chest', 'tabard.1', 'tabard.2', ...pair('thigh', 'calf')],
  coat: ['hips', 'spine', 'chest', 'neck', 'tabard.1', 'tabard.2', ...pair('shoulder', 'thigh', 'calf')],
  sleeve: ['chest', ...pair('shoulder', 'arm', 'forearm')],
  legs: ['hips', ...pair('thigh', 'calf', 'foot', 'toes')],
  cape: ['chest', 'cape.1', 'cape.2', 'cape.3'],
  foot: pair('foot', 'toes'),
  weapon: ['weapon'],
}
const MATTERS: Readonly<Record<string, keyof typeof KIND>> = {
  skin: 'skin', bone: 'stone', horn: 'stone', metal: 'metal', wood: 'wood', glow: 'glow', cloth: 'plain', leather: 'plain', hair: 'plain',
  // Metal does not shine where it is broad and old, or is only a thread on cloth: it would look white.
  gilt: 'plain',
}
const kinds = Object.fromEntries(Object.entries(MATTERS).flatMap(([matter, kind]) => Object.keys(PLACES).map((where) => [`${matter}.${where}`, kind])))

/** A sculpture made as its skeleton stands at rest: also the people of the dungeons are. */
export const dressed = (make: () => Group, folk: Folk, triangles: number): (() => Model) => rigged(make, {
  rig: folkRig(folk), triangles, kinds,
  on: (part) => {
    const bones = PLACES[part.split('.')[1] ?? '']
    if (!bones) throw new Error(`${part} follows no bones`)
    return bones
  },
})

const build = (body: { shoulders: number; thighs: number; low: number }): Build => ({
  ...body,
  more: [1, -1].map((side) => {
    const [from, to] = EAR.map(([x, y, z]) => [x! * side, y!, z!]) as [Triple, Triple]
    return [side === 1 ? 'ear.L' : 'ear.R', 'head', from, to] as const
  }),
})

export const goblin = dressed(clubber, goblinFolk(build(CLUBBER), CLUB_CLIPS, { attack: 0.44, cast: 0.42 }), 6000)
export const goblinArcher = dressed(archer, goblinFolk(build(ARCHER), BOW_CLIPS, { attack: 0.56, cast: 0.6 }), 6000)
export const goblinShaman = dressed(shaman, goblinFolk(build(SHAMAN), STAFF_CLIPS, { attack: 0.42, cast: 0.42 }), 6000)
