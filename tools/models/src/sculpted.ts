/**
 * From a sculpture to a model of the game. The sculptures, made with `../sculpt.js`,
 * have a hundred thousand triangles and more: here they lose those that nobody would
 * see from the camera of the game, and their parts say what they are made of.
 */
import { MeshoptSimplifier } from 'meshoptimizer'
import { type Group, Mesh, Quaternion, Vector3 } from 'three'
import type { Rig } from './rig.ts'
import { KIND, type Built } from './toy.ts'

await MeshoptSimplifier.ready

/** What `makeToy` writes in a file: a `Toy` is one, and a sculpture too. */
export interface Model {
  readonly rig?: Rig | undefined
  build(): Built
}

export interface Slim {
  /** Triangles that stay, about. */
  triangles: number
  /** What each mesh is made of, by its name. A mesh called as a kind is of that kind, the others are `plain`. */
  kinds?: Readonly<Record<string, keyof typeof KIND>>
  /** Times larger. */
  scale?: number
}

/** All the meshes of a group in one, with the kind of each in the alpha of its colours. `each` is told the mesh of every point. */
export function gathered(group: Group, kinds: Slim['kinds'] = {}, scale = 1, each?: (part: string) => void): Built {
  const [position, normal, color, index]: number[][] = [[], [], [], []]
  group.updateMatrixWorld(true)
  group.traverse((part) => {
    if (!(part instanceof Mesh)) return
    const geometry = part.geometry.clone().applyMatrix4(part.matrixWorld)
    const [points, normals, colors] = [geometry.getAttribute('position'), geometry.getAttribute('normal'), geometry.getAttribute('color')]
    const first = position!.length / 3
    const kind = KIND[kinds[part.name] ?? (part.name in KIND ? part.name as keyof typeof KIND : 'plain')]
    for (let i = 0; i < points.count; i++) {
      position!.push(points.getX(i) * scale, points.getY(i) * scale, points.getZ(i) * scale)
      normal!.push(normals.getX(i), normals.getY(i), normals.getZ(i))
      color!.push(colors.getX(i), colors.getY(i), colors.getZ(i), kind)
      each?.(part.name)
    }
    const order = geometry.getIndex()?.array ?? Array.from({ length: points.count }, (_, i) => i)
    for (const corner of order) index!.push(first + corner)
  })
  return { position: Float32Array.from(position!), normal: Float32Array.from(normal!), color: Float32Array.from(color!), index: index! }
}

/** How much a change of normal and of colour counts, beside one of shape. */
const WEIGHTS = [0.5, 0.5, 0.5, 0.35, 0.35, 0.35, 2]

/** The same shape with fewer triangles. Bones and weights stay with their points. */
export function slim(built: Built, triangles: number): Built {
  const count = built.position.length / 3
  const looks = new Float32Array(count * 7)
  for (let i = 0; i < count; i++) {
    looks.set(built.normal.subarray(i * 3, i * 3 + 3), i * 7)
    looks.set(built.color.subarray(i * 4, i * 4 + 4), i * 7 + 3)
  }
  // Colours are often cut between two parts: the points there can move only together.
  const [left] = MeshoptSimplifier.simplifyWithAttributes(
    Uint32Array.from(built.index), built.position, 3, looks, 7, WEIGHTS, null, triangles * 3, 1, ['Prune'],
  )
  const [order, kept] = MeshoptSimplifier.compactMesh(left)
  const pick = <T extends Float32Array | Uint16Array>(from: T, size: number): T => {
    const to = new (from.constructor as new (length: number) => T)(kept * size)
    order.forEach((at, i) => {
      if (at < kept) to.set(from.subarray(i * size, (i + 1) * size), at * size)
    })
    return to
  }
  return {
    position: pick(built.position, 3), normal: pick(built.normal, 3), color: pick(built.color, 4), index: Array.from(left),
    ...(built.joints && built.weights ? { joints: pick(built.joints, 4), weights: pick(built.weights, 4) } : {}),
  }
}

/** A sculpture that stands still, ready for the game. */
export function sculpted(make: () => Group, { triangles, kinds, scale }: Slim): () => Model {
  return () => ({ build: () => slim(gathered(make(), kinds, scale), triangles) })
}

type Line = readonly [from: readonly [number, number, number], to: readonly [number, number, number]]

export interface Bound extends Slim {
  rig: Rig
  /**
   * The line that each bone covers in the sculpture, when it does not stand as its
   * skeleton does at rest: the parts are turned and stretched from one to the other.
   * The right side is the mirror of the left one, if it is not said.
   */
  stance?: Readonly<Record<string, Line>>
  /** The bones that a point can follow, by its mesh. If nothing is said, any of them. */
  on?: (part: string, at: Vector3) => readonly string[] | undefined
}

/** A sculpture that moves: each point follows the bones nearest to it. */
export function rigged(make: () => Group, { rig, stance = {}, on, triangles, kinds, scale = 1 }: Bound): () => Model {
  return () => ({
    rig,
    build() {
      const parts: string[] = []
      const built = gathered(make(), kinds, scale, (part) => parts.push(part))
      const bones = new Map(rig.names.map((name, i) => [name, limb(name, i, rig, stance)]))
      const all = rig.names.filter((name) => name !== 'root' && name !== 'weapon')
      const count = parts.length
      const [joints, weights] = [new Uint16Array(count * 4), new Float32Array(count * 4)]
      const [at, way, moved, turned, one] = Array.from({ length: 5 }, () => new Vector3())
      for (let i = 0; i < count; i++) {
        at.fromArray(built.position, i * 3)
        way.fromArray(built.normal, i * 3)
        const names = on?.(parts[i]!, at) ?? all
        const pulls = names.map((name) => {
          const bone = bones.get(name)
          if (!bone) throw new Error(`No bone is called ${name}`)
          return { bone, pull: 1 / (bone.far(at) + 0.012) ** 5 }
        }).sort((a, b) => b.pull - a.pull).slice(0, 4)
        const sum = pulls.reduce((total, { pull }) => total + pull, 0)
        moved.set(0, 0, 0)
        turned.set(0, 0, 0)
        pulls.forEach(({ bone, pull }, n) => {
          joints[i * 4 + n] = bone.index
          weights[i * 4 + n] = pull / sum
          moved.addScaledVector(bone.move(one.copy(at)), pull / sum)
          turned.addScaledVector(one.copy(way).applyQuaternion(bone.turn), pull / sum)
        })
        moved.toArray(built.position, i * 3)
        turned.normalize().toArray(built.normal, i * 3)
      }
      return slim({ ...built, joints, weights }, triangles)
    },
  })
}

/** A bone in the sculpture, and how to take what it holds to where the skeleton has it. */
function limb(name: string, index: number, rig: Rig, stance: NonNullable<Bound['stance']>) {
  // It has no line. What only it holds is sculpted where the skeleton at rest has it.
  if (name === 'weapon') return { index, turn: new Quaternion(), far: () => 0, move: (at: Vector3) => at }
  const [to, end] = rig.segment(name)
  const other = stance[name.replace(/\.R$/, '.L')]
  const line = stance[name]?.map((p) => new Vector3(...p)) ?? other?.map(([x, y, z]) => new Vector3(-x, y, z)) ?? [to, end]
  const from = line[0]!.clone()
  const along = line[1]!.clone().sub(from)
  const long = along.length()
  const toward = end.clone().sub(to)
  const stretch = toward.length() / long - 1
  along.normalize()
  const turn = new Quaternion().setFromUnitVectors(along, toward.normalize())
  const near = new Vector3()
  return {
    index,
    turn,
    far: (at: Vector3) => {
      near.copy(at).sub(from)
      const t = Math.max(0, Math.min(long, near.dot(along)))
      return near.addScaledVector(along, -t).length()
    },
    move: (at: Vector3) => {
      at.sub(from)
      return at.addScaledVector(along, at.dot(along) * stretch).applyQuaternion(turn).add(to)
    },
  }
}
