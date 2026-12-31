import { MeshoptSimplifier } from 'meshoptimizer'
import { Vector3, type Group } from 'three'
import type { Rig } from './rig.ts'
import { gathered, slim, type Model } from './sculpted.ts'
import type { Built } from './toy.ts'

export interface Ridden {
  rig: Rig
  /** How far from its line the flesh of each bone goes, in metres. The right side is as the left one. */
  thick: Readonly<Record<string, number>>
}

/**
 * A sculpted animal on its bones: it is made as its skeleton stands. Its pieces say which
 * bones hold them and how many triangles they keep (`Carving` in `flesh.js`). A thick trunk and thin legs meet, so what counts is not
 * how far a bone is, but how far compared to the flesh that it has.
 */
export function mounted(make: () => Group, { rig, thick }: Ridden): () => Model {
  return () => ({
    rig,
    build() {
      const group = make()
      const bones = new Map(rig.names.map((name, index) => {
        const [from, to] = rig.segment(name)
        const line = to.clone().sub(from)
        const side = name.endsWith('.L') ? 1 : name.endsWith('.R') ? -1 : 0
        return [name, { index, from, line, square: line.lengthSq(), side, thick: thick[name.replace(/\.R$/, '.L')] }]
      }))
      const all = [...bones.keys()].filter((name) => bones.get(name)!.thick)
      return joined((group.children as Group[]).map((piece) => {
        const { on = all, triangles } = piece.userData as { on?: readonly string[]; triangles: number }
        return skinned(lighter(gathered(piece), triangles), on)
      }))

      function skinned(built: Built, names: readonly string[]): Built {
        const count = built.position.length / 3
        const [joints, weights] = [new Uint16Array(count * 4), new Float32Array(count * 4)]
        const [at, way] = [new Vector3(), new Vector3()]
        for (let i = 0; i < count; i++) {
          at.fromArray(built.position, i * 3)
          const pulls = names.map((name) => {
            const bone = bones.get(name)
            if (!bone) throw new Error(`No bone is called ${name}`)
            const t = Math.max(0, Math.min(1, way.copy(at).sub(bone.from).dot(bone.line) / bone.square))
            const far = way.copy(at).sub(bone.from).addScaledVector(bone.line, -t).length() / (bone.thick ?? 0.1)
            // A leg does not hold what is on the other side.
            const own = bone.side ? Math.max(0, Math.min(1, (at.x * bone.side + 0.05) / 0.13)) : 1
            return { index: bone.index, pull: own / (far + 0.12) ** 6 }
          }).sort((a, b) => b.pull - a.pull).slice(0, 4)
          const sum = pulls.reduce((total, { pull }) => total + pull, 0)
          pulls.forEach(({ index, pull }, n) => {
            joints[i * 4 + n] = index
            weights[i * 4 + n] = pull / sum
          })
        }
        return { ...built, joints, weights }
      }
    },
  })
}

/**
 * `slim` throws away a whole piece when it does not reach its number at once: this never does.
 * Crumbs left by what is hidden go first.
 */
function lighter(built: Built, triangles: number): Built {
  const count = built.position.length / 3
  const chief = Uint32Array.from({ length: count }, (_, i) => i)
  const find = (i: number): number => {
    while (chief[i] !== i) i = chief[i] = chief[chief[i]!]!
    return i
  }
  for (let i = 0; i < built.index.length; i += 3) for (const j of [1, 2]) chief[find(built.index[i + j]!)] = find(built.index[i]!)
  const many = new Uint32Array(count)
  for (const corner of built.index) many[find(corner)]!++
  const index = built.index.filter((_, i) => many[find(built.index[i - (i % 3)]!)]! > 24)
  const looks = new Float32Array(count * 6)
  for (let i = 0; i < count; i++) {
    looks.set(built.normal.subarray(i * 3, i * 3 + 3), i * 6)
    looks.set(built.color.subarray(i * 4, i * 4 + 3), i * 6 + 3)
  }
  const [left] = MeshoptSimplifier.simplifyWithAttributes(
    Uint32Array.from(index), built.position, 3, looks, 6, [0.5, 0.5, 0.5, 0.35, 0.35, 0.35], null, Math.min(triangles * 3, index.length), 1,
  )
  // Nothing is left to do for it but to drop the points that nobody uses.
  return slim({ ...built, index: Array.from(left) }, left.length / 3)
}

function joined(parts: readonly Built[]): Built {
  const float = (key: 'position' | 'normal' | 'color' | 'weights') => {
    const all = new Float32Array(parts.reduce((sum, part) => sum + part[key]!.length, 0))
    let at = 0
    for (const part of parts) {
      all.set(part[key]!, at)
      at += part[key]!.length
    }
    return all
  }
  let first = 0
  const index = parts.flatMap((part) => {
    const from = first
    first += part.position.length / 3
    return Array.from(part.index, (corner) => corner + from)
  })
  return {
    position: float('position'), normal: float('normal'), color: float('color'), weights: float('weights'),
    joints: Uint16Array.from(parts.flatMap((part) => Array.from(part.joints!))), index,
  }
}
