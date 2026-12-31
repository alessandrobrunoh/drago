import { Vector3, type Group } from 'three'
import type { Rig } from './rig.ts'
import { gathered, slim, type Model, type Slim } from './sculpted.ts'
import type { Built } from './toy.ts'

/** How much each bone holds a point: the numbers do not need to make one. */
export type Hold = Readonly<Record<string, number>>

export interface Held extends Slim {
  rig: Rig
  /** The bones of a point, by the name of its mesh and its place. */
  hold: (part: string, at: Vector3) => Hold
  /** Meshes that keep all their triangles: small drawings, that would lose their shape. */
  whole?: readonly string[]
}

type Skinned = Required<Built>

/** Only some of the triangles, with their points. */
function some(built: Skinned, isIn: (point: number) => boolean): Skinned {
  const place = new Map<number, number>()
  const index = built.index.filter((_, i) => isIn(built.index[i - (i % 3)]!)).map((point) => {
    if (!place.has(point)) place.set(point, place.size)
    return place.get(point)!
  })
  const pick = <T extends Float32Array | Uint16Array>(from: T, size: number): T =>
    new (from.constructor as new (list: number[]) => T)([...place.keys()].flatMap((at) => [...from.subarray(at * size, (at + 1) * size)]))
  return { position: pick(built.position, 3), normal: pick(built.normal, 3), color: pick(built.color, 4), joints: pick(built.joints, 4), weights: pick(built.weights, 4), index }
}

function joined(a: Skinned, b: Skinned): Skinned {
  const both = <T extends Float32Array | Uint16Array>(one: T, two: T): T => {
    const all = new (one.constructor as new (length: number) => T)(one.length + two.length)
    all.set(one)
    all.set(two, one.length)
    return all
  }
  const first = a.position.length / 3
  return {
    position: both(a.position, b.position), normal: both(a.normal, b.normal), color: both(a.color, b.color),
    joints: both(a.joints, b.joints), weights: both(a.weights, b.weights), index: [...a.index, ...b.index.map((i) => i + first)],
  }
}

/**
 * A sculpture made where its skeleton is at rest, for bodies where the nearest bone is not
 * the right one: a belly full of bile, a wing, a heart.
 */
export function held(make: () => Group, { rig, hold, triangles, kinds, scale = 1, whole = [] }: Held): () => Model {
  return () => ({
    rig,
    build() {
      const parts: string[] = []
      const built = gathered(make(), kinds, scale, (part) => parts.push(part))
      const [joints, weights] = [new Uint16Array(parts.length * 4), new Float32Array(parts.length * 4)]
      const bones = new Map(rig.names.map((name, i) => [name, i]))
      const at = new Vector3()
      parts.forEach((part, i) => {
        const pulls = Object.entries(hold(part, at.fromArray(built.position, i * 3))).filter(([, pull]) => pull > 1e-3).sort(([, a], [, b]) => b - a).slice(0, 4)
        const all = pulls.reduce((sum, [, pull]) => sum + pull, 0)
        pulls.forEach(([name, pull], n) => {
          const bone = bones.get(name)
          if (bone === undefined) throw new Error(`No bone is called ${name}`)
          joints[i * 4 + n] = bone
          weights[i * 4 + n] = pull / all
        })
      })
      const all = { ...built, joints, weights }
      if (!whole.length) return slim(all, triangles)
      const kept = some(all, (point) => whole.includes(parts[point]!))
      const rest = slim(some(all, (point) => !whole.includes(parts[point]!)), triangles - kept.index.length / 3)
      return joined(rest as Skinned, kept)
    },
  })
}

/** The bones of a chain, each for the points that are near it. `sharp` is how quickly one leaves its place to the next. */
export function nearest(rig: Rig, names: readonly string[], sharp = 5): (at: Vector3) => Hold {
  const lines = names.map((name) => [name, ...rig.segment(name)] as const)
  const [along, off] = [new Vector3(), new Vector3()]
  return (at) => Object.fromEntries(lines.map(([name, from, to]) => {
    along.copy(to).sub(from)
    off.copy(at).sub(from)
    off.addScaledVector(along, -Math.max(0, Math.min(1, off.dot(along) / along.lengthSq())))
    return [name, 1 / (off.length() + 0.012) ** sharp]
  }))
}

/** From one bone to another while `t` goes from 0 to 1. */
export const shared = (from: string, to: string, t: number): Hold => {
  const k = Math.max(0, Math.min(1, t))
  const s = k * k * (3 - 2 * k)
  return { [from]: 1 - s, [to]: s }
}

export const sideOf = ({ x }: Vector3): 'L' | 'R' => (x < 0 ? 'R' : 'L')
