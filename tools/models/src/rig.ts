import { AnimationClip, Bone, Matrix4, Quaternion, QuaternionKeyframeTrack, Skeleton, Vector3, VectorKeyframeTrack } from 'three'

/** What moves a model: its bones and its movements. The file knows nothing else of a body. */
export interface Rig {
  /** In the order of the skeleton. */
  readonly names: readonly string[]
  /** The line covered by a bone: used to share out the skin. */
  segment(name: string): [Vector3, Vector3]
  skeleton(): { root: Bone; skeleton: Skeleton; bones: Map<string, Bone> }
  /** Bones that are larger than at rest, with all they hold. */
  readonly larger?: Readonly<Record<string, number>>
  /** The tracks are called `bone/quaternion`, `bone/position` and `bone/scale`. */
  clips(): AnimationClip[]
}

const RATE = 30

/** Turns in degrees: first around z, then x, then y. */
export function euler([x, y, z]: readonly [number, number, number], out: Quaternion): Quaternion {
  const k = Math.PI / 180
  const turn = (a: number, b: number, c: number, angle: number) => new Quaternion().setFromAxisAngle(new Vector3(a, b, c), angle * k)
  return out.copy(turn(0, 1, 0, y)).multiply(turn(1, 0, 0, x)).multiply(turn(0, 0, 1, z))
}

/** The frame of a limb: y goes from `from` to `to`, z stays as forward as it can. */
export function along(from: Vector3, to: Vector3): Matrix4 {
  const up = to.clone().sub(from).normalize()
  const side = up.clone().cross(new Vector3(0, 0, 1)).normalize()
  return new Matrix4().makeBasis(side, up, side.clone().cross(up)).setPosition(from)
}

/** What is written in the file, for each kind of track. */
export interface Tracks {
  quaternion: readonly string[]
  position?: readonly string[]
  scale?: readonly string[]
}

/** Writes down where the bones are, thirty times a second. */
export function record(name: string, time: number, bones: ReadonlyMap<string, Bone>, tracks: Tracks, apply: (time: number) => void): AnimationClip {
  const count = Math.round(time * RATE)
  const times = Array.from({ length: count + 1 }, (_, i) => (i / count) * time)
  const all = (['quaternion', 'position', 'scale'] as const).flatMap((kind) =>
    (tracks[kind] ?? []).map((bone) => ({ kind, bone, values: [] as number[] })))
  for (const at of times) {
    apply(at)
    for (const { kind, bone, values } of all) {
      const value: number[] = bones.get(bone)![kind].toArray().slice(0, kind === 'quaternion' ? 4 : 3) as number[]
      // The short way from the step before.
      const last = values.slice(-4)
      const isFar = kind === 'quaternion' && last.length > 0 && value.reduce((sum, x, i) => sum + x * last[i]!, 0) < 0
      values.push(...value.map((x) => (isFar ? -x : x)))
    }
  }
  return new AnimationClip(name, time, all.map(({ kind, bone, values }) =>
    new (kind === 'quaternion' ? QuaternionKeyframeTrack : VectorKeyframeTrack)(`${bone}/${kind}`, times, values)))
}
