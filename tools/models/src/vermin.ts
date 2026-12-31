import { MathUtils } from 'three'
import { bloat as bloatShape } from '../sculptures/bloat.js'
import { grub as grubShape } from '../sculptures/grub.js'
import { leech as leechShape } from '../sculptures/leech.js'
import { Creature, squash, strike, sum, through, type Clip, type Pose, type Rest } from './creature.ts'
import { held, nearest, shared, sideOf } from './tissue.ts'

const { smoothstep } = MathUtils

/** What lives inside the dead dragon: a bag of bile, a larva of embers, a leech. */

const wave = (share: number, late = 0) => Math.sin((share - late) * Math.PI * 2)

// ---- The bag of bile ----------------------------------------------------------

const BLOAT: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['hips', 'root', [0, 0.4, 0]],
  ['bag', 'hips', [0, 0.42, 0], [0, 0.8, 0]],
  ['top', 'bag', [0, 0.82, 0], [0, 1.2, 0]],
  ['mouth', 'bag', [0, 0.6, 0.42], [0, 0.6, 0.6]],
  ['fore.1.L', 'hips', [0.27, 0.4, 0.22]],
  ['fore.2.L', 'fore.1.L', [0.45, 0.3, 0.36]],
  ['fore.3.L', 'fore.2.L', [0.44, 0.08, 0.36], [0.46, 0.05, 0.48]],
  ['hind.1.L', 'hips', [0.27, 0.4, -0.22]],
  ['hind.2.L', 'hind.1.L', [0.45, 0.3, -0.34]],
  ['hind.3.L', 'hind.2.L', [0.44, 0.08, -0.36], [0.46, 0.05, -0.24]],
]

/** The bag is full: `by` more in all its sizes. */
const full = (by: number): Pose => ({ '*bag': [by, by * 0.8, by] })

const waddle: Clip = {
  name: 'run', time: 0.8, isLoop: true,
  pose(time) {
    const share = time / 0.8
    const foot = (late: number, side: number): readonly number[] => {
      const at = (((share - late) % 1) + 1) % 1
      return at < 0.55 ? [0, 0, 0.15 - (0.3 * at) / 0.55] : [side * 0.04, 0.16 * Math.sin(((at - 0.55) / 0.45) * Math.PI), -0.15 + (0.3 * (at - 0.55)) / 0.45, 20]
    }
    return {
      'fore.L': foot(0, 1), 'hind.R': foot(0.08, -1), 'fore.R': foot(0.5, -1), 'hind.L': foot(0.58, 1),
      // All that liquid arrives later than the feet.
      '@hips': [wave(share, 0.1) * 0.05, Math.abs(wave(share, 0.05)) * 0.06, 0], hips: [6, 0, wave(share, 0.1) * -9],
      top: [wave(share * 2) * 5, 0, wave(share, 0.3) * 16], '*bag': [wave(share * 2) * 0.05, wave(share * 2) * -0.07, wave(share * 2) * 0.05],
    }
  },
}

const BLOAT_CLIPS: readonly Clip[] = [
  {
    name: 'idle', time: 2, isLoop: true,
    pose: (time) => ({ ...full(wave(time / 2) * 0.05 + 0.02), top: [wave(time / 2, 0.2) * 4, 0, wave(time / 2, 0.45) * 5], '@hips': [0, wave(time / 2, 0.1) * 0.015, 0], '*mouth': [wave(time / 1) * 0.08, wave(time / 1) * 0.08, 0] }),
  },
  waddle,
  strike({
    // It throws all of its belly forward.
    name: 'attack', time: 0.95,
    pose: through([
      [0, {}],
      [0.26, { '@hips': [0, 0.05, -0.2], hips: [-24, 0, 0], top: [-14, 0, 0], ...full(0.06) }],
      [0.42, { '@hips': [0, 0.02, 0.36], hips: [17, 0, 0], top: [24, 0, 0], ...full(0.1), 'fore.*': [0.06, 0, 0.1] }],
      [0.56, { '@hips': [0, -0.04, 0.3], hips: [12, 0, 0], top: [-8, 0, 0], 'fore.*': [0.06, 0, 0.1] }],
      [0.95, {}],
    ]),
  }, [0.42]),
  strike({
    // It fills up, and spits.
    name: 'cast', time: 1.05,
    pose: through([
      [0, {}],
      [0.36, { '@hips': [0, 0.06, -0.12], hips: [-20, 0, 0], ...full(0.26), '*mouth': [-0.4, -0.4, 0], '@mouth': [0, 0, -0.06] }],
      [0.52, { '@hips': [0, -0.04, 0.16], hips: [16, 0, 0], ...full(-0.16), '*mouth': [0.5, 0.5, 0.7], '@mouth': [0, 0.04, 0.14], top: [16, 0, 0] }],
      [0.66, { '@hips': [0, -0.04, 0.1], hips: [10, 0, 0], ...full(-0.1), '*mouth': [0.4, 0.4, 0.3], '@mouth': [0, 0.03, 0.06] }],
      [1.05, {}],
    ]),
  }, [0.52]),
  {
    name: 'hit', time: 0.42,
    pose: through([[0, {}], [0.08, { '@hips': [0, -0.05, -0.14], hips: [-20, 8, 6], top: [-26, 0, 0], '*bag': [0.16, -0.16, 0.1] }], [0.22, { '@hips': [0, 0.02, -0.06], hips: [8, 0, -3], top: [16, 0, 0], '*bag': [-0.08, 0.12, -0.08] }], [0.42, {}]]),
  },
  {
    // As large as it can be, then nothing is left but the skin.
    name: 'death', time: 0.9,
    pose: through([
      [0, {}],
      [0.1, { ...full(-0.08), '@hips': [0, -0.04, 0] }],
      [0.36, { ...full(0.5), '@hips': [0, 0.12, 0], '*top': [0.1, 0.1, 0.1], '*mouth': [-0.4, -0.4, 0], 'fore.*': [0.04, 0.02, 0.04], 'hind.*': [0.04, 0.02, -0.04] }],
      [0.42, { '*bag': [0.5, -0.45, 0.5], '@hips': [0, -0.1, 0], 'fore.*': [0.22, 0.1, 0.18], 'hind.*': [0.22, 0.1, -0.18] }],
      [0.54, { '*bag': [0.34, -0.8, 0.34], '@hips': [0, -0.27, 0], '@bag': [0, -0.05, 0], 'fore.*': [0.24, 0, 0.18, 30], 'hind.*': [0.24, 0, -0.18, -30] }],
      [0.9, { '*bag': [0.3, -0.84, 0.3], '@hips': [0, -0.27, 0], '@bag': [0, -0.05, 0], 'fore.*': [0.24, 0, 0.18, 30], 'hind.*': [0.24, 0, -0.18, -30] }],
    ]),
  },
]

const bloatRig = new Creature({
  rests: BLOAT, clips: BLOAT_CLIPS, late: { top: 0.05 },
  legs: Object.fromEntries(['fore', 'hind'].flatMap((leg) => ['L', 'R'].map((side) => [`${leg}.${side}`, [1, 2, 3].map((n) => `${leg}.${n}.${side}`)]))),
})
const bloatLegs = Object.fromEntries(['fore', 'hind'].flatMap((leg) => ['L', 'R'].map((side) =>
  [`${leg}.${side}`, nearest(bloatRig, ['hips', ...[1, 2, 3].map((n) => `${leg}.${n}.${side}`)])])))

export const bloat = held(bloatShape, {
  rig: bloatRig, triangles: 6000, kinds: { hide: 'skin', legs: 'skin', cords: 'skin', glowEyes: 'glow' },
  hold(part, at) {
    const leg = `${at.z > 0 ? 'fore' : 'hind'}.${sideOf(at)}`
    if (part === 'claws') return { [leg.replace('.', '.3.')]: 1 }
    if (part === 'legs') return bloatLegs[leg]!(at)
    // The trunk goes out by itself, all the rest is the bag.
    const spout = smoothstep(at.z, 0.4, 0.52) * smoothstep(0.27 - Math.hypot(at.x, at.y - 0.6), 0, 0.09)
    const { bag, top } = shared('bag', 'top', (at.y - 0.7) / 0.4)
    return { mouth: spout, bag: bag! * (1 - spout), top: top! * (1 - spout) }
  },
})

// ---- The larva ----------------------------------------------------------------

const GRUB: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['mid', 'root', [0, 0.26, 0.02], [0, 0.26, 0.12]],
  ['front.1', 'mid', [0, 0.26, 0.13]],
  ['front.2', 'front.1', [0, 0.27, 0.35]],
  ['head', 'front.2', [0, 0.29, 0.54], [0, 0.29, 0.84]],
  ['jaw.L', 'head', [0.12, 0.23, 0.76], [0.08, 0.2, 1.06]],
  ['back.1', 'mid', [0, 0.26, -0.09]],
  ['back.2', 'back.1', [0, 0.24, -0.31]],
  ['back.3', 'back.2', [0, 0.2, -0.52], [0, 0.17, -0.78]],
]

/** The back goes up in the middle, or down if `by` is negative. */
const arch = (by: number): Pose => ({
  '@mid': [0, by * 0.0045, 0], 'front.1': [by * 0.5, 0, 0], 'front.2': [by * 0.6, 0, 0], head: [-by * 0.9, 0, 0],
  'back.1': [-by * 0.5, 0, 0], 'back.2': [-by * 0.6, 0, 0], 'back.3': [by * 0.8, 0, 0],
})
const jaws = (by: number): Pose => ({ 'jaw.*': [0, by, 0] })
/** The front of the body stands up. */
const rear = (by: number): Pose => ({ 'front.1': [-by * 0.4, 0, 0], 'front.2': [-by * 0.4, 0, 0], head: [by * 0.5, 0, 0] })

const GRUB_CLIPS: readonly Clip[] = [
  {
    name: 'idle', time: 1.6, isLoop: true,
    pose: (time) => {
      const share = time / 1.6
      return sum(arch(6 + wave(share) * 7), jaws(8 + wave(share * 2) * 12), { 'front.1': [0, wave(share, 0.1) * 6, 0], head: [0, wave(share, 0.3) * 12, 0], 'back.3': [-6, wave(share, 0.4) * -14, 0] })
    },
  },
  {
    // It closes and opens like a spring, and nearly flies.
    name: 'run', time: 0.44, isLoop: true,
    pose: (time) => {
      const share = time / 0.44
      const fold = wave(share)
      return sum(arch(16 + fold * 34), jaws(12 + wave(share, 0.2) * 10), squash(wave(share, 0.55) * 0.05), {
        '@mid': [0, 0.02 + Math.max(0, wave(share, 0.5)) * 0.1, 0], '*root': [0, 0, -fold * 0.14], mid: [wave(share, 0.4) * 9, 0, 0], 'back.3': [wave(share, 0.3) * 16, 0, 0],
      })
    },
  },
  strike({
    name: 'attack', time: 0.8,
    pose: through([
      [0, {}],
      [0.22, sum(rear(56), jaws(46), { '@mid': [0, 0, -0.16], 'back.1': [-6, 0, 0] })],
      [0.36, sum(rear(-10), jaws(-14), { '@mid': [0, 0.05, 0.36], mid: [6, 0, 0], '*root': [0, 0, 0.16] })],
      [0.5, sum(rear(-6), jaws(-10), { '@mid': [0, 0.01, 0.26] })],
      [0.8, {}],
    ]),
  }, [0.36]),
  strike({
    // Folded as a spring, then all of it goes: the leap itself is made by the game.
    name: 'cast', time: 0.95,
    pose: through([
      [0, {}],
      [0.4, sum(arch(62), jaws(40), { '@mid': [0, 0.03, -0.24], '*root': [0.05, 0, -0.18] })],
      [0.55, sum(arch(-20), jaws(50), { '@mid': [0, 0.42, 0.24], mid: [-16, 0, 0], '*root': [-0.06, 0, 0.26], 'back.3': [-14, 0, 0] })],
      [0.72, sum(arch(12), jaws(-10), { '@mid': [0, 0.05, 0.16], mid: [8, 0, 0] })],
      [0.95, {}],
    ]),
  }, [0.55]),
  {
    name: 'hit', time: 0.4,
    pose: through([[0, {}], [0.08, sum(arch(44), jaws(40), { '@mid': [0, 0.08, -0.16], mid: [-14, 14, 14] })], [0.2, sum(arch(-14), { '@mid': [0, 0, -0.08], mid: [4, 4, -6] })], [0.4, {}]]),
  },
  {
    // On its back, and it closes like a dead leaf.
    name: 'death', time: 0.9,
    pose: through([
      [0, {}],
      [0.16, sum(arch(-34), jaws(50), { '@mid': [0, 0.42, -0.08], mid: [0, 10, 70] })],
      // Turned over, so that what bends down goes up.
      [0.36, sum(arch(8), jaws(40), { '@mid': [0.03, -0.03, -0.06], mid: [0, 16, 172] })],
      [0.5, sum(arch(66), jaws(20), { '@mid': [0.03, -0.24, -0.06], mid: [0, 16, 184] })],
      [0.66, sum(arch(44), jaws(4), { '@mid': [0.03, -0.18, -0.06], mid: [0, 18, 176] })],
      [0.9, sum(arch(52), { '@mid': [0.03, -0.215, -0.06], mid: [0, 18, 176] })],
    ]),
  },
]

const grubRig = new Creature({ rests: GRUB, clips: GRUB_CLIPS, late: { 'back.2': 0.03, 'back.3': 0.06 } })
const grubBack = nearest(grubRig, ['back.3', 'back.2', 'back.1', 'mid', 'front.1', 'front.2', 'head'], 4)

export const grub = held(grubShape, {
  rig: grubRig, triangles: 3200, kinds: { body: 'skin', shell: 'stone', head: 'stone', jaws: 'metal' },
  hold(part, at) {
    if (part === 'jaws') return { [`jaw.${sideOf(at)}`]: 1 }
    return part === 'head' || at.z > 0.7 ? { head: 1 } : grubBack(at)
  },
})

// ---- The leech ----------------------------------------------------------------

const LEECH: readonly Rest[] = [
  ['root', null, [0, 0, 0]],
  ['base', 'root', [0, 0.16, -0.08]],
  ['tail.1', 'base', [0, 0.13, -0.3]],
  ['tail.2', 'tail.1', [0, 0.09, -0.6], [0, 0.05, -0.92]],
  ['neck.1', 'base', [0, 0.34, -0.12]],
  ['neck.2', 'neck.1', [0, 0.66, -0.12]],
  ['neck.3', 'neck.2', [0, 0.94, -0.02]],
  ['head', 'neck.3', [0, 1.14, 0.14], [0, 1.24, 0.42]],
  ['tongue.1', 'head', [0, 1.14, 0.14]],
  ['tongue.2', 'tongue.1', [0, 1.2, 0.3], [0, 1.23, 0.4]],
]

/** Bends the neck: positive goes down and to the front. `level` keeps the mouth where it looks. */
const bow = (by: number, level = 1): Pose => ({
  'neck.1': [by * 0.4, 0, 0], 'neck.2': [by * 0.4, 0, 0], 'neck.3': [by * 0.3, 0, 0], head: [-by * level, 0, 0],
})
/** The tongue out of the mouth, for so many metres. */
const lick = (by: number): Pose => ({ '@tongue.2': [0, by * 0.33, by * 0.94] })
/** A gulp that goes down the neck: 0 is in the mouth, 3 in the belly. */
const gulp = (at: number, by = 0.26): Pose => Object.fromEntries(['neck.3', 'neck.2', 'neck.1', 'base'].map((bone, i) => {
  const near = Math.max(0, 1 - Math.abs(at - i)) * by
  return [`*${bone}`, [near, -near * 0.15, near]]
}))

/** On its side, with the tongue out. */
const LIMP: Pose = { base: [0, -30, -84], '@base': [0, 0.04, 0], 'neck.1': [6, 0, -4], 'neck.2': [10, 0, 0], 'neck.3': [4, 0, 0], head: [-4, 0, 10], 'tail.1': [0, 0, 0], 'tail.2': [20, 0, 0], ...lick(0.4) }
const DRINKING =sum(bow(62, 1.05), lick(0.5), { '@base': [0, 0, 0.12] })

const LEECH_CLIPS: readonly Clip[] = [
  {
    name: 'idle', time: 2, isLoop: true,
    pose: (time) => {
      const share = time / 2
      return sum(bow(wave(share) * 9), { 'neck.1': [0, 0, wave(share, 0.1) * 5], 'neck.2': [0, 0, wave(share, 0.2) * 7], head: [0, wave(share, 0.35) * 14, 0], 'tail.1': [0, wave(share, 0.2) * 12, 0], 'tail.2': [0, wave(share, 0.35) * 20, 0], '*head': [wave(share * 2) * 0.05, 0, 0] })
    },
  },
  {
    // The neck throws itself forward, the tail comes after.
    name: 'run', time: 0.7, isLoop: true,
    pose: (time) => {
      const share = time / 0.7
      return sum(bow(26 + wave(share) * 26, 0.9), {
        '@base': [0, Math.max(0, wave(share, 0.3)) * 0.05, wave(share, 0.25) * 0.09], '*root': [0, wave(share, 0.4) * 0.05, wave(share, 0.2) * 0.06],
        'neck.1': [0, 0, wave(share, 0.1) * 7], 'tail.1': [0, wave(share, 0.3) * 26, 0], 'tail.2': [0, wave(share, 0.5) * 38, 0],
      })
    },
  },
  strike({
    name: 'attack', time: 0.95,
    pose: through([
      [0, {}],
      [0.27, sum(bow(-34, 1.1), { '*head': [0.12, 0.12, 0], '@base': [0, 0, -0.08], 'tail.1': [6, 0, 0] })],
      [0.4, sum(bow(44, 1.15), lick(1.25), { '*head': [0.14, 0.14, 0], '@base': [0, 0, 0.1] })],
      [0.5, sum(bow(40, 1.12), lick(1.1), { '@base': [0, 0, 0.08] })],
      [0.68, sum(bow(8), lick(0.02), gulp(0.4))],
      [0.95, {}],
    ]),
  }, [0.4], { more: 1.15 }),
  {
    // It does not come back from this one: it stays there and drinks, as long as it is let.
    name: 'cast', time: 1.3,
    pose: (time) => sum(
      through([[0, {}], [0.24, sum(bow(-30, 1.1), { '*head': [0.14, 0.14, 0] })], [0.38, sum(DRINKING, squash(-0.06))], [0.5, DRINKING], [1.3, DRINKING]])(time),
      time > 0.45 ? gulp(((time - 0.45) / 0.85) * 5 - 1, 0.3) : {},
    ),
  },
  {
    name: 'hit', time: 0.42,
    pose: through([[0, {}], [0.08, sum(bow(-46, 0.4), { 'neck.2': [0, 0, 14], '*head': [0.16, 0.16, 0], '@base': [0, 0, -0.08] })], [0.22, sum(bow(22, 0.8), { 'neck.2': [0, 0, -6] })], [0.42, {}]]),
  },
  {
    // An empty sock.
    name: 'death', time: 0.95,
    pose: through([
      [0, {}],
      [0.16, sum(bow(-40, 0.2), squash(0.14), { '*head': [0.2, 0.2, 0] })],
      [0.34, { base: [0, -10, -34], 'neck.1': [0, 0, -14], 'neck.2': [0, 0, -10], head: [-10, 0, 20], ...lick(0.1) }],
      [0.52, { ...LIMP, '*root': [0.1, -0.24, 0.1] }],
      [0.64, { ...LIMP, 'neck.2': [0, 0, 12], 'neck.3': [0, 0, 14], '*root': [0, 0, 0] }],
      [0.95, { ...LIMP, '*root': [0.06, -0.2, 0.06] }],
    ]),
  },
]

const leechRig = new Creature({ rests: LEECH, clips: LEECH_CLIPS, late: { 'neck.2': 0.02, 'neck.3': 0.04, 'tail.1': 0.03, 'tail.2': 0.07 } })
const leechBody = nearest(leechRig, ['tail.2', 'tail.1', 'base', 'neck.1', 'neck.2', 'neck.3', 'head'], 4)

export const leech = held(leechShape, {
  rig: leechRig, triangles: 6000, kinds: { body: 'skin', eyes: 'metal', gills: 'skin', tongue: 'skin' },
  hold(part, at) {
    if (part === 'teeth' || part === 'eyes') return { head: 1 }
    if (part === 'tongue') return shared('tongue.1', 'tongue.2', (at.z - 0.13) / 0.16)
    // The mouth is one piece: how far a point is along the way where it looks.
    const front = part === 'body' ? smoothstep((at.y - 1.14) * 0.42 + (at.z - 0.14) * 0.91, -0.06, 0.1) : 0
    const all = leechBody(at)
    const sum = Object.values(all).reduce((a, b) => a + b, 0)
    return { ...Object.fromEntries(Object.entries(all).map(([bone, pull]) => [bone, (pull / sum) * (1 - front)])), head: (all.head! / sum) * (1 - front) + front }
  },
})

