import { squash, step, sum, through, type Clip, type Pose } from './creature.ts'

/**
 * How the mounts move. They all have the same bones: hips, spine, chest, two of
 * the neck, head, jaw, ears, a tail, and `saddle`, that carries who rides. The
 * back stays as still as it can, or the rider would be sick.
 */

export interface Manner {
  /** Seconds of a gallop, metres of a step and of a jump. */
  run: number
  far: number
  high: number
  /** How much the back bends: little for a horse, a lot for a wolf. */
  supple: number
  /** Turns of the tail, in degrees, that are added while it runs. */
  tail: number
  tails: number
}

const wave = (share: number, late = 0) => Math.sin((share - late) * Math.PI * 2)

const tail = (count: number, x: number, y: number): Pose =>
  Object.fromEntries(Array.from({ length: count }, (_, i) => [`tail.${i + 1}`, [x * (1 - i * 0.12), y * (1 + i * 0.15), 0]]))

/** The ears back: angry, or frightened. */
export const flat = (by: number): Pose => ({ 'ear.*': [-by, 0, 0] })

export function idle({ tails }: Manner, extra: (share: number) => Pose = () => ({})): Clip {
  const time = 3
  return {
    name: 'idle',
    time,
    isLoop: true,
    pose(at) {
      const share = at / time
      const breath = wave(share)
      const slow = wave(share, 0.14)
      // Now and then an ear hears something.
      const twitch = Math.max(0, wave(share, 0.35) - 0.9) * 10
      return sum(tail(tails, slow * 1.5, wave(share, 0.1) * 12), squash(breath * 0.015), {
        '@hips': [slow * 0.008, breath * 0.006, 0], chest: [-breath * 1.2, 0, 0], '*chest': [breath * 0.012, breath * 0.01, 0],
        'neck.1': [breath * 2.2, slow * 2, 0], 'neck.2': [slow * 2, slow * 2.5, 0], head: [-slow * 2 + 1, wave(share, 0.25) * 4, breath * 1.5], jaw: [Math.min(0, breath) * 1.5, 0, 0],
        'ear.L': [-twitch * 12, twitch * 14, 0], 'ear.R': [0, slow * 8, 0],
      }, extra(share))
    },
  }
}

/** A gallop: the hind legs push one after the other, then the front ones. */
export function run({ run: time, far, high, supple, tail: lift, tails }: Manner, extra: (share: number) => Pose = () => ({})): Clip {
  return {
    name: 'run',
    time,
    isLoop: true,
    pose(at) {
      const share = at / time
      const foot = (late: number, long: number) => step(share + late, { far: long, high, ground: 0.4, paw: 70, hock: 34 })
      // Gathered at 0.5, when all the legs are under the belly.
      const gather = wave(share, 0.02)
      const bob = wave(share, 0.3)
      return sum(tail(tails, lift + bob * 10, wave(share, 0.2) * 6), squash(bob * 0.045), {
        '@hips': [0, bob * 0.11 - 0.01, 0], hips: [gather * 6 * (0.6 + supple * 0.4), 0, wave(share, 0.1) * 1.5], spine: [-gather * 7 * supple, 0, 0], chest: [-gather * 4 - gather * 3 * supple, 0, 0],
        'neck.1': [9 + wave(share, 0.12) * 7, 0, 0], 'neck.2': [3 + wave(share, 0.18) * 5, 0, 0], head: [-9 - wave(share, 0.15) * 8, 0, 0], jaw: [3 + bob * 3, 0, 0],
        'ear.*': [-22 + bob * 8, 0, 0],
        'hind.L': foot(0, far), 'hind.R': foot(0.9, far), 'fore.L': foot(0.52, far * 1.06), 'fore.R': foot(0.4, far * 1.06),
      }, extra(share))
    },
  }
}

export function hit({ tails }: Manner, extra: Pose = {}): Clip {
  return {
    name: 'hit',
    time: 0.45,
    pose: through([
      [0, {}],
      [0.1, sum(tail(tails, -14, 12), flat(45), squash(-0.12), {
        '@hips': [-0.03, -0.05, -0.1], hips: [-3, 4, 3], chest: [-5, 6, 4], 'neck.1': [-14, 10, 0], 'neck.2': [-12, 12, 6], head: [16, 14, 12], jaw: [16, 0, 0],
      }, extra)],
      [0.24, sum(tail(tails, -4, -6), flat(28), squash(0.05), { '@hips': [0, -0.03, -0.04], 'neck.1': [6, 0, 0], head: [-3, -5, -4], jaw: [5, 0, 0] })],
      [0.45, {}],
    ]),
  }
}

/** The horse goes up on its hind legs and comes down with both hooves. */
export const rear = ({ tails }: Manner): Clip => ({
  name: 'attack',
  time: 0.95,
  pose: through([
    [0, {}],
    [0.14, sum(flat(25), { '@hips': [0, -0.09, -0.04], hips: [3, 0, 0], chest: [4, 0, 0], 'neck.1': [12, 0, 0], head: [6, 0, 0] })],
    [0.38, sum(tail(tails, -16, 0), flat(45), {
      '@hips': [0, -0.05, -0.16], hips: [-33, 0, 0], spine: [-5, 0, 0], chest: [-4, 0, 0], 'neck.1': [6, 0, 0], 'neck.2': [10, 0, 0], head: [16, 0, 0], jaw: [18, 0, 0],
      'fore.L': [0, 1.0, 0.1, -80], 'fore.R': [0, 0.78, 0.22, -55],
    })],
    [0.47, sum(tail(tails, -12, 0), flat(45), {
      '@hips': [0, -0.03, -0.1], hips: [-31, 0, 0], spine: [-5, 0, 0], chest: [-2, 0, 0], 'neck.1': [10, 0, 0], 'neck.2': [8, 0, 0], head: [10, 0, 0], jaw: [20, 0, 0],
      'fore.L': [0, 0.88, 0.42, 10], 'fore.R': [0, 0.95, 0.12, -70],
    })],
    [0.6, sum(tail(tails, 12, 0), flat(40), {
      '@hips': [0, -0.09, 0.12], hips: [7, 0, 0], chest: [5, 0, 0], 'neck.1': [22, 0, 0], 'neck.2': [8, 0, 0], head: [-14, 0, 0], jaw: [10, 0, 0],
      'fore.L': [0, 0, 0.3, 0], 'fore.R': [0, 0, 0.16, 0],
    })],
    [0.7, sum(tail(tails, 6, 0), flat(20), { '@hips': [0, -0.06, 0.07], hips: [3, 0, 0], 'neck.1': [12, 0, 0], head: [-8, 0, 0], 'fore.L': [0, 0, 0.2, 0], 'fore.R': [0, 0, 0.1, 0] })],
    [0.95, {}],
  ]),
})

/** Low, then forward with the mouth open. */
export const lunge = ({ tails }: Manner, extra: { load?: Pose; bite?: Pose } = {}): Clip => ({
  name: 'attack',
  time: 0.8,
  pose: through([
    [0, {}],
    [0.2, sum(tail(tails, 8, 0), flat(40), {
      '@hips': [0, -0.13, -0.17], hips: [-3, 0, 0], chest: [7, 0, 0], 'neck.1': [-12, 0, 0], 'neck.2': [-10, 0, 0], head: [14, 0, 0], jaw: [8, 0, 0],
    }, extra.load ?? {})],
    [0.33, sum(tail(tails, 16, 0), flat(50), {
      '@hips': [0, 0.03, 0.3], hips: [-8, 0, 0], chest: [4, 0, 0], 'neck.1': [22, 0, 0], 'neck.2': [16, 0, 0], head: [-36, 0, 10], jaw: [36, 0, 0],
      'fore.L': [0, 0.2, 0.5, 20], 'fore.R': [0, 0.12, 0.38, 10], 'hind.*': [0, 0, 0.1, -20, -12],
    }, extra.bite ?? {})],
    [0.4, sum(tail(tails, 10, 0), flat(50), {
      '@hips': [0, -0.07, 0.3], hips: [1, 0, 0], chest: [6, 0, 0], 'neck.1': [27, 0, 0], 'neck.2': [16, 0, 0], head: [-32, 0, 14], jaw: [-3, 0, 0],
      'fore.L': [0, 0, 0.5, 0], 'fore.R': [0, 0, 0.36, 0], 'hind.*': [0, 0, 0.1, -10, -6],
    })],
    [0.52, sum(tail(tails, 4, 10), flat(45), {
      '@hips': [0, -0.08, 0.23], chest: [4, 0, 0], 'neck.1': [20, 8, 0], 'neck.2': [12, 10, 0], head: [-24, 8, -18], jaw: [-3, 0, 0],
      'fore.L': [0, 0, 0.4, 0], 'fore.R': [0, 0, 0.28, 0], 'hind.*': [0, 0, 0.1, 0, 0],
    })],
    [0.8, {}],
  ]),
})

// ---- Only for the young dragon ----------------------------------------------

/** A movement that starts from another posture. */
export const over = (rest: Pose, clip: Clip): Clip => ({ ...clip, pose: (time) => sum(rest, clip.pose(time)) })

/** 1 closed on the sides, 0 wide open. */
export const folded = (by: number): Pose => ({
  'wing.1.*': [0, by * 38, by * 26], 'wing.2.*': [0, -by * 46, by * 6],
  'finger.1.*': [0, by * 84, 0], 'finger.2.*': [0, by * 58, 0], 'finger.3.*': [0, by * 30, 0],
})

/** A fire not as big as the one of Vharok. The end can be held. */
export const breath = ({ tails }: Manner): Clip => ({
  name: 'breath',
  time: 1.1,
  pose: through([
    [0, folded(1)],
    [0.34, sum(folded(0.55), tail(tails, 10, 0), { '@hips': [0, -0.02, -0.12], chest: [-8, 0, 0], '*chest': [0.07, 0.07, 0.05], 'neck.1': [-18, 0, 0], 'neck.2': [-18, 0, 0], head: [22, 0, 0], jaw: [-3, 0, 0] })],
    [0.5, sum(folded(0.3), tail(tails, 14, 0), { '@hips': [0, -0.08, 0.1], chest: [6, 0, 0], 'neck.1': [24, 0, 0], 'neck.2': [14, 0, 0], head: [-32, 0, 0], jaw: [38, 0, 0] })],
    [0.7, sum(folded(0.36), tail(tails, 11, 6), { '@hips': [0, -0.07, 0.07], chest: [6, 0, 0], 'neck.1': [22, 5, 0], 'neck.2': [13, 5, 0], head: [-29, 0, 0], jaw: [32, 0, 0] })],
    [0.9, sum(folded(0.32), tail(tails, 11, -6), { '@hips': [0, -0.07, 0.07], chest: [6, 0, 0], 'neck.1': [22, -4, 0], 'neck.2': [13, -4, 0], head: [-29, 0, 0], jaw: [34, 0, 0] })],
    [1.1, sum(folded(0.34), tail(tails, 11, 0), { '@hips': [0, -0.07, 0.07], chest: [6, 0, 0], 'neck.1': [22, 0, 0], 'neck.2': [13, 0, 0], head: [-29, 0, 0], jaw: [33, 0, 0] })],
  ]),
})

/** It jumps and beats its wings twice: a gust, or the start of a glide. */
export const beat = ({ tails }: Manner): Clip => ({
  name: 'wings',
  time: 1.2,
  pose: through([
    [0, folded(1)],
    [0.2, sum(folded(0), tail(tails, 6, 0), { '@hips': [0, -0.15, 0], 'wing.1.*': [0, -8, 38], 'wing.2.*': [0, 0, 14], 'neck.1': [8, 0, 0], head: [-6, 0, 0] })],
    [0.4, sum(folded(0), tail(tails, -10, 0), {
      '@hips': [0, 0.3, 0], hips: [-9, 0, 0], 'wing.1.*': [0, 12, -34], 'wing.2.*': [0, 0, -16], 'neck.1': [6, 0, 0], head: [4, 0, 0], jaw: [18, 0, 0],
      'fore.*': [0, 0.36, 0.04, -40], 'hind.*': [0, 0.24, -0.08, -40, -20],
    })],
    [0.6, sum(folded(0.1), tail(tails, -4, 0), {
      '@hips': [0, 0.26, 0], hips: [-6, 0, 0], 'wing.1.*': [0, -8, 36], 'wing.2.*': [0, 0, 12], 'neck.1': [6, 0, 0], jaw: [12, 0, 0],
      'fore.*': [0, 0.34, 0.06, -40], 'hind.*': [0, 0.24, -0.06, -40, -20],
    })],
    [0.78, sum(folded(0), tail(tails, -8, 0), {
      '@hips': [0, 0.22, 0], hips: [-4, 0, 0], 'wing.1.*': [0, 12, -30], 'wing.2.*': [0, 0, -14], 'neck.1': [8, 0, 0], jaw: [10, 0, 0],
      'fore.*': [0, 0.2, 0.08, -20], 'hind.*': [0, 0.14, 0, -20, -10],
    })],
    [0.94, sum(folded(0.4), tail(tails, 8, 0), { '@hips': [0, -0.11, 0.02], hips: [3, 0, 0], 'wing.1.*': [0, 0, 12], 'neck.1': [14, 0, 0], head: [-10, 0, 0] })],
    [1.2, folded(1)],
  ]),
})
