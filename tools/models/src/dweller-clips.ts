import { breathe, gait, GROUND, plus, through, type Clip } from './clips.ts'
import type { Pose } from './human.ts'

/** How the people of the dungeons move: the blind keeper, the snuffer, and who has no face. */

/** Hit from the front, for a body that stands as `base`. */
function stagger(base: Pose, more = 1): Clip {
  return {
    name: 'hit',
    time: 0.42,
    pose: through(base, [
      [0, {}],
      [0.08, {
        hips: plus(base.hips, 0, -0.03, -0.12 * more), hipsTurn: plus(base.hipsTurn, -12 * more, -10, 6), spine: plus(base.spine, -14 * more, -6, 0), chest: plus(base.chest, -18 * more, -8, 6),
        head: plus(base.head, 24 * more, 6, 12), grip: plus(base.grip, -0.05, 0.1, -0.1), other: plus(base.other, 0.1, 0.14, -0.1), cape: 24, tabard: 24, squash: -0.12,
      }],
      [0.22, { hips: plus(base.hips, 0, -0.04, -0.07), chest: plus(base.chest, 8, -2, 2), head: plus(base.head, 6, 2, 3), cape: 2, tabard: 2, squash: 0.06 }],
      [0.42, {}],
    ]),
  }
}

/** On the knees and then on the back, in less than a second. `thick` is how high the hips are once it lies. */
function drop(base: Pose, thick: number): Clip {
  const flat: Partial<Pose> = {
    hips: [0, thick, -0.12], hipsTurn: [-86, 8, 0], spine: [-3, 4, 0], chest: [-4, 5, 0], head: [8, 20, 0],
    left: [0.24, 0.13, 0.5, 60, 24], right: [-0.22, 0.2, 0.38, 30, -26],
    grip: [-0.6, 0.12, -0.46], aim: [-0.75, 0, 0.66], isJoined: 0, other: [0.56, 0.12, -0.6], otherAim: [0.6, 0, 0.8], cape: 0, tabard: -4,
  }
  return {
    name: 'death',
    time: 0.95,
    pose: through({ ...base, squash: 0, other: base.isJoined ? plus(base.grip, 0.3, -0.05, 0) : base.other }, [
      [0, {}],
      [0.12, {
        hips: plus(base.hips, 0, 0.06, -0.1), hipsTurn: [-20, 12, 4], spine: [-14, 0, 0], chest: [-18, 0, 0], head: [-14, 0, 12], isJoined: 0,
        left: [0.2, 0.2, 0.12, -10, 14], right: [-0.2, 0.18, 0, -20, -14], grip: plus(base.grip, -0.14, 0.12, -0.12), other: [0.48, 1.15, 0.12], cape: 20, tabard: 20, squash: 0.12,
      }],
      [0.36, { ...flat, hips: [0, 0.4, -0.14], hipsTurn: [-52, 8, 0], grip: [-0.58, 0.5, -0.24], other: [0.54, 0.6, -0.3], left: [0.22, 0.2, 0.3, 30, 20], right: [-0.2, 0.24, 0.24, 10, -20], cape: 16 }],
      [0.52, { ...flat, hips: [0, thick - 0.02, -0.12], hipsTurn: [-94, 8, 0], left: [0.24, 0.4, 0.42, 66, 24], right: [-0.22, 0.42, 0.34, 50, -26], squash: -0.1 }],
      [0.68, { ...flat, squash: 0.03 }],
      [0.8, flat],
      [0.95, flat],
    ]),
  }
}

// ---- The keeper: he feels the way with an anchor ------------------------------

const KEEPER: Pose = {
  hips: [0, 0.7, -0.02], hipsTurn: [6, -18, 0], spine: [12, 5, 0], chest: [14, 5, 0], head: [-20, 8, 0],
  left: [0.26, GROUND, 0.14, 0, 16], right: [-0.27, GROUND, -0.14, 0, -34],
  grip: [-0.3, 0.86, 0.44], aim: [-0.5, 0.84, 0.1], isJoined: 1, second: -0.3, other: [0, 0, 0], otherAim: [0, 1, 0], cape: 4, tabard: 4,
}
const LISTENS = breathe(KEEPER)

export const KEEPER_CLIPS: readonly Clip[] = [
  {
    // He turns his head to one side and to the other: he only hears.
    ...LISTENS,
    pose(time) {
      const pose = LISTENS.pose(time)
      const turn = Math.sin((time / LISTENS.time) * Math.PI * 2)
      return { ...pose, head: [pose.head[0], 8 + 34 * Math.sign(turn) * Math.abs(turn) ** 0.5, 12 * turn] }
    },
  },
  gait(KEEPER, {
    time: 0.8, stride: 0.27, wide: 0.17, lean: 13,
    arms: (sway, bounce) => ({ grip: [-0.3 + sway * 0.04, 0.88 + bounce * 0.03, 0.4 - sway * 0.05], aim: [-0.62, 0.74, -0.2 + bounce * 0.1] }),
  }),
  {
    // All the weight of the iron, from over his hat to the ground.
    name: 'attack',
    time: 1.1,
    pose: through(KEEPER, [
      [0, {}],
      [0.32, {
        hips: [-0.02, 0.74, -0.1], hipsTurn: [-6, -34, 0], spine: [-8, -12, 0], chest: [-12, -14, 0], head: [6, 40, 0],
        grip: [-0.24, 1.44, 0.12], aim: [-0.25, 0.45, -0.86],
      }],
      [0.42, {
        hips: [0, 0.76, 0.04], hipsTurn: [2, -10, 0], spine: [4, -2, 0], chest: [4, -2, 0], head: [-4, 10, 0],
        left: [0.25, GROUND + 0.08, 0.3, 14, 10], grip: [-0.08, 1.48, 0.42], aim: [-0.06, 0.98, 0.18], tabard: 20,
      }],
      [0.5, {
        hips: [0.02, 0.6, 0.14], hipsTurn: [16, 12, 0], spine: [18, 8, 0], chest: [18, 8, 0], head: [-32, -16, 0],
        left: [0.26, GROUND, 0.38, 0, 10], right: [-0.26, GROUND + 0.05, -0.26, -32, -18],
        grip: [0.04, 0.82, 0.72], aim: [0.06, -0.42, 0.9], tabard: 26,
      }],
      [0.72, {
        hips: [0.02, 0.61, 0.13], hipsTurn: [15, 11, 0], spine: [17, 8, 0], chest: [17, 8, 0], head: [-30, -14, 0],
        left: [0.26, GROUND, 0.38, 0, 10], right: [-0.26, GROUND + 0.05, -0.26, -32, -18],
        grip: [0.04, 0.82, 0.71], aim: [0.06, -0.4, 0.9], tabard: 8,
      }],
      [1.1, {}],
    ]),
  },
  {
    // Around him, for whoever thinks that he does not see.
    name: 'cast',
    time: 1.1,
    pose: through(KEEPER, [
      [0, {}],
      [0.32, {
        hips: [-0.05, 0.66, -0.04], hipsTurn: [4, -54, 0], spine: [6, -20, 0], chest: [6, -24, 0], head: [-10, 74, 0],
        grip: [-0.5, 0.92, 0.06], aim: [-0.6, 0.16, -0.78],
      }],
      [0.44, {
        hips: [0, 0.63, 0.1], hipsTurn: [10, 2, 0], spine: [10, 6, 0], chest: [8, 8, 0], head: [-20, -8, 0],
        left: [0.26, GROUND, 0.34, 0, 14], right: [-0.27, GROUND + 0.04, -0.2, -24, -24],
        grip: [-0.12, 0.9, 0.62], aim: [-0.3, 0.02, 0.95], tabard: 18,
      }],
      [0.5, {
        hips: [0.04, 0.62, 0.12], hipsTurn: [10, 26, 0], spine: [10, 18, 0], chest: [8, 20, 0], head: [-20, -40, 0],
        left: [0.26, GROUND, 0.34, 0, 14], right: [-0.27, GROUND + 0.04, -0.2, -24, -24],
        grip: [0.2, 0.9, 0.56], aim: [0.8, 0.02, 0.6], tabard: 24,
      }],
      [0.7, {
        hips: [0.05, 0.63, 0.1], hipsTurn: [9, 36, 0], spine: [9, 22, 0], chest: [7, 24, 0], head: [-18, -56, 0],
        left: [0.26, GROUND, 0.34, 0, 14], right: [-0.27, GROUND + 0.04, -0.2, -24, -24],
        grip: [0.3, 0.9, 0.42], aim: [0.98, 0.0, 0.1], tabard: 8,
      }],
      [1.1, {}],
    ]),
  },
  stagger(KEEPER, 0.7),
  drop(KEEPER, 0.27),
]

// ---- The snuffer: a hurry to be in the dark -----------------------------------

const SNUFFER: Pose = {
  hips: [0, 0.68, -0.03], hipsTurn: [10, 14, 0], spine: [16, -4, 0], chest: [18, -5, 0], head: [-30, -6, 0],
  left: [0.14, GROUND, 0.06, 0, 20], right: [-0.14, GROUND, -0.08, 0, -26],
  grip: [-0.38, 0.92, 0.3], aim: [-0.08, 0.99, 0.08], isJoined: 0, second: 0, other: [0.24, 0.9, 0.42], otherAim: [-0.7, 0.6, 0.3], cape: 4, tabard: 4,
}

export const SNUFFER_CLIPS: readonly Clip[] = [
  breathe(SNUFFER),
  gait(SNUFFER, {
    time: 0.5, stride: 0.29, wide: 0.09, lean: 18,
    arms: (sway, bounce) => ({
      grip: [-0.34, 0.9 + bounce * 0.04, 0.26 - sway * 0.06], aim: [-0.12, 0.62, 0.78 + bounce * 0.05],
      other: [0.3, 0.92 + sway * 0.06, 0.2 + sway * 0.18], otherAim: [0, 0.8, 0.5],
    }),
  }),
  {
    // As he does with the flames: the bell comes down on it.
    name: 'attack',
    time: 0.9,
    pose: through(SNUFFER, [
      [0, {}],
      [0.26, {
        hips: [0, 0.74, -0.08], hipsTurn: [-4, -18, 0], spine: [-6, -8, 0], chest: [-8, -10, 0], head: [0, 30, 0],
        grip: [-0.3, 1.36, 0.14], aim: [-0.12, 0.8, -0.56], other: [0.2, 1.1, 0.42], otherAim: [-0.5, 0.8, 0.2],
      }],
      [0.42, {
        hips: [0, 0.6, 0.12], hipsTurn: [16, 16, 0], spine: [16, 8, 0], chest: [16, 10, 0], head: [-30, -28, 0],
        right: [-0.14, GROUND, 0.3, 0, -6], left: [0.15, GROUND + 0.04, -0.2, -24, 30],
        grip: [-0.08, 0.94, 0.66], aim: [0.08, -0.12, 0.99], other: [0.4, 1.0, 0.0], otherAim: [0.4, 0.8, -0.2], tabard: 20,
      }],
      [0.58, {
        hips: [0, 0.61, 0.11], hipsTurn: [15, 15, 0], spine: [15, 8, 0], chest: [15, 9, 0], head: [-28, -26, 0],
        right: [-0.14, GROUND, 0.3, 0, -6], left: [0.15, GROUND + 0.04, -0.2, -24, 30],
        grip: [-0.08, 0.93, 0.65], aim: [0.08, -0.1, 0.99], other: [0.4, 0.98, 0.0], otherAim: [0.4, 0.8, -0.2], tabard: 8,
      }],
      [0.9, {}],
    ]),
  },
  {
    // He bows to the dark, and calls it with both arms.
    name: 'cast',
    time: 1.05,
    pose: through(SNUFFER, [
      [0, {}],
      [0.26, {
        hips: [0, 0.6, -0.04], hipsTurn: [16, 6, 0], spine: [20, 0, 0], chest: [22, 0, 0], head: [-16, 0, 0],
        grip: [-0.24, 0.72, 0.42], aim: [-0.1, 0.96, 0.26], other: [0.2, 0.7, 0.44], otherAim: [-0.6, 0.6, 0.4],
      }],
      [0.46, {
        hips: [0, 0.77, 0.02], hipsTurn: [-6, 0, 0], spine: [-6, 0, 0], chest: [-10, 0, 0], head: [-10, 0, 0],
        grip: [-0.44, 1.42, 0.18], aim: [-0.2, 0.97, 0.1], other: [0.48, 1.4, 0.18], otherAim: [-0.4, 0.4, 0.8], tabard: 18,
      }],
      [0.7, {
        hips: [0, 0.75, 0.02], hipsTurn: [-5, 0, 0], spine: [-5, 0, 0], chest: [-8, 0, 0], head: [-10, 0, 0],
        grip: [-0.44, 1.38, 0.2], aim: [-0.14, 0.98, 0.1], other: [0.48, 1.36, 0.2], otherAim: [-0.4, 0.4, 0.8], tabard: 6,
      }],
      [1.05, {}],
    ]),
  },
  stagger(SNUFFER, 1.2),
  drop(SNUFFER, 0.2),
]

// ---- Who has no face: everything is a dance -----------------------------------

const FACELESS: Pose = {
  hips: [0, 0.85, 0], hipsTurn: [0, 26, 0], spine: [-2, -6, 0], chest: [-3, -8, 0], head: [4, -12, 0],
  left: [0.13, GROUND, -0.16, 0, 60], right: [-0.1, GROUND, 0.16, 0, 0],
  grip: [-0.44, 0.98, 0.34], aim: [-0.34, -0.42, 0.84], isJoined: 0, second: 0, other: [0.3, 1.0, -0.16], otherAim: [-0.4, 0.8, 0.3], cape: 4, tabard: 4,
}
const LUNGE: Partial<Pose> = {
  hips: [0.0, 0.7, 0.26], hipsTurn: [12, 40, 0], spine: [6, 10, 0], chest: [4, 14, 0], head: [-12, -60, 0],
  right: [-0.08, GROUND, 0.62, 0, 0], left: [0.16, GROUND + 0.04, -0.4, -26, 60],
  grip: [-0.02, 1.2, 0.86], aim: [0.02, 0.02, 1], other: [0.42, 1.34, -0.4], otherAim: [0.2, 0.9, 0.2], cape: 44, tabard: 20,
}
const STRIDES = gait(FACELESS, {
  time: 0.62, stride: 0.42, wide: 0.07, lean: 9,
  arms: (sway, bounce) => ({
    grip: [-0.44, 0.96 + bounce * 0.03, 0.0 - sway * 0.06], aim: [-0.3, -0.34 + bounce * 0.04, -0.88],
    other: [0.34, 1.02 + sway * 0.06, 0.12 + sway * 0.22], otherAim: [0, 0.8, 0.5], cape: 46 + bounce * 9,
  }),
})

export const FACELESS_CLIPS: readonly Clip[] = [
  breathe(FACELESS),
  {
    // Its legs are longer than the ones of a hero.
    ...STRIDES,
    pose(time) {
      const pose = STRIDES.pose(time)
      return { ...pose, hips: plus(pose.hips, 0, 0.1, 0) }
    },
  },
  {
    // One step, one straight line.
    name: 'attack',
    time: 0.8,
    pose: through(FACELESS, [
      [0, {}],
      [0.2, {
        hips: [0, 0.8, -0.12], hipsTurn: [-4, 48, 0], spine: [-4, 10, 0], chest: [-4, 12, 0], head: [4, -64, 0],
        right: [-0.1, GROUND + 0.04, 0.2, 14, 0], grip: [-0.34, 1.32, -0.04], aim: [0.14, -0.06, 0.98], other: [0.36, 1.3, -0.24], otherAim: [0.2, 0.9, 0.2], cape: -2,
      }],
      [0.32, LUNGE],
      [0.48, { ...LUNGE, cape: 18, tabard: 8 }],
      [0.8, {}],
    ]),
  },
  {
    // The hand goes before the face that is not there, and then the whole court has to look.
    name: 'cast',
    time: 1.15,
    pose: through(FACELESS, [
      [0, {}],
      [0.34, {
        hips: [0, 0.78, -0.04], hipsTurn: [5, 2, 0], spine: [5, -6, 0], chest: [6, -8, 0], head: [14, 0, 0],
        grip: [-0.1, 1.06, 0.4], aim: [0.8, 0.4, 0.3], other: [0.06, 1.42, 0.38], otherAim: [-0.9, 0.3, 0.1], cape: -4,
      }],
      [0.5, {
        hips: [0, 0.88, 0.06], hipsTurn: [-6, 10, 0], spine: [-8, 0, 0], chest: [-14, 0, 0], head: [-6, -8, 0],
        right: [-0.14, GROUND, 0.26, 0, 0], left: [0.15, GROUND + 0.03, -0.2, -20, 40],
        grip: [-0.6, 1.42, 0.1], aim: [-0.6, 0.76, 0.1], other: [0.6, 1.4, 0.14], otherAim: [0.1, 0.7, 0.7], cape: 60, tabard: 26,
      }],
      [0.76, {
        hips: [0, 0.87, 0.05], hipsTurn: [-5, 10, 0], spine: [-7, 0, 0], chest: [-12, 0, 0], head: [-4, -8, 0],
        right: [-0.14, GROUND, 0.26, 0, 0], left: [0.15, GROUND + 0.03, -0.2, -20, 40],
        grip: [-0.6, 1.36, 0.12], aim: [-0.62, 0.74, 0.12], other: [0.6, 1.34, 0.16], otherAim: [0.1, 0.7, 0.7], cape: 26, tabard: 10,
      }],
      [1.15, {}],
    ]),
  },
  stagger(FACELESS, 0.8),
  {
    // It bows one last time, touches where its face should be, and falls on it.
    name: 'death',
    time: 2.3,
    pose: through(FACELESS, [
      [0, {}],
      [0.18, {
        hips: [0, 0.84, -0.14], hipsTurn: [-14, 20, 0], spine: [-16, 0, 0], chest: [-18, 0, 0], head: [-16, 0, 10],
        grip: [-0.6, 1.3, 0.06], aim: [-0.6, 0.6, 0.3], other: [0.54, 1.3, 0.1], cape: 30, tabard: 24, squash: 0.08,
      }],
      [0.6, {
        hips: [0, 0.52, -0.04], hipsTurn: [4, 6, 0], spine: [8, 0, 0], chest: [8, 0, 0], head: [16, 0, 0],
        left: [0.14, 0.13, -0.34, -60, 6], right: [-0.12, GROUND, 0.3, 0, -4],
        grip: [-0.44, 0.7, 0.3], aim: [-0.2, -0.8, 0.5], other: [0.3, 0.8, 0.3], otherAim: [-0.4, 0.8, 0.3], cape: 8, squash: -0.08,
      }],
      [1.05, {
        hips: [0, 0.5, -0.05], hipsTurn: [0, 2, 0], spine: [2, 0, 0], chest: [0, 0, 0], head: [-14, 0, 8],
        left: [0.14, 0.13, -0.36, -60, 6], right: [-0.13, 0.13, -0.34, -60, -6],
        grip: [-0.5, 0.56, 0.16], aim: [-0.4, -0.3, 0.86], other: [0.08, 1.16, 0.26], otherAim: [-0.9, 0.3, 0.1], cape: 4,
      }],
      [1.3, {
        hips: [0, 0.49, -0.03], hipsTurn: [6, 2, 0], spine: [6, 0, 0], chest: [6, 0, 0], head: [6, 0, -8],
        left: [0.14, 0.13, -0.38, -60, 6], right: [-0.13, 0.13, -0.36, -60, -6],
        grip: [-0.52, 0.5, 0.18], aim: [-0.5, -0.16, 0.86], other: [0.1, 1.1, 0.28], otherAim: [-0.9, 0.3, 0.1], cape: 4,
      }],
      [1.66, {
        hips: [0, 0.2, 0.0], hipsTurn: [80, 4, 0], spine: [4, 0, 0], chest: [2, 0, 0], head: [-14, 24, 0],
        left: [0.16, 0.14, -0.72, -70, 10], right: [-0.14, 0.14, -0.7, -70, -10],
        grip: [-0.56, 0.12, 0.62], aim: [-0.5, 0, 0.86], other: [0.46, 0.14, 0.74], otherAim: [-0.7, 0, 0.7], cape: 16, squash: -0.06,
      }],
      [1.85, {
        hips: [0, 0.2, 0.0], hipsTurn: [84, 4, 0], spine: [2, 0, 0], chest: [2, 0, 0], head: [-10, 30, 0],
        left: [0.16, 0.14, -0.72, -70, 10], right: [-0.14, 0.14, -0.7, -70, -10],
        grip: [-0.56, 0.12, 0.62], aim: [-0.5, 0, 0.86], other: [0.46, 0.14, 0.74], otherAim: [-0.7, 0, 0.7], cape: 9,
      }],
      [2.3, {
        hips: [0, 0.2, 0.0], hipsTurn: [84, 4, 0], spine: [2, 0, 0], chest: [2, 0, 0], head: [-10, 30, 0],
        left: [0.16, 0.14, -0.72, -70, 10], right: [-0.14, 0.14, -0.7, -70, -10],
        grip: [-0.56, 0.12, 0.62], aim: [-0.5, 0, 0.86], other: [0.46, 0.14, 0.74], otherAim: [-0.7, 0, 0.7], cape: 5,
      }],
    ]),
  },
]
