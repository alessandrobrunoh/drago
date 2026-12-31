import { squash, step, strike, sum, through, type Clip, type Pose } from './creature.ts'

/**
 * How Vharok moves: slow and heavy, with a long preparation that can be read by
 * who has to get out of the way. A positive turn around x looks down, around y to
 * its left. The left wing goes up around z and to the back around y.
 */

const wave = (time: number, period: number, late = 0) => Math.sin((time / period) * Math.PI * 2 - late)

/** The whole tail, a little more at each bone. */
const tail = (x: number, y: number): Pose =>
  Object.fromEntries([0.8, 0.9, 1, 1.1, 1.2, 1.2].map((by, i) => [`tail.${i + 1}`, [x * by, y * by, 0]]))

/** Half closed (1), or wide open (below zero). */
const closed = (by: number): Pose => ({
  'wing.1.*': [0, by * 22, by * 8], 'wing.2.*': [0, -by * 24, 0],
  'finger.1.*': [0, by * 52, 0], 'finger.2.*': [0, by * 36, 0], 'finger.3.*': [0, by * 18, 0],
})

/** Low and open: from above the wings have to be seen, not their edge. */
const REST = sum(closed(0.05), { 'wing.1.*': [0, 0, -16] })

const idle: Clip = {
  name: 'idle',
  time: 3.2,
  isLoop: true,
  pose(time) {
    const breath = wave(time, 3.2)
    const slow = wave(time, 3.2, 0.9)
    return sum(REST, squash(breath * 0.012), tail(slow * 0.8, wave(time, 3.2, 0.4) * 9), {
      '@hips': [0, breath * 0.008, 0], spine: [-breath * 0.8, 0, 0], chest: [-breath * 1.6, 0, 0],
      'neck.1': [breath * 2, slow * 1.5, 0], 'neck.2': [slow * 2, slow * 2, 0], 'neck.3': [-slow * 1.4, slow * 2, 0], head: [-slow * 2.5, wave(time, 3.2, 1.6) * 3, 0],
      jaw: [breath * 3 - 5, 0, 0], 'wing.1.*': [0, 0, breath * 3.5], 'wing.2.*': [0, 0, slow * 2], 'tip.1.*': [0, 0, slow * 2],
    })
  },
}

/** A step, with the foot high enough for its claws when they point down. */
function pace(share: number): readonly number[] {
  const [x = 0, y = 0, z = 0, paw = 0, hock = 0] = step(share, { far: 0.27, high: 0.17, ground: 0.62, paw: 32, hock: 22 })
  return [x, Math.max(y, 0.46 * Math.sin((Math.max(0, -paw) * Math.PI) / 180)), z, paw, hock]
}

const WALK = 1.2
const walk: Clip = {
  name: 'walk',
  time: WALK,
  isLoop: true,
  pose(time) {
    const share = time / WALK
    const sway = wave(time, WALK, 0.6)
    const bob = wave(time, WALK / 2, 0.8)
    return sum(REST, squash(bob * 0.025), tail(bob * 0.8, -sway * 11), {
      '@hips': [sway * 0.035, bob * 0.026 - 0.025, 0], hips: [0, -sway * 4, sway * 2.5], spine: [0, sway * 3, -sway * 2], chest: [bob * 1.2, sway * 4, -sway * 3],
      'neck.1': [6 + bob * 2, -sway * 3, 0], 'neck.2': [5 + bob * 2, -sway * 3, 0], 'neck.3': [-3 - bob * 2, -sway * 2, 0], head: [-8 - bob * 2.5, -sway * 2, sway * 2],
      jaw: [-5, 0, 0], 'wing.1.*': [0, 0, bob * 3.5], 'tip.1.*': [0, 0, bob * 4], 'tip.2.*': [0, 0, bob * 4],
      'hind.L': pace(share), 'fore.L': pace(share + 0.75), 'hind.R': pace(share + 0.5), 'fore.R': pace(share + 0.25),
    })
  },
}

/** The head goes back over the shoulders, then down on who is in front. */
const LOADED: Pose = {
  '@hips': [0, -0.04, -0.1], chest: [-9, 0, 0], 'neck.1': [-20, 0, 0], 'neck.2': [-14, 0, 0], 'neck.3': [22, 0, 0], head: [20, 0, 0], jaw: [16, 0, 0],
}
const STRIKE: Pose = {
  '@hips': [0, -0.07, 0.14], hips: [5, 0, 0], spine: [6, 0, 0], chest: [9, 0, 0], 'neck.1': [30, 0, 0], 'neck.2': [16, 0, 0], 'neck.3': [-14, 0, 0], head: [-46, 0, 0], jaw: [14, 0, 0],
}
const bite: Clip = {
  name: 'bite',
  time: 1.05,
  pose: through([
    [0, REST],
    [0.28, sum(REST, LOADED, { 'wing.1.*': [0, -8, 14], head: [0, 0, 8] }, tail(3, 5))],
    [0.38, sum(REST, STRIKE, { 'wing.1.*': [0, 14, 4], head: [0, 0, 10] }, tail(6, 0))],
    [0.44, sum(REST, STRIKE, { jaw: [-24, 0, 0], head: [4, 0, 12], 'wing.1.*': [0, 16, -4], '@hips': [0, -0.01, 0.02] }, tail(5, -3))],
    // It tears.
    [0.58, sum(REST, STRIKE, { jaw: [-24, 0, 0], head: [-10, 10, -14], 'neck.2': [-8, 6, 0], 'wing.1.*': [0, 8, 0] }, tail(2, -5))],
    [1.05, REST],
  ]),
}

/** What it does while the fire comes out: the game holds the end of this movement. */
const BLOWING: Pose = {
  '@hips': [0, -0.09, 0.06], hips: [3, 0, 0], chest: [7, 0, 0], 'neck.1': [34, 0, 0], 'neck.2': [16, 0, 0], 'neck.3': [-12, 0, 0], head: [-41, 0, 0], jaw: [30, 0, 0],
}
const breath: Clip = {
  name: 'breath',
  time: 1.6,
  pose: through([
    [0, REST],
    [0.45, sum(REST, {
      '@hips': [0, 0.02, -0.1], hips: [-4, 0, 0], chest: [-12, 0, 0], 'neck.1': [-20, 0, 0], 'neck.2': [-18, 0, 0], 'neck.3': [16, 0, 0], head: [28, 0, 0], jaw: [-8, 0, 0],
      'wing.1.*': [0, -14, 18], '*chest': [0.05, 0.05, 0.05],
    }, tail(4, 0))],
    [0.68, sum(REST, {
      '@hips': [0, 0.03, -0.13], hips: [-5, 0, 0], chest: [-14, 0, 0], 'neck.1': [-24, 0, 0], 'neck.2': [-20, 0, 0], 'neck.3': [18, 0, 0], head: [30, 0, 0], jaw: [4, 0, 0],
      'wing.1.*': [0, -18, 22], '*chest': [0.075, 0.075, 0.075],
    }, tail(5, 0))],
    [0.86, sum(REST, BLOWING, { 'wing.1.*': [0, 16, 2], jaw: [6, 0, 0], head: [0, 5, 0] }, tail(4, 4))],
    [1.1, sum(REST, BLOWING, { 'wing.1.*': [0, 10, 6], head: [0, -6, 0], 'neck.2': [0, -4, 0] }, tail(3, -4))],
    [1.35, sum(REST, BLOWING, { 'wing.1.*': [0, 11, 4], head: [0, 5, 0], 'neck.2': [0, 3, 0] }, tail(3, 3))],
    [1.6, sum(REST, BLOWING, { 'wing.1.*': [0, 10, 5] }, tail(3, 0))],
  ]),
}

const sweep: Clip = {
  name: 'tail',
  time: 1.5,
  pose: through([
    [0, REST],
    // The tail gathers on one side, and the eyes look over the shoulder.
    [0.5, sum(REST, closed(0.35), tail(4, -21), {
      '@hips': [0.05, -0.07, 0], hips: [0, -16, 5], spine: [0, -8, 0], chest: [0, -6, -4], 'neck.1': [0, 14, 0], 'neck.2': [0, 22, 0], 'neck.3': [0, 22, 0], head: [8, 18, 0], jaw: [6, 0, 0],
    })],
    [0.66, sum(REST, closed(0.35), tail(1, -25), {
      '@hips': [0.06, -0.09, 0], hips: [0, -19, 6], spine: [0, -9, 0], chest: [0, -6, -4], 'neck.1': [0, 14, 0], 'neck.2': [0, 22, 0], 'neck.3': [0, 22, 0], head: [8, 18, 0], jaw: [6, 0, 0],
    })],
    [0.84, sum(REST, closed(-0.2), tail(1, 12), {
      '@hips': [-0.03, -0.08, 0.04], hips: [0, 14, -5], spine: [0, 8, 0], chest: [0, 6, 4], 'neck.1': [6, -8, 0], 'neck.2': [0, -10, 0], 'neck.3': [0, -10, 0], head: [-4, -8, 0], jaw: [14, 0, 0],
    })],
    [0.98, sum(REST, closed(-0.1), tail(2, 28), {
      '@hips': [-0.06, -0.07, 0.03], hips: [0, 20, -6], spine: [0, 9, 0], chest: [0, 6, 4], 'neck.1': [6, -12, 0], 'neck.2': [0, -14, 0], 'neck.3': [0, -14, 0], head: [-4, -10, 0], jaw: [10, 0, 0],
    })],
    [1.5, REST],
  ]),
}

const stomp: Clip = {
  name: 'stomp',
  time: 1.4,
  pose: through([
    [0, REST],
    [0.2, sum(REST, { '@hips': [0, -0.1, -0.04], hips: [4, 0, 0], chest: [4, 0, 0], 'neck.1': [10, 0, 0], head: [-10, 0, 0] })],
    // On its hind legs, with the tail bent on the ground behind them.
    [0.58, sum(REST, closed(-0.2), tail(13, 0), {
      '@hips': [0, 0.03, -0.12], hips: [-30, 0, 0], spine: [-9, 0, 0], chest: [-7, 0, 0], 'neck.1': [8, 0, 0], 'neck.2': [10, 0, 0], 'neck.3': [14, 0, 0], head: [22, 0, 0], jaw: [14, 0, 0],
      'wing.1.*': [0, -14, 24], 'fore.L': [0.06, 0.85, 0.12, -30], 'fore.R': [-0.06, 0.72, 0.2, -40],
    })],
    [0.7, sum(REST, closed(-0.2), tail(13, 0), {
      '@hips': [0, 0.03, -0.11], hips: [-31, 0, 0], spine: [-10, 0, 0], chest: [-8, 0, 0], 'neck.1': [8, 0, 0], 'neck.2': [10, 0, 0], 'neck.3': [14, 0, 0], head: [22, 0, 0], jaw: [18, 0, 0],
      'wing.1.*': [0, -16, 26], 'fore.L': [0.06, 0.92, 0.16, -20], 'fore.R': [-0.06, 0.8, 0.24, -30],
    })],
    [0.84, sum(REST, tail(7, 0), {
      '@hips': [0, -0.1, 0.05], hips: [7, 0, 0], spine: [5, 0, 0], chest: [5, 0, 0], 'neck.1': [20, 0, 0], 'neck.2': [10, 0, 0], 'neck.3': [-8, 0, 0], head: [-24, 0, 0], jaw: [24, 0, 0],
      'wing.1.*': [0, 12, -30], 'tip.1.*': [0, 0, 18], 'tip.2.*': [0, 0, 18], 'fore.*': [0.06, 0, 0.06],
    })],
    [1.0, sum(REST, tail(4, 0), {
      '@hips': [0, -0.13, 0.04], hips: [6, 0, 0], spine: [4, 0, 0], chest: [5, 0, 0], 'neck.1': [22, 0, 0], 'neck.2': [12, 0, 0], 'neck.3': [-8, 0, 0], head: [-26, 0, 0], jaw: [16, 0, 0],
      'wing.1.*': [0, 14, -18], 'fore.*': [0.06, 0, 0.06],
    })],
    [1.4, REST],
  ]),
}

const UP: Pose = {
  '@hips': [0, -0.07, -0.05], hips: [-3, 0, 0], chest: [-6, 0, 0], 'neck.1': [-6, 0, 0], 'neck.3': [8, 0, 0], head: [8, 0, 0],
  'wing.1.*': [0, -8, 40], 'wing.2.*': [0, 0, 14], 'finger.1.*': [0, 0, 6], 'finger.2.*': [0, 0, 6],
}
const DOWN: Pose = {
  '@hips': [0, 0.03, 0], hips: [-6, 0, 0], chest: [-8, 0, 0], 'neck.1': [12, 0, 0], 'neck.2': [6, 0, 0], head: [-10, 0, 0], jaw: [22, 0, 0],
  'wing.1.*': [0, -20, -42], 'wing.2.*': [0, 0, -9], 'finger.1.*': [0, 0, -5], 'finger.2.*': [0, 0, -5], 'finger.3.*': [0, 0, -4],
}
const beat: Clip = {
  name: 'wings',
  time: 1.7,
  pose: through([
    [0, REST],
    [0.4, sum(closed(-0.15), UP, tail(3, 0))],
    [0.6, sum(closed(-0.3), DOWN, tail(7, 0))],
    [0.9, sum(closed(0.1), UP, tail(2, 0))],
    [1.1, sum(closed(-0.3), DOWN, tail(7, 0))],
    [1.7, REST],
  ]),
}

const hurt: Clip = {
  name: 'hurt',
  time: 0.6,
  pose: through([
    [0, REST],
    [0.12, sum(REST, closed(0.3), tail(6, 8), {
      '@hips': [0.03, -0.05, -0.09], hips: [-3, -4, -4], chest: [-6, -5, -4], 'neck.1': [-14, -10, 0], 'neck.2': [-8, -12, 0], 'neck.3': [14, -8, 0], head: [16, -10, -14], jaw: [22, 0, 0], 'wing.1.*': [0, 0, 16],
    })],
    [0.3, sum(REST, tail(2, 3), { '@hips': [0.01, -0.03, -0.03], chest: [3, 0, 0], 'neck.1': [8, 3, 0], 'neck.2': [4, 4, 0], head: [-6, 4, 5], jaw: [4, 0, 0] })],
    [0.6, REST],
  ]),
}

/** The tail flat on the ground, when the belly is there. */
const FLAT: Pose = Object.fromEntries([12, 18, -11, -13, -17, -14].map((x, i) => [`tail.${i + 1}`, [x, 0, 0]]))

/** On its belly, with the neck along the ground. The last posture is the one that stays. */
const FALLEN: Pose = sum(FLAT, tail(0, 7), {
  '@hips': [0.02, -0.545, -0.02], hips: [2, 0, 5], spine: [2, 0, 0], chest: [3, 2, 3],
  'neck.1': [50, 10, 0], 'neck.2': [6, 16, 0], 'neck.3': [-22, 14, 6], head: [-42, 12, 16], jaw: [-12, 0, 0],
  'fore.L': [0.2, 0, 0.2, 0], 'fore.R': [-0.24, 0, 0.06, 0], 'hind.L': [0.2, 0, 0.06, 0, 0], 'hind.R': [-0.18, 0, -0.1, 0, 0],
  'wing.1.L': [0, 26, -31], 'wing.2.L': [0, -10, -6], 'wing.1.R': [0, -14, 29], 'wing.2.R': [0, 8, 6],
  // The ends of the wings lie on the ground too.
  'tip.1.*': [0, 0, 14], 'tip.2.*': [0, 0, 16], 'tip.3.*': [0, 0, 12],
})
const death: Clip = {
  name: 'death',
  time: 2.6,
  pose: through([
    [0, REST],
    // A last roar to the sky.
    [0.45, sum(REST, closed(-0.2), tail(5, 4), {
      '@hips': [0, 0, -0.1], hips: [-6, 0, 0], chest: [-13, 0, 0], 'neck.1': [-24, 0, 0], 'neck.2': [-22, 0, 0], 'neck.3': [-12, 0, 0], head: [-14, 0, 0], jaw: [30, 0, 0], 'wing.1.*': [0, -12, 26],
    })],
    [0.85, sum(REST, tail(5, -4), {
      '@hips': [0, -0.03, -0.09], hips: [-5, 0, 2], chest: [-12, 0, 0], 'neck.1': [-22, 5, 0], 'neck.2': [-20, 5, 0], 'neck.3': [-10, 5, 0], head: [-12, 8, 0], jaw: [26, 0, 0], 'wing.1.*': [0, -8, 20],
    })],
    // The fore legs go first.
    [1.3, sum(tail(4, 3), {
      '@hips': [0.02, -0.26, 0.0], hips: [16, 0, 4], spine: [3, 0, 0], chest: [4, 2, 3], 'neck.1': [10, 6, 0], 'neck.2': [4, 8, 0], 'neck.3': [0, 6, 4], head: [6, 8, 8], jaw: [14, 0, 0],
      'wing.1.*': [0, 14, 6], 'fore.L': [0.14, 0, 0.14, 0], 'fore.R': [-0.16, 0, 0.04, 0], 'hind.*': [0.05, 0, 0],
    })],
    [1.7, sum(FALLEN, { '@hips': [0, 0.02, 0], 'neck.1': [-22, 0, 0], 'neck.2': [-8, 0, 0], head: [16, 0, 0], jaw: [10, 0, 0], 'wing.1.*': [0, 0, 26] })],
    [1.98, sum(FALLEN, { 'neck.1': [2, 0, 0], 'wing.1.*': [0, 0, 4] })],
    [2.12, sum(FALLEN, { 'neck.1': [-3, 0, 0], jaw: [6, 0, 0], 'wing.1.*': [0, 0, 3] })],
    [2.6, FALLEN],
  ]),
}

/** It weighs as a house: it bends less than the small ones. */
const HEAVY = { more: 1.15, soft: 0.075 }

export const DRAGON_CLIPS: readonly Clip[] = [
  idle, walk, strike(bite, [0.44], HEAVY), strike(breath, [0.86], HEAVY), strike(sweep, [0.84], HEAVY), strike(stomp, [0.84], HEAVY), strike(beat, [0.6, 1.1], HEAVY), hurt, death,
]
