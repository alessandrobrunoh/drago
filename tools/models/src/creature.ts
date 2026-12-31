import { Bone, Quaternion, Skeleton, Vector3, type AnimationClip } from 'three'
import { euler, record, type Rig } from './rig.ts'

export type Point = readonly [number, number, number]

/** A bone at rest. The names of a pair end with `.L` and `.R`, and only the left one is written. */
export type Rest = readonly [name: string, parent: string | null, at: Point, tip?: Point]

/**
 * A posture, as differences from the rest:
 * - `bone`: the turn, in degrees;
 * - `@bone`: how far it is moved, in metres;
 * - `*bone`: how much larger it is on each axis;
 * - `leg`: `[x, y, z, paw, hock]`, how far the foot is from its place on the
 *   ground, and how much its last two bones are turned (up is positive).
 *
 * A name that ends with `.*` is for the left, and the right does the same in a mirror.
 */
export type Pose = Readonly<Record<string, readonly number[]>>

export interface Clip {
  name: string
  time: number
  isLoop?: boolean
  pose: (time: number) => Pose
}

export interface Shape {
  rests: readonly Rest[]
  /** The bones of each leg, from the body to the paw: three, or four with a hock. */
  legs?: Readonly<Record<string, readonly string[]>>
  /** Seconds that a bone is late: tails, ears and wings follow the body. */
  late?: Readonly<Record<string, number>>
  clips: readonly Clip[]
}

const flip = (name: string) => name.replace(/\.L$/, '.R')

function pairs(pose: Pose, legs: Readonly<Record<string, unknown>>): Record<string, readonly number[]> {
  const all: Record<string, readonly number[]> = {}
  for (const [name, value] of Object.entries(pose)) {
    if (!name.endsWith('.*')) {
      all[name] = value
      continue
    }
    const [x = 0, y = 0, z = 0, ...more] = value
    const base = name.slice(0, -2)
    all[`${base}.L`] = value
    if (base.startsWith('*')) all[`${base}.R`] = value
    else if (base.startsWith('@') || `${base}.L` in legs) all[`${base}.R`] = [-x, y, z, ...more]
    else all[`${base}.R`] = [x, -y, -z]
  }
  return all
}

/** Adds postures one over the other. */
export function sum(...poses: readonly Pose[]): Pose {
  const all: Record<string, number[]> = {}
  for (const pose of poses) {
    for (const [name, value] of Object.entries(pose)) {
      const old = all[name] ?? []
      all[name] = Array.from({ length: Math.max(old.length, value.length) }, (_, i) => (old[i] ?? 0) + (value[i] ?? 0))
    }
  }
  return all
}

export const times = (pose: Pose, by: number): Pose =>
  Object.fromEntries(Object.entries(pose).map(([name, value]) => [name, value.map((x) => x * by)]))

/** From a posture to the next, smoothly and through all of them. */
export function through(keys: readonly (readonly [time: number, pose: Pose])[]): (time: number) => Pose {
  const names = new Map<string, number>()
  for (const [, pose] of keys) for (const [name, value] of Object.entries(pose)) names.set(name, Math.max(names.get(name) ?? 0, value.length))
  const at = (i: number) => keys[Math.max(0, Math.min(keys.length - 1, i))]!
  return (time) => {
    let i = keys.findIndex(([start]) => start > time) - 1
    if (i < 0) i = time <= 0 ? 0 : keys.length - 2
    const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)]
    const long = c[0] - b[0]
    const t = Math.max(0, Math.min(1, (time - b[0]) / long))
    const [t2, t3] = [t * t, t * t * t]
    return Object.fromEntries([...names].map(([name, size]) => [name, Array.from({ length: size }, (_, n) => {
      const [p, q, r, s] = [a, b, c, d].map(([, pose]) => pose[name]?.[n] ?? 0) as [number, number, number, number]
      // A posture that is the highest of its neighbours stays the highest: no swinging beyond it.
      const before = (q - p) * (r - q) <= 0 ? 0 : ((r - p) / (c[0] - a[0])) * long
      const after = (r - q) * (s - r) <= 0 ? 0 : ((s - q) / (d[0] - b[0])) * long
      return (2 * t3 - 3 * t2 + 1) * q + (t3 - 2 * t2 + t) * before + (3 * t2 - 2 * t3) * r + (t3 - t2) * after
    })]))
  }
}

/** The whole body shorter and wider, or longer and thinner, as rubber. */
export const squash = (by: number): Pose => ({ '*root': [-by * 0.6, by, -by * 0.6] })

/**
 * Blows as in a cartoon: the body winds up quickly, stays there for an instant,
 * then all of it goes in three frames and lands heavy. `blows` are the moments
 * when they land: the game counts on them, and they stay where they are.
 */
export function strike(clip: Clip, blows: readonly number[], { more = 1.25, soft = 0.12 } = {}): Clip {
  const start = clip.pose(0)
  const late = (time: number) => {
    const next = blows.findIndex((blow) => time < blow)
    if (next < 0) return time
    const [from, to] = [blows[next - 1] ?? 0, blows[next]!]
    const t = (time - from) / (to - from)
    return from + (to - from) * (t < 0.72 ? 0.68 * (1 - (1 - t / 0.72) ** 2.4) : 0.68 + 0.32 * ((t - 0.72) / 0.28) ** 1.5)
  }
  // Low while it waits, long while it goes, flat when it lands.
  const rubber = through([[0, {}], ...blows.flatMap((blow, i): [number, Pose][] => {
    const from = blows[i - 1] ?? 0
    const long = blow - from
    return [
      ...(i ? [] : [[blow - long * 0.4, squash(-soft)] as [number, Pose]]),
      [blow - long * 0.24, squash(-soft * 0.9)], [blow - long * 0.05, squash(soft * 1.2)], [blow + 0.05, squash(-soft)],
    ]
  }), [blows.at(-1)! + 0.16, squash(soft * 0.3)], [blows.at(-1)! + 0.27, {}]])
  return {
    ...clip,
    pose(time) {
      const pose = clip.pose(late(time))
      const all = Object.fromEntries(Object.entries(pose).map(([name, value]) =>
        [name, value.map((x, i) => { const was = start[name]?.[i] ?? 0; return was + (x - was) * more })]))
      return sum(all, rubber(time))
    },
  }
}

export interface Step {
  /** Metres in front and behind its place reached by the foot. */
  far: number
  high: number
  /** Share of the time on the ground. */
  ground?: number
  /** Degrees of the paw and of the hock while it is lifted. */
  paw?: number
  hock?: number
}

/** A foot that walks: `share` is the part of the step done, from 0 to 1. */
export function step(share: number, { far, high, ground = 0.5, paw = 60, hock = 25 }: Step): readonly number[] {
  const at = ((share % 1) + 1) % 1
  if (at < ground) {
    const s = at / ground
    // The heel goes up first.
    const push = Math.max(0, (s - 0.7) / 0.3) ** 2
    return [0, push * high * 0.15, far * (1 - 2 * s), -paw * 0.45 * push, -hock * 0.5 * push]
  }
  const s = (at - ground) / (1 - ground)
  const smooth = s * s * (3 - 2 * s)
  const up = Math.sin(Math.PI * s ** 0.85)
  return [0, high * (up + 0.15 * (1 - s) ** 3), far * (2 * smooth - 1), -paw * (up * 0.95 + 0.45 * (1 - s) ** 3) + paw * 0.3 * s ** 4 * (1 - s) * 5, -hock * (up + 0.5 * (1 - s) ** 3)]
}

/** The bones of a creature, and its movements. */
export class Creature implements Rig {
  readonly names: readonly string[]
  private readonly rests: readonly Rest[]
  private readonly shape: Shape

  constructor(shape: Shape) {
    this.shape = shape
    const mirror = (at: Point): Point => [-at[0], at[1], at[2]]
    this.rests = shape.rests.flatMap((rest): Rest[] => {
      const [name, parent, at, tip] = rest
      if (!name.endsWith('.L')) return [rest]
      return [rest, [flip(name), parent && flip(parent), mirror(at), tip && mirror(tip)]]
    })
    this.names = this.rests.map(([name]) => name)
  }

  private find(name: string): Rest {
    const rest = this.rests.find(([other]) => other === name)
    if (!rest) throw new Error(`No bone is called ${name}`)
    return rest
  }

  rest(name: string): Vector3 {
    return new Vector3(...this.find(name)[2])
  }

  segment(name: string): [Vector3, Vector3] {
    const [, , at, tip] = this.find(name)
    const next = this.rests.find(([, parent]) => parent === name)
    return [new Vector3(...at), new Vector3(...(tip ?? next?.[2] ?? [at[0], at[1] + 0.05, at[2]] as const))]
  }

  skeleton(): { root: Bone; skeleton: Skeleton; bones: Map<string, Bone> } {
    const bones = new Map<string, Bone>()
    for (const [name, parent, at] of this.rests) {
      const bone = new Bone()
      bone.name = name
      bone.position.set(...at)
      if (parent) {
        bone.position.sub(this.rest(parent))
        bones.get(parent)!.add(bone)
      }
      bones.set(name, bone)
    }
    const root = bones.get(this.names[0]!)!
    root.updateMatrixWorld(true)
    return { root, bones, skeleton: new Skeleton([...bones.values()]) }
  }

  clips(): AnimationClip[] {
    const { clips, legs = {}, late = {} } = this.shape
    const lag = new Map(Object.entries(late).flatMap(([name, time]) => [[name, time], [flip(name), time]] as const))
    // Every movement has the same tracks, so that none leaves something behind.
    const used = new Set(clips.flatMap(({ pose, time }) =>
      Array.from({ length: 9 }, (_, i) => Object.keys(pairs(pose((time * i) / 8), legs))).flat()))
    for (const name of used) if (!(name in legs)) this.find(name.replace(/^[@*]/, ''))
    const of = (mark: string) => [...used].filter((name) => name.startsWith(mark)).map((name) => name.slice(1))
    const tracks = { quaternion: this.names.filter((name) => name !== 'root'), position: of('@'), scale: of('*') }
    return clips.map(({ name, time, isLoop, pose }) => {
      const { root, bones } = this.skeleton()
      const memory = new Map<number, Record<string, readonly number[]>>()
      return record(name, time, bones, tracks, (at) => {
        memory.clear()
        const poseAt = (delay: number) => {
          let found = memory.get(delay)
          if (!found) {
            const then = isLoop ? (((at - delay) % time) + time) % time : Math.max(0, at - delay)
            found = pairs(pose(then), legs)
            memory.set(delay, found)
          }
          return found
        }
        const value = (mark: string, bone: string): [number, number, number] => {
          const [x = 0, y = 0, z = 0] = poseAt(lag.get(bone) ?? 0)[mark + bone] ?? []
          return [x, y, z]
        }
        for (const [bone, parent, place] of this.rests) {
          const one = bones.get(bone)!
          euler(value('', bone), one.quaternion)
          one.position.set(...place).add(new Vector3(...value('@', bone)))
          if (parent) one.position.sub(this.rest(parent))
          const [x, y, z] = value('*', bone)
          one.scale.set(1 + x, 1 + y, 1 + z)
        }
        // The feet are placed by a body of the right size, that is squashed at the end.
        const size = root.scale.clone()
        root.scale.setScalar(1)
        root.updateMatrixWorld(true)
        for (const [leg, names] of Object.entries(legs)) this.stand(bones, names, poseAt(0)[leg] ?? [])
        root.scale.copy(size)
      })
    })
  }

  /** Bends a leg to put its foot in a place of the world. At rest nothing is turned. */
  private stand(bones: Map<string, Bone>, names: readonly string[], [x = 0, y = 0, z = 0, paw = 0, hock = 0]: readonly number[]): void {
    const bone = (i: number) => bones.get(names[i]!)!
    const rest = (i: number) => this.rest(names[i]!)
    const world = (at: Bone, turn: Quaternion) => {
      at.quaternion.copy(at.parent!.getWorldQuaternion(new Quaternion()).invert().multiply(turn))
      at.updateMatrixWorld(true)
    }
    const last = names.length - 1
    const foot = rest(last).add(new Vector3(x, y, z))
    const tilt = euler([-hock, 0, 0], new Quaternion())
    const target = last === 3 ? foot.clone().sub(rest(3).sub(rest(2)).applyQuaternion(tilt)) : foot

    const body = bone(0).parent!.getWorldQuaternion(new Quaternion())
    const from = bone(0).getWorldPosition(new Vector3())
    const [one, two] = [rest(1).sub(rest(0)), rest(2).sub(rest(1))]
    const [a, b] = [one.length(), two.length()]
    const whole = rest(2).sub(rest(0)).normalize()
    // The knee stays on the side where it is at rest.
    const pole = one.clone().addScaledVector(whole, -one.dot(whole)).applyQuaternion(body)
    const line = target.clone().sub(from)
    const long = Math.max(Math.abs(a - b) * 1.05, Math.min(line.length(), (a + b) * 0.998))
    line.normalize()
    const side = pole.addScaledVector(line, -pole.dot(line)).normalize()
    const near = (a * a - b * b + long * long) / (2 * long)
    const middle = line.clone().multiplyScalar(near).addScaledVector(side, Math.sqrt(Math.max(0, a * a - near * near)))
    const point = (at: Bone, was: Vector3, is: Vector3) => {
      const parent = at.parent!.getWorldQuaternion(new Quaternion()).invert()
      at.quaternion.setFromUnitVectors(was.clone().normalize(), is.clone().applyQuaternion(parent).normalize())
      at.updateMatrixWorld(true)
    }
    point(bone(0), one, middle)
    point(bone(1), two, line.multiplyScalar(long).sub(middle))
    if (last === 3) world(bone(2), tilt)
    world(bone(last), euler([-paw, 0, 0], new Quaternion()))
  }
}
