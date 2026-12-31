/**
 * From a person of `../sculptures/person.js` to a model of the game, on the same bones
 * as all the others. How to make one is told at the top of that file.
 */
import { Box3, Group, type Mesh, type Object3D } from 'three'
import { person, stanceOf } from '../sculptures/person.js'
import { characterRig } from './clips.ts'
import { LIGHT, type Build, type Stance } from './human.ts'
import type { Rig } from './rig.ts'
import { gathered, rigged, slim, type Model, type Slim } from './sculpted.ts'
import { KIND, type Built } from './toy.ts'

/** What `person` wants to know. */
export interface Look {
  stance?: object
  shape?: (point: never) => number[]
  rough?: number
  sculpt: (sketch: never) => void
}

/** Matters of the sculptures that are not kinds. */
const MATTERS: Readonly<Record<string, keyof typeof KIND>> = { eye: 'plain', hair: 'plain', cloth: 'plain', leather: 'plain' }

/** What each mesh is made of: their names are `matter@piece`. */
function kindsOf(group: Group): NonNullable<Slim['kinds']> {
  return Object.fromEntries(group.children.map(({ name }) => {
    const matter = name.split('@')[0]!
    return [name, MATTERS[matter] ?? (matter in KIND ? matter as keyof typeof KIND : 'plain')]
  }))
}

/** What is made with the same tools and stands still: a weapon. */
export const thingModel = (make: () => Group, triangles: number): () => Model => () => ({
  build() {
    const group = make()
    return slim(gathered(group, kindsOf(group)), triangles)
  },
})

/** The body of who is made like this, for a rig that is not that of the heroes. */
export const buildOf = (look: Look): Build => ({ ...LIGHT, stance: stanceOf(look as never) as Stance })

interface Options {
  triangles?: number
  rig?: (build: Build) => Rig
  /** How many of the triangles go to what is over the belt. If nothing is said, every part has what its shape needs. */
  upper?: number
  /** Makes the same person with only a part of all its triangles. */
  share?: number
}

/** A person that moves. `rig` makes its movements, that are those of the heroes if nothing is said. */
export function personModel(look: Look, { triangles: whole = 10_000, rig: make = characterRig, upper, share = 1 }: Options = {}): () => Model {
  const triangles = Math.round(whole * share)
  return () => {
    const rig = make(buildOf(look))
    return {
      rig,
      build() {
        const group: Group = person(look as never)
        const bones = group.userData['bones'] as Record<string, readonly string[]>
        const kinds = kindsOf(group)
        const count = (some: readonly Object3D[]) => some.reduce((sum, part) => sum + ((part as Mesh).geometry.getIndex()?.count ?? 0) / 3, 0)
        const light = (some: readonly Object3D[], most: number) =>
          rigged(() => new Group().add(...some), { rig, triangles: Math.min(most, count(some)), kinds, on: (part) => bones[part] })().build()
        if (!upper) return light([...group.children], triangles)

        const parts = [...group.children]
        // Some have triangles of their own, the others share what is left.
        const purseOf = ({ userData }: Object3D) => userData['purse'] as { triangles: number } | undefined
        const common = parts.filter((part) => !purseOf(part))
        const own = [...new Set(parts.map(purseOf))].flatMap((purse) => (purse ? [light(parts.filter((part) => purseOf(part) === purse), Math.round(purse.triangles * share))] : []))
        const left = own.reduce((rest, { index }) => rest - index.length / 3, triangles)
        const isHigh = (part: Object3D) => {
          const { min, max } = new Box3().setFromObject(part)
          return (min.y + max.y) / 2 > 0.98
        }
        return joined([
          ...own,
          light(common.filter(isHigh), Math.round(left * upper)),
          light(common.filter((part) => !isHigh(part)), Math.round(left * (1 - upper))),
        ])
      },
    }
  }
}

/** Some lists of points, one after the other. */
function joined(parts: readonly Built[]): Built {
  const all = <T extends Float32Array | Uint16Array>(lists: readonly T[], empty: T): T => {
    let at = 0
    for (const list of lists) {
      empty.set(list, at)
      at += list.length
    }
    return empty
  }
  const count = parts.reduce((sum, { position }) => sum + position.length / 3, 0)
  let first = 0
  return {
    position: all(parts.map(({ position }) => position), new Float32Array(count * 3)),
    normal: all(parts.map(({ normal }) => normal), new Float32Array(count * 3)),
    color: all(parts.map(({ color }) => color), new Float32Array(count * 4)),
    joints: all(parts.map(({ joints }) => joints!), new Uint16Array(count * 4)),
    weights: all(parts.map(({ weights }) => weights!), new Float32Array(count * 4)),
    index: parts.flatMap(({ index, position }) => {
      const from = first
      first += position.length / 3
      return Array.from(index, (corner) => corner + from)
    }),
  }
}
