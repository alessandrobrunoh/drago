import type { AnimationClip } from 'three'
import { breathe, gait, GROUND, plus, through, type Clip } from './clips.ts'
import { Human, Poser, type Build, type Pose, type Triple } from './human.ts'
import { euler, record, type Rig } from './rig.ts'

/** How goblins move: bent, on short legs, with too much joy. */

const HIPS = 0.53

/** The ears go up when it is happy, and down when it is hit. */
const ears = (clip: string, share: number): Record<string, Triple> => {
  const wave = (count: number, late = 0) => Math.sin((share * count - late) * Math.PI * 2)
  const bump = Math.sin(Math.PI * Math.min(1, share * 1.3))
  const lift = { idle: wave(2) * 4 + Math.max(0, wave(1) - 0.93) * 220, run: wave(2, 0.2) * 14 - 6, attack: 16 * Math.sin(Math.PI * share), cast: 18 * bump, hit: -38 * bump, death: -34 * Math.min(1, share * 4) }[clip] ?? 0
  const back = { run: 16, attack: -8 * bump, hit: 14 * bump, death: 14 * Math.min(1, share * 4) }[clip] ?? 0
  return { 'ear.L': [0, back, lift], 'ear.R': [0, -back, -lift] }
}

/** Hands that could hold a head. What they hold grows with them. */
const LARGER = { 'hand.L': 1.35, 'hand.R': 1.35 }

type Point = readonly [time: number, value: number]

/** A value that goes through some points, slow near each of them. */
function curve(points: readonly Point[], time: number): number {
  const next = points.findIndex(([at]) => at > time)
  if (next < 0) return points.at(-1)![1]
  if (next === 0) return points[0]![1]
  const [[from, a], [to, b]] = [points[next - 1]!, points[next]!]
  const t = (time - from) / (to - from)
  return a + (b - a) * t * t * (3 - 2 * t)
}

/**
 * A blow as the ones of the characters: the body winds up, waits for an instant and
 * then goes, all of it, with a weapon longer than it is. It lands at `blow`, as before.
 */
function strike(clip: Clip, blow: number): Clip {
  const base = clip.pose(0)
  const late = (time: number) => {
    const t = time / blow
    if (t >= 1) return time
    return blow * (t < 0.72 ? 0.68 * (1 - (1 - t / 0.72) ** 2.4) : 0.68 + 0.32 * ((t - 0.72) / 0.28) ** 1.5)
  }
  return {
    ...clip,
    pose(time) {
      const pose = clip.pose(late(time))
      const far = <K extends 'hips' | 'hipsTurn' | 'spine' | 'chest' | 'head' | 'left' | 'right'>(name: K, by: number): Pose[K] =>
        pose[name].map((x, i) => base[name][i]! + (x - base[name][i]!) * by) as Pose[K]
      return {
        ...pose,
        hips: far('hips', 1.4), hipsTurn: far('hipsTurn', 1.3), spine: far('spine', 1.3), chest: far('chest', 1.3), head: far('head', 1.3),
        left: far('left', 1.25), right: far('right', 1.25),
        squash: curve([[0, 0], [blow * 0.6, -0.16], [blow * 0.76, -0.14], [blow * 0.95, 0.2], [blow + 0.05, -0.17], [blow + 0.15, 0.05], [blow + 0.26, 0]], time),
        smear: curve([[blow * 0.76, 0], [blow * 0.96, 0.4], [blow + 0.05, 0.1], [blow + 0.14, 0]], time),
      }
    },
  }
}

export interface Folk {
  build: Build
  clips: readonly Clip[]
  /** When the attack and the spell land. */
  blows: { attack: number; cast: number }
  larger?: Readonly<Record<string, number>>
  /** Turns of the bones that only this body has, for a share of a movement. */
  more?: (clip: string, share: number) => Record<string, Triple>
}

export const goblinRig = (build: Build, clips: readonly Clip[], blows: Folk['blows']): Rig => folkRig({ build, clips, blows, more: ears })

/** Who is made like a character, and has six movements of its own. */
export function folkRig({ build, clips, blows, larger = LARGER, more = () => ({}) }: Folk): Rig {
  const human = new Human(build)
  const quaternion = human.names.filter((bone) => bone !== 'root' && bone !== 'weapon')
  return {
    names: human.names,
    larger,
    segment: (name) => human.segment(name),
    skeleton: () => human.skeleton(),
    clips: () => clips.map((clip) => (clip.name === 'attack' || clip.name === 'cast' ? strike(clip, blows[clip.name]) : clip)).map(({ name, time, pose }): AnimationClip => {
      const poser = new Poser(human)
      return record(name, time, poser.bones, { quaternion, position: ['hips'], scale: ['root', 'weapon'] }, (at) => {
        poser.apply(pose(at))
        for (const [bone, turn] of Object.entries(more(name, at / time))) euler(turn, poser.bones.get(bone)!.quaternion)
      })
    }),
  }
}

/** The run of the characters, lower and with more jumps. */
function scamper(base: Pose, time: number, arms: (sway: number, bounce: number) => Partial<Pose>): Clip {
  const run = gait(base, { time, stride: 0.27, wide: 0.12, lean: 14, arms })
  return {
    ...run,
    pose(at) {
      const pose = run.pose(at)
      const hop = Math.abs(Math.sin((at / time) * Math.PI * 2 + 0.35))
      const lower = ([x, y, z, up, out]: Pose['left']): Pose['left'] => [x, GROUND + (y - GROUND) * 0.8, z, up, out]
      return { ...pose, squash: hop * 0.16 - 0.08, hips: [0, HIPS - 0.04 + hop * 0.12, 0], head: [-32, pose.head[1], Math.sin((at / time) * Math.PI * 2) * 6], left: lower(pose.left), right: lower(pose.right) }
    },
  }
}

function yelp(base: Pose): Clip {
  return {
    name: 'hit',
    time: 0.42,
    pose: through(base, [
      [0, {}],
      [0.09, {
        hips: plus(base.hips, 0, 0.02, -0.12), hipsTurn: plus(base.hipsTurn, -12, -10, 6), spine: plus(base.spine, -14, -6, 0), chest: plus(base.chest, -22, -8, 6),
        head: [-2, 10, 14], grip: plus(base.grip, -0.05, 0.1, -0.1), other: plus(base.other, 0.08, 0.14, -0.1), cape: 20, tabard: 24, isJoined: base.isJoined,
      }],
      [0.22, { hips: plus(base.hips, 0, -0.05, -0.07), chest: plus(base.chest, 8, -2, 2), head: plus(base.head, 8, 2, 3), cape: 2, tabard: 2 }],
      [0.42, {}],
    ]),
  }
}

/** Thrown on its back, with the legs in the air for a moment. */
function flop(base: Pose): Clip {
  const flat: Partial<Pose> = {
    hips: [0, 0.16, -0.16], hipsTurn: [-82, 8, 0], spine: [-4, 4, 0], chest: [-6, 5, 0], head: [2, 30, 6],
    left: [0.24, 0.12, 0.3, 58, 28], right: [-0.2, 0.17, 0.24, 26, -30],
    grip: [-0.56, 0.1, -0.42], aim: [-0.7, 0, 0.7], isJoined: 0, other: [0.52, 0.1, -0.56], otherAim: [0.6, 0, 0.8], cape: 0, tabard: -6,
  }
  return {
    name: 'death',
    time: 1.15,
    pose: through({ ...base, other: base.isJoined ? plus(base.grip, 0.3, -0.05, 0) : base.other }, [
      [0, {}],
      [0.14, {
        hips: [0, 0.62, -0.1], hipsTurn: [-24, 10, 4], spine: [-14, 0, 0], chest: [-18, 0, 0], head: [-10, 0, 12], isJoined: 0,
        left: [0.16, 0.2, 0.12, 20, 10], right: [-0.16, 0.16, 0.06, 10, -10], grip: [-0.5, 1.1, 0.02], other: [0.5, 1.2, 0.1], cape: 24, tabard: 30,
      }],
      [0.44, { ...flat, hips: [0, 0.19, -0.16], hipsTurn: [-94, 8, 0], left: [0.2, 0.62, 0.02, 70, 14], right: [-0.18, 0.5, 0.12, 60, -14], other: [0.5, 0.4, -0.5], grip: [-0.56, 0.3, -0.4], tabard: 20 }],
      [0.62, { ...flat, hips: [0, 0.2, -0.16], hipsTurn: [-86, 8, 0], left: [0.24, 0.3, 0.26, 60, 24], right: [-0.2, 0.3, 0.22, 40, -26] }],
      [0.82, flat],
      [1.15, flat],
    ]),
  }
}

const BENT = { hipsTurn: [10, 0, 0], spine: [14, 0, 0], chest: [16, 0, 0], head: [-36, 0, 0] } satisfies Partial<Pose>

// ---- The club ---------------------------------------------------------------

const CLUB: Pose = {
  ...BENT, hips: [0, HIPS, -0.04], hipsTurn: [10, 18, 0], head: [-36, -16, 0],
  left: [0.17, GROUND, -0.1, 0, 34], right: [-0.17, GROUND, 0.13, 0, -10],
  grip: [-0.44, 0.72, 0.24], aim: [-0.35, 0.72, 0.42], isJoined: 0, second: 0, other: [0.36, 0.62, 0.26], otherAim: [-0.1, 0.55, 0.8], cape: 4, tabard: 8,
}

export const CLUB_CLIPS: readonly Clip[] = [
  breathe(CLUB),
  scamper(CLUB, 0.5, (sway, bounce) => ({
    grip: [-0.4, 0.98 + bounce * 0.05, 0.08 - sway * 0.06], aim: [-0.3, 0.75, -0.55],
    other: [0.4, 0.72 + sway * 0.1, 0.12 + sway * 0.24], otherAim: [0, 0.8, 0.6 - sway * 0.4],
  })),
  {
    // A jump, with the club as heavy as him that comes down.
    name: 'attack',
    time: 0.9,
    pose: through(CLUB, [
      [0, {}],
      [0.26, {
        hips: [-0.02, HIPS - 0.06, -0.12], hipsTurn: [4, -30, 0], spine: [0, -12, 0], chest: [0, -16, 0], head: [-18, 46, 0],
        grip: [-0.34, 1.16, -0.1], aim: [-0.25, 0.4, -0.88], other: [0.28, 0.86, 0.36], cape: 0, tabard: 4,
      }],
      [0.36, {
        hips: [0, HIPS + 0.1, 0.06], hipsTurn: [8, -4, 0], spine: [6, 0, 0], chest: [6, 0, 0], head: [-26, 6, 0],
        left: [0.16, GROUND + 0.12, -0.12, -30, 20], right: [-0.16, GROUND + 0.1, 0.22, 16, 0],
        grip: [-0.12, 1.34, 0.3], aim: [-0.1, 0.98, 0.1], other: [0.4, 1.0, 0.2], cape: 18, tabard: 26,
      }],
      [0.44, {
        hips: [0.02, HIPS - 0.09, 0.14], hipsTurn: [18, 20, 0], spine: [18, 8, 0], chest: [20, 10, 0], head: [-48, -26, 0],
        left: [0.18, GROUND + 0.04, -0.2, -34, 24], right: [-0.17, GROUND, 0.36, 0, 0],
        grip: [0.06, 0.52, 0.66], aim: [0.12, -0.3, 0.92], other: [0.44, 0.84, -0.1], cape: 30, tabard: 30,
      }],
      [0.6, {
        hips: [0.02, HIPS - 0.08, 0.13], hipsTurn: [17, 18, 0], spine: [17, 8, 0], chest: [18, 9, 0], head: [-46, -24, 0],
        left: [0.18, GROUND + 0.04, -0.2, -34, 24], right: [-0.17, GROUND, 0.36, 0, 0],
        grip: [0.05, 0.54, 0.63], aim: [0.14, -0.26, 0.92], other: [0.44, 0.8, -0.08], cape: 12, tabard: 12,
      }],
      [0.9, {}],
    ]),
  },
  {
    // It beats its chest and shouts: the heavy blows come after this.
    name: 'cast',
    time: 1,
    pose: through(CLUB, [
      [0, {}],
      [0.2, { hips: [0, HIPS - 0.07, -0.02], chest: [24, 0, 0], head: [-20, 0, 0], grip: [-0.42, 0.6, 0.3], other: [0.4, 0.6, 0.3] }],
      [0.42, {
        hips: [0, HIPS + 0.05, 0.02], hipsTurn: [-4, 0, 0], spine: [-6, 0, 0], chest: [-14, 0, 0], head: [-16, 0, -8],
        grip: [-0.44, 1.42, 0.1], aim: [0.25, 0.95, 0.1], other: [0.46, 1.36, 0.12], otherAim: [-0.3, 0.4, 0.8], cape: 14, tabard: 14,
      }],
      [0.56, {
        hips: [0, HIPS + 0.01, 0.02], hipsTurn: [-3, 0, 0], spine: [-5, 0, 0], chest: [-12, 0, 0], head: [-14, 0, 8],
        grip: [-0.45, 1.34, 0.12], aim: [-0.25, 0.95, 0.1], other: [0.46, 1.3, 0.14], otherAim: [-0.3, 0.4, 0.8], cape: 6, tabard: 6,
      }],
      [0.7, {
        hips: [0, HIPS + 0.05, 0.02], hipsTurn: [-4, 0, 0], spine: [-6, 0, 0], chest: [-14, 0, 0], head: [-16, 0, -8],
        grip: [-0.44, 1.42, 0.1], aim: [0.25, 0.95, 0.1], other: [0.46, 1.36, 0.12], otherAim: [-0.3, 0.4, 0.8], cape: 14, tabard: 14,
      }],
      [1, {}],
    ]),
  },
  yelp(CLUB),
  flop(CLUB),
]

// ---- The bow ----------------------------------------------------------------

const BOW: Pose = {
  ...BENT, hips: [0, HIPS, -0.03], hipsTurn: [8, 34, 0], spine: [10, -4, 0], chest: [12, -6, 0], head: [-28, -24, 0],
  left: [0.17, GROUND, -0.13, 0, 54], right: [-0.15, GROUND, 0.14, 0, 0],
  grip: [-0.4, 0.74, 0.32], aim: [0.25, 0.86, -0.25], isJoined: 0, second: 0, other: [0.34, 0.7, 0.26], otherAim: [0.1, 0.6, 0.8], cape: 6, tabard: 8,
}
const AIMING: Partial<Pose> = {
  hips: [0, HIPS - 0.02, 0], hipsTurn: [2, 58, 0], spine: [2, 10, 0], chest: [4, 12, 0], head: [-8, -78, 6],
  right: [-0.14, GROUND, 0.22, 0, 4], left: [0.18, GROUND, -0.18, 0, 70],
  grip: [-0.05, 1.12, 0.6], aim: [0.16, 0.98, 0.02], other: [0.14, 1.12, 0.0], otherAim: [0.1, 1, 0],
}
export const BOW_CLIPS: readonly Clip[] = [
  breathe(BOW),
  scamper(BOW, 0.48, (sway, bounce) => ({
    grip: [-0.42, 0.72 + bounce * 0.04, 0.18 - sway * 0.12], aim: [0.05, 0.6, 0.78],
    other: [0.36, 0.76 + sway * 0.08, 0.12 + sway * 0.24], otherAim: [0, 0.8, 0.6 - sway * 0.4], cape: 30 + bounce * 8,
  })),
  {
    name: 'attack',
    time: 0.9,
    pose: through(BOW, [
      [0, {}],
      [0.2, { ...AIMING, other: [-0.02, 1.1, 0.42], head: [-6, -66, 0] }],
      [0.42, AIMING],
      [0.5, { ...AIMING, cape: 8 }],
      [0.56, { ...AIMING, other: [0.26, 1.14, -0.16], chest: [-2, 18, 0], grip: [-0.05, 1.11, 0.63], aim: [0.1, 0.96, 0.22], cape: 20 }],
      [0.9, {}],
    ]),
  },
  {
    name: 'cast',
    time: 1,
    pose: through(BOW, [
      [0, {}],
      [0.22, { ...AIMING, hips: [0, HIPS - 0.08, 0], other: [-0.02, 1.0, 0.42], head: [0, -66, 0] }],
      [0.5, { ...AIMING, spine: [-8, 10, 0], chest: [-12, 12, 0], head: [-20, -70, 0], grip: [-0.08, 1.46, 0.42], aim: [0.1, 0.62, -0.76], other: [0.14, 1.12, -0.02], cape: 4 }],
      [0.6, { ...AIMING, hips: [0, HIPS + 0.03, 0], spine: [-9, 10, 0], chest: [-15, 14, 0], head: [-20, -72, 0], grip: [-0.08, 1.5, 0.42], aim: [0.1, 0.55, -0.82], other: [0.28, 1.06, -0.16], cape: 24, tabard: 16 }],
      [1, {}],
    ]),
  },
  yelp(BOW),
  flop(BOW),
]

// ---- The staff --------------------------------------------------------------

const STAFF: Pose = {
  ...BENT, hips: [0, HIPS, -0.02], hipsTurn: [12, 10, 0], spine: [18, -4, 0], chest: [20, -4, 0], head: [-44, -4, 0],
  left: [0.15, GROUND, 0.04, 0, 22], right: [-0.15, GROUND, -0.05, 0, -24],
  grip: [-0.4, 0.8, 0.32], aim: [-0.06, 0.99, 0.08], isJoined: 0, second: 0, other: [0.26, 0.74, 0.42], otherAim: [-0.75, 0.55, 0.35], cape: 3, tabard: 6,
}
export const STAFF_CLIPS: readonly Clip[] = [
  breathe(STAFF),
  scamper(STAFF, 0.56, (sway, bounce) => ({
    grip: [-0.4, 0.78 + bounce * 0.04, 0.22 - sway * 0.08], aim: [-0.2, 0.74, 0.62],
    other: [0.36, 0.76 + sway * 0.06, 0.16 + sway * 0.2], otherAim: [0, 0.8, 0.5], cape: 24 + bounce * 6,
  })),
  {
    name: 'attack',
    time: 0.95,
    pose: through(STAFF, [
      [0, {}],
      [0.3, {
        hips: [0, HIPS + 0.01, -0.08], hipsTurn: [0, -18, 0], spine: [2, -8, 0], chest: [2, -10, 0], head: [-18, 28, 0],
        grip: [-0.42, 1.12, 0.06], aim: [-0.2, 0.86, -0.46], other: [0.2, 0.92, 0.42], otherAim: [-0.5, 0.8, 0.2], cape: -2,
      }],
      [0.42, {
        hips: [0, HIPS - 0.05, 0.1], hipsTurn: [14, 20, 0], spine: [16, 10, 0], chest: [16, 12, 0], head: [-40, -30, 0],
        right: [-0.14, GROUND, 0.24, 0, -6], left: [0.16, GROUND + 0.03, -0.14, -18, 30],
        grip: [-0.22, 0.96, 0.58], aim: [0.05, 0.4, 0.9], other: [0.44, 0.92, 0.04], otherAim: [0.4, 0.8, -0.2], cape: 24, tabard: 20,
      }],
      [0.6, {
        hips: [0, HIPS - 0.04, 0.09], hipsTurn: [13, 18, 0], spine: [15, 9, 0], chest: [15, 11, 0], head: [-38, -28, 0],
        right: [-0.14, GROUND, 0.24, 0, -6], left: [0.16, GROUND + 0.03, -0.14, -18, 30],
        grip: [-0.22, 0.95, 0.57], aim: [0.05, 0.44, 0.88], other: [0.44, 0.9, 0.04], otherAim: [0.4, 0.8, -0.2], cape: 10, tabard: 10,
      }],
      [0.95, {}],
    ]),
  },
  {
    // It dances on one foot, with the staff to the sky.
    name: 'cast',
    time: 1.1,
    pose: through(STAFF, [
      [0, {}],
      [0.22, { hips: [0, HIPS - 0.08, 0], chest: [26, 0, 0], head: [-30, 0, 0], grip: [-0.34, 0.68, 0.38], other: [0.26, 0.66, 0.42] }],
      [0.42, {
        hips: [-0.05, HIPS + 0.07, 0], hipsTurn: [-4, 14, -5], spine: [-4, 0, 0], chest: [-10, 0, 0], head: [-20, 0, -14], left: [0.2, GROUND + 0.22, 0.12, -20, 30],
        grip: [-0.4, 1.32, 0.18], aim: [0.2, 0.97, 0.08], other: [0.46, 1.3, 0.16], otherAim: [-0.4, 0.4, 0.8], cape: 22, tabard: 24,
      }],
      [0.6, {
        hips: [0.05, HIPS + 0.02, 0], hipsTurn: [-4, -14, 5], spine: [-4, 0, 0], chest: [-10, 0, 0], head: [-20, 0, 14], right: [-0.2, GROUND + 0.2, 0.12, -20, -30],
        grip: [-0.44, 1.3, 0.18], aim: [-0.2, 0.97, 0.08], other: [0.44, 1.34, 0.16], otherAim: [-0.4, 0.4, 0.8], cape: 14, tabard: 14,
      }],
      [0.8, {
        hips: [0, HIPS + 0.04, 0.01], hipsTurn: [-2, 0, 0], spine: [-2, 0, 0], chest: [-8, 0, 0], head: [-18, 0, 0],
        grip: [-0.42, 1.3, 0.2], aim: [0, 0.99, 0.08], other: [0.44, 1.3, 0.2], otherAim: [-0.4, 0.4, 0.8], cape: 8, tabard: 8,
      }],
      [1.1, {}],
    ]),
  },
  yelp(STAFF),
  flop(STAFF),
]
