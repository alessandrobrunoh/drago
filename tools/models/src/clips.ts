import { AnimationClip, QuaternionKeyframeTrack, Vector3, VectorKeyframeTrack, type Bone } from 'three'
import { Poser, type Pose } from './human.ts'

const RATE = 30
const ROUND = Math.PI * 2
/** Height of the ankles when a foot is on the ground. */
const GROUND = 0.115

const GUARD: Pose = {
  hips: [0, 0.725, 0],
  hipsTurn: [0, -20, 0],
  spine: [6, 6, 0],
  chest: [5, 5, 0],
  head: [-2, 10, 0],
  left: [0.25, GROUND, 0.15, 0, 14],
  right: [-0.27, GROUND, -0.15, 0, -34],
  grip: [-0.24, 0.92, 0.46],
  aim: [-0.42, 0.8, 0.3],
  second: -0.24,
  cape: 4,
  tabard: 3,
}

type Change = Partial<Pose>

/** From a posture to the next, smoothly and through all of them. */
function through(keys: readonly (readonly [time: number, change: Change])[]): (time: number) => Pose {
  const poses = keys.map(([time, change]) => ({ time, pose: { ...GUARD, ...change } }))
  const at = (i: number) => poses[Math.max(0, Math.min(poses.length - 1, i))]!
  return (time) => {
    let i = poses.findIndex((key) => key.time > time) - 1
    if (i < 0) i = poses.length - 2
    const [a, b, c, d] = [at(i - 1), at(i), at(i + 1), at(i + 2)]
    const long = c.time - b.time
    const t = Math.max(0, Math.min(1, (time - b.time) / long))
    const mix = (p: number, q: number, r: number, s: number) => {
      const before = ((r - p) / (c.time - a.time)) * long
      const after = ((s - q) / (d.time - b.time)) * long
      return (2 * t ** 3 - 3 * t ** 2 + 1) * q + (t ** 3 - 2 * t ** 2 + t) * before +
        (3 * t ** 2 - 2 * t ** 3) * r + (t ** 3 - t ** 2) * after
    }
    const pose = {} as Record<string, unknown>
    for (const key of Object.keys(GUARD) as (keyof Pose)[]) {
      const [p, q, r, s] = [a.pose[key], b.pose[key], c.pose[key], d.pose[key]]
      pose[key] = Array.isArray(q)
        ? q.map((x, n) => mix((p as number[])[n]!, x, (r as number[])[n]!, (s as number[])[n]!))
        : mix(p as number, q as number, r as number, s as number)
    }
    return pose as unknown as Pose
  }
}

const IDLE = 2.4
function idle(time: number): Pose {
  const breath = Math.sin((time / IDLE) * ROUND)
  const late = Math.sin((time / IDLE) * ROUND - 0.9)
  return {
    ...GUARD,
    hips: [0, 0.725 + breath * 0.009, 0],
    chest: [5 - breath * 2.4, 5, 0],
    head: [-2 + late * 1.8, 10, 0],
    grip: [-0.24, 0.92 + late * 0.016, 0.46],
    aim: [-0.42, 0.8 + late * 0.03, 0.3],
    cape: 4 + late * 3,
    tabard: 3 + late * 2,
  }
}

const RUN = 0.6
function run(time: number): Pose {
  const phase = (time / RUN) * ROUND
  const foot = (turn: number, side: number): Pose['left'] => {
    const share = ((((phase + turn) / ROUND) % 1) + 1) % 1
    // On the ground for less than half of the time, then in the air to the front.
    if (share < 0.42) {
      const s = share / 0.42
      return [side * 0.16, GROUND + 0.08 * Math.max(0, (s - 0.6) / 0.4), 0.31 - 0.68 * s, s < 0.2 ? 14 * (1 - s * 5) : -48 * Math.max(0, (s - 0.45) / 0.55), side * 8]
    }
    const s = (share - 0.42) / 0.58
    const smooth = s * s * (3 - 2 * s)
    return [side * 0.15, GROUND + 0.08 * (1 - s) + 0.22 * Math.sin(Math.PI * s ** 0.8), -0.37 + 0.68 * smooth, -48 - 22 * Math.sin(Math.PI * s) + 62 * smooth, side * 8]
  }
  const sway = Math.sin(phase + 0.5)
  const bounce = Math.cos(phase * 2 - 1.1)
  return {
    ...GUARD,
    hips: [0, 0.71 + bounce * 0.032, 0],
    hipsTurn: [12, -sway * 9, -Math.cos(phase) * 4],
    spine: [9, sway * 8, 0],
    chest: [8, sway * 10, 0],
    head: [-18, -sway * 6, 0],
    left: foot(0, 1),
    right: foot(Math.PI, -1),
    grip: [-0.24 + sway * 0.03, 0.96 + bounce * 0.025, 0.5 - sway * 0.03],
    aim: [-0.5, 0.72, 0.05 + bounce * 0.06],
    cape: 30 + bounce * 7,
    tabard: 12 + Math.sin(phase * 2) * 10,
  }
}

const HIT: Change = {
  left: [0.25, GROUND, 0.36, 0, 10], right: [-0.26, GROUND + 0.05, -0.24, -30, -18],
}
const slash = through([
  [0, {}],
  [0.32, {
    hips: [-0.03, 0.75, -0.07], hipsTurn: [-6, -38, 0], spine: [-8, -14, 0], chest: [-10, -18, 0], head: [8, 44, 0],
    grip: [-0.26, 1.42, 0.22], aim: [-0.4, 0.6, -0.68], cape: -2,
  }],
  [0.4, {
    hips: [0, 0.74, 0.02], hipsTurn: [2, -18, 0], spine: [2, -4, 0], chest: [2, -4, 0], head: [2, 18, 0],
    left: [0.25, GROUND + 0.06, 0.26, 14, 10], grip: [-0.12, 1.46, 0.45], aim: [-0.16, 0.97, 0.2], cape: 10,
  }],
  [0.47, {
    ...HIT, hips: [0.02, 0.66, 0.1], hipsTurn: [12, 10, 0], spine: [13, 9, 0], chest: [13, 11, 0], head: [-16, -10, 0],
    grip: [0.0, 1.02, 0.72], aim: [0.1, 0.1, 0.99], cape: 26, tabard: 12,
  }],
  [0.55, {
    ...HIT, hips: [0.02, 0.63, 0.12], hipsTurn: [14, 22, 0], spine: [15, 13, 0], chest: [15, 15, 0], head: [-18, -22, 0],
    grip: [0.1, 0.72, 0.68], aim: [0.4, -0.3, 0.86], cape: 32, tabard: 16,
  }],
  [0.74, {
    ...HIT, hips: [0.02, 0.64, 0.11], hipsTurn: [13, 20, 0], spine: [14, 12, 0], chest: [13, 13, 0], head: [-16, -20, 0],
    grip: [0.1, 0.71, 0.66], aim: [0.43, -0.28, 0.86], cape: 12, tabard: 8,
  }],
  [1.05, {}],
])

const CLIPS = [
  { name: 'idle', time: IDLE, pose: idle },
  { name: 'run', time: RUN, pose: run },
  { name: 'slash', time: 1.05, pose: slash },
]

/** The movements, written on the bones that will be exported. */
export function makeClips(bones: ReadonlyMap<string, Bone>): AnimationClip[] {
  return CLIPS.map(({ name, time, pose }) => {
    const poser = new Poser()
    const count = Math.round(time * RATE)
    const times = Array.from({ length: count + 1 }, (_, i) => (i / count) * time)
    const turns = new Map([...bones.keys()].map((bone) => [bone, [] as number[]]))
    const places: number[] = []
    for (const at of times) {
      poser.apply(pose(at))
      for (const [bone, values] of turns) {
        const turn = poser.bones.get(bone)!.quaternion.toArray()
        // The short way from the step before.
        const last = values.slice(-4)
        const isFar = last.length > 0 && turn.reduce((sum, x, i) => sum + x * last[i]!, 0) < 0
        values.push(...turn.map((x) => (isFar ? -x : x)))
      }
      places.push(...poser.bones.get('hips')!.getWorldPosition(new Vector3()).toArray())
    }
    const tracks = [...turns].filter(([bone]) => bone !== 'root' && bone !== 'weapon')
      .map(([bone, values]) => new QuaternionKeyframeTrack(`${bones.get(bone)!.uuid}.quaternion`, times, values))
    return new AnimationClip(name, time, [...tracks, new VectorKeyframeTrack(`${bones.get('hips')!.uuid}.position`, times, places)])
  })
}
