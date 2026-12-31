import type { AnimationClip } from 'three'
import { Human, LARGER, Poser, type Build, type Pose } from './human.ts'
import { record, type Rig } from './rig.ts'

const ROUND = Math.PI * 2
/** Height of the ankles when a foot is on the ground. */
const GROUND = 0.115

type Change = Partial<Pose>
/** Every character has all of them, in this order: the game finds them by number. */
type Name = 'idle' | 'run' | 'attack' | 'cast' | 'hit' | 'death'
type Clip = { name: Name; time: number; pose: (time: number) => Pose }

/** From a posture to the next, smoothly and through all of them. */
function through(base: Pose, keys: readonly (readonly [time: number, change: Change])[]): (time: number) => Pose {
  const poses = keys.map(([time, change]) => ({ time, pose: { ...base, ...change } }))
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
    for (const key of Object.keys(base) as (keyof Pose)[]) {
      const [p, q, r, s] = [a.pose[key], b.pose[key], c.pose[key], d.pose[key]]
      pose[key] = Array.isArray(q)
        ? q.map((x, n) => mix((p as number[])[n]!, x, (r as number[])[n]!, (s as number[])[n]!))
        : mix(p as number, q as number, r as number, s as number)
    }
    return pose as unknown as Pose
  }
}

const IDLE = 2.4
/** Stands and breathes. The hands go up and down a little later. */
function breathe(base: Pose): Clip {
  return {
    name: 'idle',
    time: IDLE,
    pose(time) {
      // Two breaths, while the weight goes from a leg to the other.
      const breath = Math.sin((time / IDLE) * ROUND * 2)
      const late = Math.sin((time / IDLE) * ROUND * 2 - 0.9)
      const side = Math.sin((time / IDLE) * ROUND)
      const lift = ([x, y, z]: Pose['grip'], by: number): Pose['grip'] => [x + side * 0.012, y + late * by, z]
      return {
        ...base,
        hips: [base.hips[0] + side * 0.018, base.hips[1] - 0.012 + breath * 0.016, base.hips[2]],
        hipsTurn: plus(base.hipsTurn, 0, side * 2, side * 1.6),
        chest: [base.chest[0] - breath * 4, base.chest[1] - side * 3, base.chest[2]],
        head: [base.head[0] + late * 3, base.head[1] + side * 3, base.head[2] - side * 3],
        grip: lift(base.grip, 0.03),
        other: lift(base.other, 0.036),
        aim: lift(base.aim, 0.05),
        cape: base.cape + late * 6,
        tabard: base.tabard + late * 4,
        squash: breath * 0.02,
      }
    },
  }
}

const plus = (a: Pose['grip'], x: number, y: number, z: number): Pose['grip'] => [a[0] + x, a[1] + y, a[2] + z]

/** A line through some points, with soft ends: `[time, value]`. */
function curve(points: readonly (readonly [time: number, value: number])[], time: number): number {
  const after = points.findIndex(([at]) => at > time)
  if (after < 0) return points.at(-1)![1]
  if (after === 0) return points[0]![1]
  const [[from, a], [to, b]] = [points[after - 1]!, points[after]!]
  const t = (time - from) / (to - from)
  return a + (b - a) * t * t * (3 - 2 * t)
}

/** Makes a body shorter and wider, or longer and thinner, as rubber. */
const rubber = (clip: Clip, points: readonly (readonly [time: number, value: number])[]): Clip =>
  ({ ...clip, pose: (time) => ({ ...clip.pose(time), squash: curve(points, time) }) })

/** How much more than a true body a cartoon turns, bends and jumps. */
const MORE = 1.4

/**
 * A blow as in a cartoon. The body winds up and stays there for an instant, then
 * all of it goes in three frames, the weapon longer than it is, and lands heavy.
 * `blow` is when it lands: the game counts on it.
 */
function strike(clip: Clip, blow: number): Clip {
  const base = clip.pose(0)
  const far = (was: readonly number[], is: readonly number[], by: number) => is.map((x, i) => was[i]! + (x - was[i]!) * by)
  const late = (time: number) => {
    const t = time / blow
    if (t >= 1) return time
    return blow * (t < 0.72 ? 0.68 * (1 - (1 - t / 0.72) ** 2.4) : 0.68 + 0.32 * ((t - 0.72) / 0.28) ** 1.5)
  }
  return {
    ...clip,
    pose(time) {
      const pose = clip.pose(late(time))
      return {
        ...pose,
        hips: far(base.hips, pose.hips, MORE) as Pose['hips'],
        hipsTurn: far(base.hipsTurn, pose.hipsTurn, MORE) as Pose['hipsTurn'],
        spine: far(base.spine, pose.spine, MORE) as Pose['spine'],
        chest: far(base.chest, pose.chest, MORE) as Pose['chest'],
        head: far(base.head, pose.head, MORE) as Pose['head'],
        left: far(base.left, pose.left, 1.25) as Pose['left'],
        right: far(base.right, pose.right, 1.25) as Pose['right'],
        cape: base.cape + (pose.cape - base.cape) * 1.6,
        tabard: base.tabard + (pose.tabard - base.tabard) * 1.6,
        squash: curve([[0, 0], [blow * 0.6, -0.13], [blow * 0.76, -0.11], [blow * 0.95, 0.16], [blow + 0.05, -0.13], [blow + 0.15, 0.04], [blow + 0.26, 0]], time),
        smear: curve([[blow * 0.76, 0], [blow * 0.96, 0.42], [blow + 0.05, 0.12], [blow + 0.14, 0]], time),
      }
    },
  }
}

/** The blow of someone else: the chest goes back, the arms open. */
function stagger(base: Pose): Clip {
  return rubber({
    name: 'hit',
    time: 0.42,
    pose: through(base, [
      [0, {}],
      [0.07, {
        hips: plus(base.hips, 0, -0.05, -0.14), hipsTurn: plus(base.hipsTurn, -10, -14, 8), spine: plus(base.spine, -18, -10, 0),
        chest: plus(base.chest, -20, -12, 8), head: [26, 10, 14], grip: plus(base.grip, -0.08, 0.12, -0.12), other: plus(base.other, 0.12, 0.16, -0.1),
        cape: 26, tabard: 24,
      }],
      [0.2, {
        hips: plus(base.hips, 0, -0.05, -0.09), hipsTurn: plus(base.hipsTurn, 4, -6, 3), spine: plus(base.spine, 8, -3, 0),
        chest: plus(base.chest, 10, -5, 3), head: [16, 3, 5], cape: 2, tabard: 2,
      }],
      [0.42, {}],
    ]),
  }, [[0, 0], [0.05, -0.18], [0.15, 0.1], [0.27, -0.04], [0.42, 0]])
}

/** On the knees, then on the back. The last posture is the one that stays. */
function fall(base: Pose): Clip {
  const flat: Change = {
    hips: [0, 0.17, -0.12], hipsTurn: [-84, 6, 0], spine: [-3, 4, 0], chest: [-4, 5, 0], head: [6, 22, 0],
    left: [0.22, 0.12, 0.56, 62, 22], right: [-0.2, 0.2, 0.42, 30, -24],
    grip: [-0.58, 0.12, -0.52], aim: [-0.75, 0.0, 0.66], isJoined: 0, other: [0.56, 0.12, -0.62], otherAim: [0.6, 0, 0.8], cape: 0, tabard: -4,
  }
  return rubber({
    name: 'death',
    time: 1.3,
    pose: through({ ...base, other: base.isJoined ? plus(base.grip, 0.3, -0.05, 0) : base.other }, [
      [0, {}],
      [0.16, {
        hips: [0, 0.86, -0.12], hipsTurn: [-14, 12, 0], spine: [-20, 0, 0], chest: [-22, 0, 0], head: [-26, 0, 10],
        left: [0.2, 0.26, 0.1, -20, 14], right: [-0.2, 0.22, -0.06, -30, -14],
        grip: plus(base.grip, -0.1, 0.1, -0.1), cape: 14,
      }],
      [0.5, {
        hips: [0, 0.46, -0.06], hipsTurn: [6, 4, 0], spine: [10, 0, 0], chest: [10, 4, 0], head: [22, 0, 0], isJoined: 0,
        left: [0.17, 0.13, -0.3, -58, 8], right: [-0.17, 0.13, -0.32, -58, -8],
        grip: [-0.46, 0.52, 0.12], aim: [-0.5, -0.1, 0.86], other: [0.4, 0.5, 0.14], otherAim: [0.2, 0.2, 0.9], cape: 4,
      }],
      [0.88, {
        ...flat, hips: [0, 0.25, -0.1], hipsTurn: [-58, 6, 0], left: [0.21, 0.14, 0.36, 40, 20], right: [-0.2, 0.2, 0.28, 10, -22],
        grip: [-0.56, 0.4, -0.34], other: [0.54, 0.42, -0.4], cape: 8, tabard: 6,
      }],
      [1.08, flat],
      [1.3, flat],
    ]),
  }, [[0, 0], [0.05, -0.12], [0.18, 0.14], [0.42, 0], [0.55, -0.14], [0.72, 0.04], [0.95, 0], [1.02, -0.08], [1.18, 0]])
}

interface Gait {
  time: number
  /** Tiles in front and behind the body reached by a foot. */
  stride: number
  /** Half the distance between the feet. */
  wide: number
  lean: number
  /** What the arms do, from the sway (-1 to 1) and the bounce of the body. */
  arms: (sway: number, bounce: number) => Change
}

function gait(base: Pose, { time, stride, wide, lean, arms }: Gait): Clip {
  return {
    name: 'run',
    time,
    pose(at) {
      const phase = (at / time) * ROUND
      const foot = (turn: number, side: number): Pose['left'] => {
        const share = ((((phase + turn) / ROUND) % 1) + 1) % 1
        // On the ground for less than half of the time, then in the air to the front.
        if (share < 0.42) {
          const s = share / 0.42
          return [side * wide, GROUND + 0.08 * Math.max(0, (s - 0.6) / 0.4), stride * (0.92 - 2 * s), s < 0.2 ? 14 * (1 - s * 5) : -48 * Math.max(0, (s - 0.45) / 0.55), side * 8]
        }
        const s = (share - 0.42) / 0.58
        const smooth = s * s * (3 - 2 * s)
        return [side * wide * 0.95, GROUND + 0.08 * (1 - s) + 0.29 * Math.sin(Math.PI * s ** 0.8), stride * (2 * smooth - 1.08), -48 - 22 * Math.sin(Math.PI * s) + 62 * smooth, side * 8]
      }
      const sway = Math.sin(phase + 0.5)
      const bounce = Math.cos(phase * 2 - 1.1)
      return {
        ...base,
        hips: [0, 0.715 + bounce * 0.05, 0],
        hipsTurn: [lean * 1.15, -sway * 14, -Math.cos(phase) * 7],
        spine: [lean * 0.85, sway * 11, 0],
        chest: [lean * 0.7, sway * 14, Math.cos(phase) * 5],
        head: [-lean * 1.6 - bounce * 4, -sway * 8, -Math.cos(phase) * 5],
        left: foot(0, 1),
        right: foot(Math.PI, -1),
        cape: 38 + bounce * 14,
        tabard: 16 + Math.sin(phase * 2) * 16,
        squash: bounce * 0.055,
        ...arms(sway * 1.35, bounce * 1.5),
      }
    },
  }
}

// ---- The great sword, in both hands -----------------------------------------

const GREAT: Pose = {
  hips: [0, 0.725, 0], hipsTurn: [0, -20, 0], spine: [6, 6, 0], chest: [5, 5, 0], head: [-2, 10, 0],
  left: [0.25, GROUND, 0.15, 0, 14], right: [-0.27, GROUND, -0.15, 0, -34],
  grip: [-0.24, 0.92, 0.46], aim: [-0.42, 0.8, 0.3],
  isJoined: 1, second: -0.24, other: [0, 0, 0], otherAim: [0, 1, 0],
  cape: 4, tabard: 3,
}
const HIT: Change = { left: [0.25, GROUND, 0.36, 0, 10], right: [-0.26, GROUND + 0.05, -0.24, -30, -18] }

const greatsword: Clip[] = [
  breathe(GREAT),
  gait(GREAT, {
    time: 0.6, stride: 0.34, wide: 0.16, lean: 12,
    arms: (sway, bounce) => ({ grip: [-0.24 + sway * 0.03, 0.96 + bounce * 0.025, 0.5 - sway * 0.03], aim: [-0.5, 0.72, 0.05 + bounce * 0.06] }),
  }),
  {
    name: 'attack',
    time: 1.05,
    pose: through(GREAT, [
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
    ]),
  },
  {
    // The sword goes up, then its point into the ground.
    name: 'cast',
    time: 1,
    pose: through(GREAT, [
      [0, {}],
      [0.3, {
        hips: [0, 0.76, -0.03], hipsTurn: [-4, 0, 0], spine: [-6, 0, 0], chest: [-8, 0, 0], head: [2, 0, 0],
        grip: [-0.06, 1.36, 0.4], aim: [0.04, -0.99, 0.12], second: -0.2, cape: -2,
      }],
      [0.44, {
        hips: [0, 0.6, 0.06], hipsTurn: [14, 0, 0], spine: [12, 0, 0], chest: [10, 0, 0], head: [-18, 0, 0],
        left: [0.27, GROUND, 0.24, 0, 20], grip: [-0.04, 1.08, 0.56], aim: [0.02, -1, 0.04], second: -0.2, cape: 34, tabard: 20,
      }],
      [0.66, {
        hips: [0, 0.61, 0.05], hipsTurn: [13, 0, 0], spine: [11, 0, 0], chest: [9, 0, 0], head: [-16, 0, 0],
        left: [0.27, GROUND, 0.24, 0, 20], grip: [-0.04, 1.09, 0.55], aim: [0.02, -1, 0.04], second: -0.2, cape: 14, tabard: 10,
      }],
      [1, {}],
    ]),
  },
  stagger(GREAT),
  fall(GREAT),
]

// ---- The sabre, in one hand -------------------------------------------------

const SABRE: Pose = {
  hips: [0, 0.68, 0], hipsTurn: [4, 34, 0], spine: [8, -8, 0], chest: [6, -10, 0], head: [-8, -14, 0],
  left: [0.2, GROUND, -0.22, 0, 52], right: [-0.16, GROUND, 0.24, 0, 0],
  grip: [-0.42, 0.88, 0.3], aim: [-0.25, 0.42, 0.87],
  isJoined: 0, second: 0, other: [0.38, 1.02, 0.18], otherAim: [0.1, 0.5, 0.85],
  cape: 8, tabard: 4,
}

const sabre: Clip[] = [
  breathe(SABRE),
  gait(SABRE, {
    time: 0.52, stride: 0.4, wide: 0.1, lean: 16,
    // The blade is dragged behind, the other arm swings.
    arms: (sway, bounce) => ({
      grip: [-0.46, 0.78 + bounce * 0.03, -0.12 - sway * 0.08], aim: [-0.35, -0.12 + bounce * 0.05, -0.92],
      other: [0.34 - Math.max(0, sway) * 0.08, 0.95 + sway * 0.08, 0.14 + sway * 0.26], otherAim: [0, 0.8, 0.6 - sway * 0.4],
      cape: 40 + bounce * 8,
    }),
  }),
  {
    name: 'attack',
    time: 0.78,
    pose: through(SABRE, [
      [0, {}],
      [0.2, {
        hips: [-0.02, 0.7, -0.05], hipsTurn: [0, -24, 0], spine: [-4, -16, 0], chest: [-4, -22, 0], head: [2, 40, 0],
        grip: [-0.5, 1.32, -0.12], aim: [-0.5, 0.6, -0.62], other: [0.26, 1.1, 0.4], otherAim: [0, 0.9, 0.3], cape: 2,
      }],
      [0.29, {
        hips: [0.03, 0.64, 0.12], hipsTurn: [10, 14, 0], spine: [10, 12, 0], chest: [10, 14, 0], head: [-12, -10, 0],
        right: [-0.14, GROUND, 0.42, 0, 0], left: [0.2, GROUND + 0.05, -0.28, -30, 40],
        grip: [-0.12, 1.08, 0.62], aim: [-0.3, 0.15, 0.94], other: [0.4, 1.0, 0.02], otherAim: [0.2, 0.4, 0.8], cape: 26, tabard: 12,
      }],
      [0.36, {
        hips: [0.04, 0.62, 0.14], hipsTurn: [12, 34, 0], spine: [12, 22, 0], chest: [10, 26, 0], head: [-14, -36, 0],
        right: [-0.14, GROUND, 0.42, 0, 0], left: [0.2, GROUND + 0.06, -0.28, -34, 40],
        grip: [0.3, 0.86, 0.48], aim: [0.88, -0.2, 0.4], other: [0.46, 0.94, -0.14], otherAim: [0.2, 0.2, 0.9], cape: 34, tabard: 16,
      }],
      [0.5, {
        hips: [0.04, 0.63, 0.13], hipsTurn: [11, 32, 0], spine: [11, 20, 0], chest: [9, 24, 0], head: [-13, -34, 0],
        right: [-0.14, GROUND, 0.42, 0, 0], left: [0.2, GROUND + 0.06, -0.28, -34, 40],
        grip: [0.31, 0.84, 0.44], aim: [0.93, -0.24, 0.2], other: [0.46, 0.94, -0.12], otherAim: [0.2, 0.2, 0.9], cape: 16, tabard: 8,
      }],
      [0.78, {}],
    ]),
  },
  {
    // The free hand throws the fire.
    name: 'cast',
    time: 0.8,
    pose: through(SABRE, [
      [0, {}],
      [0.24, {
        hips: [-0.02, 0.68, -0.06], hipsTurn: [0, 50, 0], spine: [-2, 14, 0], chest: [-4, 18, 0], head: [2, -62, 0],
        grip: [-0.44, 0.86, 0.12], other: [0.42, 1.1, -0.22], otherAim: [0.3, 0.9, 0.1], cape: 2,
      }],
      [0.36, {
        hips: [0.02, 0.64, 0.1], hipsTurn: [8, -8, 0], spine: [8, -12, 0], chest: [8, -16, 0], head: [-10, 26, 0],
        right: [-0.16, GROUND, 0.3, 0, 0], left: [0.2, GROUND + 0.05, -0.26, -28, 40],
        grip: [-0.5, 0.86, -0.1], aim: [-0.5, 0.1, -0.85], other: [0.1, 1.2, 0.64], otherAim: [-0.1, 1, 0.1], cape: 30, tabard: 14,
      }],
      [0.54, {
        hips: [0.02, 0.65, 0.09], hipsTurn: [7, -6, 0], spine: [7, -10, 0], chest: [7, -14, 0], head: [-9, 22, 0],
        right: [-0.16, GROUND, 0.3, 0, 0], left: [0.2, GROUND + 0.05, -0.26, -28, 40],
        grip: [-0.5, 0.86, -0.08], aim: [-0.5, 0.1, -0.85], other: [0.1, 1.19, 0.62], otherAim: [-0.1, 1, 0.1], cape: 14, tabard: 8,
      }],
      [0.8, {}],
    ]),
  },
  stagger(SABRE),
  fall(SABRE),
]

// ---- A staff: it stands beside, the other hand makes the spells -------------

const STAFF: Pose = {
  hips: [0, 0.75, 0], hipsTurn: [0, 12, 0], spine: [2, -4, 0], chest: [2, -4, 0], head: [2, -4, 0],
  left: [0.15, GROUND, 0.08, 0, 18], right: [-0.15, GROUND, -0.06, 0, -22],
  grip: [-0.42, 0.98, 0.24], aim: [-0.08, 0.99, 0.06],
  isJoined: 0, second: 0, other: [0.3, 0.98, 0.34], otherAim: [-0.75, 0.55, 0.35],
  cape: 3, tabard: 7,
}

const staff: Clip[] = [
  breathe(STAFF),
  gait(STAFF, {
    time: 0.6, stride: 0.28, wide: 0.1, lean: 10,
    arms: (sway, bounce) => ({
      grip: [-0.4, 0.92 + bounce * 0.03, 0.2 - sway * 0.08], aim: [-0.2, 0.74, 0.62],
      other: [0.34, 0.92 + sway * 0.05, 0.14 + sway * 0.2], otherAim: [0, 0.8, 0.5],
      cape: 24 + bounce * 6,
    }),
  }),
  {
    name: 'attack',
    time: 0.95,
    pose: through(STAFF, [
      [0, {}],
      [0.3, {
        hips: [0, 0.74, -0.05], hipsTurn: [-4, -16, 0], spine: [-6, -8, 0], chest: [-8, -8, 0], head: [2, 22, 0],
        grip: [-0.42, 1.3, 0.12], aim: [-0.2, 0.86, -0.46], other: [0.2, 1.14, 0.42], otherAim: [-0.5, 0.8, 0.2], cape: -2,
      }],
      [0.42, {
        hips: [0, 0.69, 0.08], hipsTurn: [8, 18, 0], spine: [8, 10, 0], chest: [8, 10, 0], head: [-8, -26, 0],
        right: [-0.14, GROUND, 0.24, 0, -6], left: [0.16, GROUND + 0.03, -0.14, -18, 30],
        grip: [-0.24, 1.18, 0.56], aim: [0.05, 0.5, 0.86], other: [0.42, 1.12, 0.1], otherAim: [0.4, 0.8, -0.2], cape: 22, tabard: 14,
      }],
      [0.6, {
        hips: [0, 0.7, 0.07], hipsTurn: [7, 16, 0], spine: [7, 9, 0], chest: [7, 9, 0], head: [-7, -24, 0],
        right: [-0.14, GROUND, 0.24, 0, -6], left: [0.16, GROUND + 0.03, -0.14, -18, 30],
        grip: [-0.24, 1.17, 0.55], aim: [0.05, 0.54, 0.84], other: [0.42, 1.1, 0.1], otherAim: [0.4, 0.8, -0.2], cape: 10, tabard: 8,
      }],
      [0.95, {}],
    ]),
  },
  {
    // The staff and the free hand go up, and the light comes from above.
    name: 'cast',
    time: 1,
    pose: through(STAFF, [
      [0, {}],
      [0.22, {
        hips: [0, 0.69, 0], hipsTurn: [6, 8, 0], spine: [8, 0, 0], chest: [8, 0, 0], head: [8, 0, 0],
        grip: [-0.36, 0.86, 0.34], aim: [-0.04, 0.99, 0.12], other: [0.24, 0.9, 0.42], otherAim: [-0.7, 0.6, 0.3], cape: 6,
      }],
      [0.42, {
        hips: [0, 0.775, 0.02], hipsTurn: [-4, 4, 0], spine: [-8, 0, 0], chest: [-12, 0, 0], head: [-14, 0, 0],
        grip: [-0.44, 1.5, 0.22], aim: [-0.14, 0.98, 0.08], other: [0.44, 1.56, 0.2], otherAim: [-0.4, 0.4, 0.8], cape: 22, tabard: 14,
      }],
      [0.7, {
        hips: [0, 0.77, 0.02], hipsTurn: [-4, 4, 0], spine: [-7, 0, 0], chest: [-11, 0, 0], head: [-13, 0, 0],
        grip: [-0.44, 1.48, 0.22], aim: [-0.14, 0.98, 0.08], other: [0.45, 1.54, 0.2], otherAim: [-0.4, 0.4, 0.8], cape: 12, tabard: 8,
      }],
      [1, {}],
    ]),
  },
  stagger(STAFF),
  fall(STAFF),
]

// ---- A bow, in the right hand: the left one pulls ---------------------------

const BOW: Pose = {
  hips: [0, 0.725, 0], hipsTurn: [0, 38, 0], spine: [4, -6, 0], chest: [4, -8, 0], head: [-2, -22, 0],
  left: [0.17, GROUND, -0.16, 0, 58], right: [-0.14, GROUND, 0.17, 0, 4],
  grip: [-0.4, 0.94, 0.36], aim: [0.28, 0.86, -0.3],
  isJoined: 0, second: 0, other: [0.36, 0.92, 0.2], otherAim: [0.1, 0.6, 0.8],
  cape: 5, tabard: 3,
}
/** The bow in front of the eyes. */
const AIMING: Change = {
  hips: [0, 0.71, 0.01], hipsTurn: [0, 56, 0], spine: [0, 10, 0], chest: [-2, 12, 0], head: [2, -76, 0],
  right: [-0.13, GROUND, 0.24, 0, 4], left: [0.17, GROUND, -0.2, 0, 70],
  grip: [-0.05, 1.42, 0.62], aim: [0.12, 0.99, 0.02], other: [0.12, 1.43, 0.0], otherAim: [0.1, 1, 0],
}

const bow: Clip[] = [
  breathe(BOW),
  gait(BOW, {
    time: 0.54, stride: 0.37, wide: 0.1, lean: 14,
    arms: (sway, bounce) => ({
      grip: [-0.42, 0.9 + bounce * 0.03, 0.2 - sway * 0.1], aim: [0.05, 0.62, 0.78],
      other: [0.34, 0.95 + sway * 0.07, 0.12 + sway * 0.24], otherAim: [0, 0.8, 0.6 - sway * 0.4],
      cape: 36 + bounce * 7,
    }),
  }),
  {
    name: 'attack',
    time: 0.9,
    pose: through(BOW, [
      [0, {}],
      [0.2, { ...AIMING, other: [-0.02, 1.4, 0.44], head: [2, -66, 0] }],
      [0.42, AIMING],
      [0.5, { ...AIMING, cape: 8 }],
      // The string goes, and the hand jumps back.
      [0.56, { ...AIMING, other: [0.22, 1.42, -0.16], chest: [-5, 18, 0], grip: [-0.05, 1.41, 0.65], aim: [0.1, 0.97, 0.2], cape: 20 }],
      [0.9, {}],
    ]),
  },
  {
    // Shot to the sky.
    name: 'cast',
    time: 1,
    pose: through(BOW, [
      [0, {}],
      [0.22, { ...AIMING, hips: [0, 0.67, 0], other: [-0.02, 1.3, 0.44], head: [6, -66, 0] }],
      [0.5, {
        ...AIMING, spine: [-10, 10, 0], chest: [-14, 12, 0], head: [-14, -70, 0],
        grip: [-0.08, 1.78, 0.42], aim: [0.1, 0.62, -0.76], other: [0.14, 1.4, -0.02], cape: 4,
      }],
      [0.6, {
        ...AIMING, hips: [0, 0.74, 0], spine: [-11, 10, 0], chest: [-17, 14, 0], head: [-14, -72, 0],
        grip: [-0.08, 1.82, 0.42], aim: [0.1, 0.55, -0.82], other: [0.26, 1.32, -0.16], cape: 24, tabard: 12,
      }],
      [1, {}],
    ]),
  },
  stagger(BOW),
  fall(BOW),
]

/** When the attack and the spell of a style land: the same numbers are in `people.rs`. */
function dramatic(clips: readonly Clip[], attack: number, cast: number): Clip[] {
  return clips.map((clip) => {
    if (clip.name === 'attack') return strike(clip, attack)
    return clip.name === 'cast' ? strike(clip, cast) : clip
  })
}

/** Every body has the movements of every weapon, one style after the other. */
const STYLES = {
  greatsword: dramatic(greatsword, 0.5, 0.44), sabre: dramatic(sabre, 0.32, 0.36), staff: dramatic(staff, 0.42, 0.42), bow: dramatic(bow, 0.56, 0.6),
}

// ---- On a mount, whatever the weapon ----------------------------------------

/**
 * Sitting, with the hands on the reins. The origin stays between the feet of who
 * stands: the hips are `SEAT` above it, and go on the bone `saddle` of the mount.
 */
export const SEAT = 0.62
const RIDE: Pose = {
  hips: [0, SEAT, 0], hipsTurn: [-4, 0, 0], spine: [8, 0, 0], chest: [6, 0, 0], head: [-8, 0, 0],
  left: [0.37, 0.2, 0.17, 12, 16], right: [-0.37, 0.2, 0.17, 12, -16],
  grip: [-0.13, 0.94, 0.42], aim: [0.45, 0.85, 0.25],
  isJoined: 0, second: 0, other: [0.13, 0.94, 0.42], otherAim: [-0.45, 0.85, 0.25],
  cape: 14, tabard: 30, isSeated: true,
}
/** True legs go down to the belly of the animal. */
const LONG: Pose = {
  ...RIDE,
  left: [0.42, -0.03, 0.1, 10, 30], right: [-0.42, -0.03, 0.1, 10, -30],
  grip: [-0.12, 0.88, 0.4], other: [0.12, 0.88, 0.4],
  // A long cape lies on the rump. What hangs in front lies on the withers, and its tip folds
  // into the body of the mount: straight on, it would come out of the neck.
  drape: [2, 44, 16], lap: [48, -72],
}
const RIDING = 1

function ride(base: Pose, at: number): Pose {
  const wave = Math.sin((at / RIDING) * ROUND)
  const late = Math.sin((at / RIDING) * ROUND - 0.9)
  return {
    ...base,
    hips: [0, SEAT + wave * 0.022, 0],
    hipsTurn: [-4 + wave * 4, 0, 0],
    spine: [8 - wave * 3, 0, 0],
    chest: [6 - late * 3, 0, 0],
    head: [-8 + late * 3, 0, 0],
    grip: plus(base.grip, 0, late * 0.025, wave * 0.015),
    other: plus(base.other, 0, late * 0.025, wave * 0.015),
    cape: base.cape + late * 9,
    tabard: base.tabard + late * 4,
    ...(base.drape && { drape: plus(base.drape, late * 3, late * 2, late * 4) }),
    ...(base.lap && { lap: [base.lap[0] + late * 3, base.lap[1]] as const }),
  }
}

/** The movements, called `style-name`. The tracks are called `bone/quaternion` and `bone/position`. */
export function makeClips(human: Human): AnimationClip[] {
  const all = Object.entries(STYLES).flatMap(([style, clips]) => clips.map((clip) => ({ ...clip, name: `${style}-${clip.name}` })))
  // The new ones go at the end: the others keep their number.
  const sitting = human.stance ? LONG : RIDE
  return [...all, { name: 'ride', time: RIDING, pose: (at: number) => ride(sitting, at) }].map(({ name, time, pose }) => recordPoses(human, name, time, pose))
}

export function recordPoses(human: Human, name: string, time: number, pose: (time: number) => Pose): AnimationClip {
  const poser = new Poser(human)
  const quaternion = human.names.filter((bone) => bone !== 'root' && bone !== 'weapon')
  return record(name, time, poser.bones, { quaternion, position: ['hips'], scale: ['root', 'weapon'] }, (at) => poser.apply(pose(at)))
}

/** The bones of a character, with the movements of all the weapons. */
export function characterRig(build: Build): Rig {
  const human = new Human(build)
  return {
    names: human.names,
    // The hands of a sculpture are large enough already.
    ...(build.stance ? {} : { larger: LARGER }),
    segment: (name) => human.segment(name),
    skeleton: () => human.skeleton(),
    clips: () => makeClips(human),
  }
}

/** For who is made like a character, and moves in another way: `goblin-clips.ts`. */
export { breathe, gait, GROUND, plus, through, type Clip }
