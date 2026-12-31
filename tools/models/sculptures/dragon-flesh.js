/**
 * The flesh of Vharok: bones and muscles melted into one skin, sculpted around its
 * skeleton at rest, and which bones each point of it follows. Both sides are the same, so
 * the fields only know the left one.
 */
import { add, clamp, egg, melt, mix, place, seg, smooth, sub, within, size } from '../sculpt.js'
import { BONES, WING } from './dragon-pose.js'

/** A spindle that swells between two tendons. */
const muscle = (a, b, r, thin = 1) => {
  const line = sub(b, a)
  const upright = Math.abs(line[1]) > 0.9 * size(line)
  return within(place(mix(a, b, 0.5), line, upright ? [0, 0, 1] : [0, 1, 0]), egg([0, 0, 0], [r * thin, r, size(line) * 0.56]))
}

const CELL = 0.1
/**
 * Parts melted one after the other, `[field, how much]`. Far from the ball that holds them
 * only the ball is measured, and in each cell of the space only the parts that count there.
 */
const flesh = (parts, middle, reach) => {
  const cells = new Map()
  // The next question is nearly always about the same cell.
  let [last, near] = [-1, parts]
  return (x, y, z) => {
    const px = x - middle[0]
    const py = y - middle[1]
    const pz = z - middle[2]
    const far = Math.sqrt(px * px + py * py + pz * pz) - reach
    if (far > 0.12) return far
    const i = Math.floor(x / CELL)
    const j = Math.floor(y / CELL)
    const k = Math.floor(z / CELL)
    const key = (i + 64) * 16384 + (j + 64) * 128 + k + 64
    if (key !== last) {
      last = key
      near = cells.get(key)
      if (!near) {
        const all = parts.map(([part]) => part((i + 0.5) * CELL, (j + 0.5) * CELL, (k + 0.5) * CELL))
        const least = Math.min(...all) + CELL * 1.74 + 0.1
        cells.set(key, near = parts.filter((_, n) => all[n] < least))
      }
    }
    let d = 9
    for (const part of near) d = melt(d, part[0](x, y, z), part[1])
    return d
  }
}

// ---------------------------------------------------------------- body

const torso = flesh([
  [egg([0, 0.88, 0.12], [0.31, 0.32, 0.46]), 0.1],
  [egg([0, 0.8, 0.42], [0.25, 0.26, 0.25]), 0.1],
  [egg([0, 1.07, 0.2], [0.23, 0.17, 0.35]), 0.12],
  [egg([0, 0.87, -0.2], [0.235, 0.25, 0.36]), 0.1],
  [egg([0, 0.89, -0.42], [0.245, 0.24, 0.28]), 0.1],
  // The keel of the chest, and the shoulder blades.
  [egg([0, 0.74, 0.5], [0.23, 0.18, 0.17]), 0.08],
  [egg([0.2, 1.03, 0.24], [0.11, 0.17, 0.19]), 0.06],
], [0, 0.9, 0], 0.8)

const neck = flesh([
  [seg([0, 0.98, 0.32], [0, 1.2, 0.64], 0.27, 0.2), 0.08],
  [seg([0, 1.2, 0.64], [0, 1.37, 0.79], 0.2, 0.165), 0.08],
  [seg([0, 1.37, 0.79], [0, 1.53, 0.94], 0.165, 0.15), 0.08],
  // Its cords.
  [muscle([0.19, 0.95, 0.42], [0.115, 1.45, 0.86], 0.085), 0.04],
], [0, 1.2, 0.64], 0.62)

const TAIL = [[0.84, -0.5, 0.215], [0.66, -0.88, 0.17], [0.45, -1.15, 0.135], [0.3, -1.44, 0.105], [0.24, -1.73, 0.078], [0.29, -2.02, 0.052], [0.5, -2.36, 0.012]]
const tail = flesh(TAIL.slice(1).map(([y, z, r], i) => [seg([0, TAIL[i][0], TAIL[i][1]], [0, y, z], TAIL[i][2], r), 0.06]), [0, 0.55, -1.4], 1.05)

/** What the back plates lie on: neither head nor limbs. */
export const trunk = (x, y, z) => {
  let d = z > -0.95 ? torso(Math.abs(x), y, z) : 9
  if (z > 0) d = melt(d, neck(Math.abs(x), y, z), 0.12)
  if (z < -0.2) d = melt(d, tail(x, y, z), 0.1)
  // The ribs show under the plates.
  if (Math.abs(d) < 0.15 && z < 0.34 && z > -0.3) {
    d -= 0.009 * smooth(-0.3, -0.05, z) * smooth(0.34, 0.12, z) * smooth(1.02, 0.88, y) * Math.sin((z + (0.9 - y) * 0.35) * 62)
  }
  return d
}

// ---------------------------------------------------------------- legs

/** `toes` are the turn and the length of each, from the inside out. */
export const FORE = { root: BONES['fore.1.L'][0], knee: BONES['fore.2.L'][0], ankle: BONES['fore.3.L'][0], palm: [0.325, 0.085, 0.36], yaw: 0.12, toes: [[-0.62, 0.9], [-0.2, 1.08], [0.24, 1.06], [0.74, 0.88]], reach: 1.05 }
export const HIND = { root: BONES['hind.1.L'][0], knee: BONES['hind.2.L'][0], ankle: BONES['hind.3.L'][0], palm: [0.275, 0.08, -0.42], yaw: 0.14, toes: [[-0.52, 0.92], [0, 1.06], [0.52, 0.94]], reach: 1 }

/** A place along a toe. */
export const onToe = ({ palm, yaw, reach }, [turn, long], along, y) => {
  const by = along * long * reach
  return [palm[0] + Math.sin(yaw + turn) * by, y, palm[2] + Math.cos(yaw + turn) * by]
}

const paw = (leg) => [
  [egg([leg.palm[0], 0.08, leg.palm[2] + 0.02], [0.118 * leg.reach, 0.08, 0.125 * leg.reach]), 0.045],
  ...leg.toes.flatMap((toe) => {
    const [heel, knuckle, tip] = [onToe(leg, toe, 0.03, 0.1), onToe(leg, toe, 0.145, 0.11), onToe(leg, toe, 0.235, 0.052)]
    return [[seg(heel, knuckle, 0.052, 0.051), 0.025], [seg(knuckle, tip, 0.051, 0.04), 0.012]]
  }),
]

const foreleg = (() => {
  const { root, knee, ankle, palm } = FORE
  return flesh([
    [seg(root, knee, 0.18, 0.122), 0.04],
    [muscle(add(root, [0.055, 0.1, 0.03]), add(knee, [0.02, 0.1, 0.02]), 0.185, 0.85), 0.04],
    [muscle(add(root, [0.02, 0.01, -0.17]), add(knee, [0, 0.02, -0.05]), 0.112), 0.04],
    [muscle(add(root, [0.01, -0.08, 0.14]), add(knee, [-0.02, 0.02, 0.07]), 0.082), 0.04],
    [seg(knee, ankle, 0.12, 0.085), 0.05],
    [muscle(add(knee, [0.05, 0.05, 0.02]), mix(knee, ankle, 0.78), 0.1), 0.03],
    [muscle(add(knee, [-0.04, 0, 0.01]), mix(knee, ankle, 0.85), 0.076), 0.03],
    [egg(add(knee, [0.01, 0.01, -0.085]), [0.058, 0.068, 0.066]), 0.04],
    [seg(ankle, palm, 0.09, 0.09), 0.04],
    ...paw(FORE),
  ], [0.32, 0.5, 0.28], 0.72)
})()

const hindleg = (() => {
  const { root, knee, ankle, palm } = HIND
  return flesh([
    [seg(root, knee, 0.2, 0.112), 0.045],
    [muscle(add(root, [0.095, 0.06, 0.07]), add(knee, [0.015, 0.03, 0.02]), 0.17, 0.75), 0.045],
    [muscle(add(root, [0.095, 0.015, -0.13]), mix(knee, ankle, 0.35), 0.155, 0.75), 0.045],
    [egg(add(knee, [0.01, 0, 0.035]), [0.08, 0.092, 0.072]), 0.04],
    [seg(knee, ankle, 0.1, 0.06), 0.045],
    [muscle(add(knee, [0.015, -0.015, -0.08]), mix(knee, ankle, 0.85), 0.09), 0.04],
    [egg(add(ankle, [0, 0.02, -0.03]), [0.05, 0.056, 0.05]), 0.035],
    [seg(ankle, palm, 0.064, 0.072), 0.04],
    ...paw(HIND),
  ], [0.27, 0.48, -0.36], 0.68)
})()

/** The arm of the wing, up to the wrist. */
const arm = (() => {
  const { shoulder, elbow, wrist } = WING
  return flesh([
    [seg(shoulder, elbow, 0.105, 0.074), 0.04],
    [muscle(add(shoulder, [0, 0, 0.09]), mix(shoulder, elbow, 0.95), 0.085), 0.04],
    [muscle(add(shoulder, [0, 0.02, -0.12]), mix(shoulder, elbow, 0.85), 0.08), 0.04],
    [seg(elbow, wrist, 0.07, 0.052), 0.04],
    [muscle(mix(elbow, wrist, -0.08), mix(elbow, wrist, 0.72), 0.078), 0.03],
    [egg(wrist, [0.075, 0.066, 0.075]), 0.03],
  ], mix(shoulder, wrist, 0.5), 0.62)
})()

export const LIMBS = { fore: foreleg, hind: hindleg, wing: arm }

// ---------------------------------------------------------------- head

/** The head has its own measures: here it is put on the neck. */
export const BIG = 0.88
const AT = [0, 1.55, 0.92]
const NOD = 0.08
const [NC, NS] = [Math.cos(NOD), Math.sin(NOD)]
export const headWay = ([x, y, z]) => [x, y * NC - z * NS, y * NS + z * NC]
export const headOut = (p) => add(AT, headWay(p), BIG)
export const headIn = (x, y, z) => {
  const [v, w] = [(y - AT[1]) / BIG, (z - AT[2]) / BIG]
  return [x / BIG, v * NC + w * NS, w * NC - v * NS]
}

/** How open the mouth is at rest. */
const GAPE = 0.25
const [GC, GS] = [Math.cos(GAPE), Math.sin(GAPE)]
const JAW = [0, -0.13, 0.02]
export const jawOut = ([x, y, z]) => [x, JAW[1] + y * GC - z * GS, JAW[2] + y * GS + z * GC]
export const jawIn = (x, y, z) => [x, (y - JAW[1]) * GC + (z - JAW[2]) * GS, (z - JAW[2]) * GC - (y - JAW[1]) * GS]

/** A long box with round edges whose sides change along z. */
const beam = (from, to, r, sides) => (x, y, z) => {
  const [wide, top, low] = sides(clamp((z - from) / (to - from)))
  const [qx, qy, qz] = [x - wide + r, Math.abs(y - (top + low) / 2) - (top - low) / 2 + r, Math.abs(z - (from + to) / 2) - (to - from) / 2 + r]
  const [a, b, c] = [Math.max(qx, 0), Math.max(qy, 0), Math.max(qz, 0)]
  return Math.sqrt(a * a + b * b + c * c) + Math.min(Math.max(qx, qy, qz), 0) - r
}
const lerp = (a, b, t) => a + (b - a) * t
export const muzzleWide = (t) => lerp(0.23, 0.13, t ** 0.8) + 0.018 * Math.sin(t * 9)
const muzzle = beam(0.02, 0.84, 0.05, (t) => [muzzleWide(t), lerp(0.2, 0.07, t ** 0.75), -0.085 - 0.02 * Math.sin(t * 7)])
export const jawWide = (t) => lerp(0.21, 0.1, t ** 0.9)
const chin = beam(-0.05, 0.73, 0.04, (t) => [jawWide(t), 0.012 * Math.sin(t * 8), lerp(-0.15, -0.095, t)])

export const EYE = [0.178, 0.09, 0.37]
const LIDS = [
  [[0.17, 0.052, 0.475], [0.215, 0.122, 0.385]], [[0.215, 0.122, 0.385], [0.215, 0.126, 0.28]],
  [[0.17, 0.052, 0.475], [0.21, 0.032, 0.39]], [[0.21, 0.032, 0.39], [0.215, 0.095, 0.275]],
].map(([a, b]) => seg(a, b, 0.014, 0.017))
const SKULL = [
  [egg([0, 0.03, 0.05], [0.275, 0.22, 0.33]), 0.08],
  // The cheeks close the jaw.
  [egg([0.2, -0.075, 0.05], [0.12, 0.17, 0.2]), 0.05],
  // The brow, and the bone under the eye.
  [seg([0.1, 0.13, 0.57], [0.235, 0.185, 0.2], 0.026, 0.07), 0.05],
  [seg([0.17, 0.01, 0.51], [0.265, 0.005, 0.15], 0.032, 0.058), 0.03],
  // The nose, and the hooked tip of the mouth.
  [egg([0.055, 0.03, 0.775], [0.066, 0.056, 0.085]), 0.03],
  [egg([0, -0.075, 0.815], [0.09, 0.08, 0.06]), 0.03],
]
const socket = egg([0.24, 0.088, 0.375], [0.05, 0.05, 0.068])
const nostril = egg([0.09, 0.04, 0.835], [0.017, 0.022, 0.03])
/** The mouth goes on to the throat. */
const throat = egg([0, -0.105, 0.24], [0.125, 0.05, 0.2])

export const skull = (x, y, z) => {
  const [lx, ly, lz] = headIn(Math.abs(x), y, z)
  const [v, w] = [ly + 0.05, lz - 0.35]
  const far = Math.sqrt(lx * lx + v * v + w * w) - 0.72
  if (far > 0.12) return far * BIG
  let d = muzzle(lx, ly, lz)
  for (const [part, k] of SKULL) d = melt(d, part(lx, ly, lz), k)
  const [jx, jy, jz] = jawIn(lx, ly, lz)
  d = melt(d, chin(jx, jy, jz), 0.022)
  const [cy, cz] = [(jy + 0.075) * 1.1, jz - 0.66]
  d = melt(d, Math.sqrt(jx * jx + cy * cy + cz * cz) - 0.085, 0.03)
  d = -melt(-d, throat(lx, ly, lz), 0.03)
  d = -melt(-d, socket(lx, ly, lz), 0.025)
  for (const lid of LIDS) d = melt(d, lid(lx, ly, lz), 0.02)
  d = -melt(-d, nostril(lx, ly, lz), 0.012)
  // The furrows of the snout.
  if (Math.abs(d) < 0.06 && ly > 0) d += 0.006 * smooth(0.44, 0.52, lz) * smooth(0.76, 0.7, lz) * Math.sin(lz * 70 + lx * 25)
  return d * BIG
}

// ---------------------------------------------------------------- all of it

export const whole = (x, y, z) => {
  const side = Math.abs(x)
  let d = trunk(x, y, z)
  if (y < 1.25) {
    if (z > -0.3) d = melt(d, foreleg(side, y, z), 0.075)
    if (z < 0.3) d = melt(d, hindleg(side, y, z), 0.075)
  }
  d = melt(d, arm(side, y, z), 0.07)
  if (y + z > 1.6) d = melt(d, skull(x, y, z), 0.075)
  return Math.max(d, -y)
}

// ---------------------------------------------------------------- bones

/** How much each bone of a list pulls a point: the nearest ones, softly. */
const pulls = (names, soft) => {
  const lines = names.map((name) => [name, seg(...BONES[name], 0)])
  return (x, y, z) => {
    const all = lines.map(([name, far]) => [name, 1 / (Math.max(far(x, y, z), 0) + soft) ** 6])
    const sum = all.reduce((total, [, pull]) => total + pull, 0)
    return all.map(([name, pull]) => [name, pull / sum])
  }
}
const onTrunk = pulls(['hips', 'spine', 'chest', ...[1, 2, 3].map((i) => `neck.${i}`), ...[1, 2, 3, 4, 5, 6].map((i) => `tail.${i}`)], 0.05)
const onLimb = {
  fore: pulls(['fore.1.L', 'fore.2.L', 'fore.3.L'], 0.02),
  hind: pulls(['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 0.02),
  wing: pulls(['wing.1.L', 'wing.2.L'], 0.02),
}

/** The bones of a point of the skin, or of what lies on it: `[bone, weight]`, of the left side if it is there. */
export function follow([x, y, z]) {
  const side = Math.abs(x)
  const found = []
  const body = trunk(x, y, z)
  const limbs = Object.entries(LIMBS).map(([name, field]) => [name, field(side, y, z)])
  let left = 1
  const share = (part) => {
    part = Math.min(part, left)
    left -= part
    return part
  }
  const head = y + z > 1.9 ? share(smooth(-0.09, 0.07, body - skull(x, y, z))) : 0
  if (head > 0) {
    const [lx, ly, lz] = headIn(side, y, z)
    const [, jy] = jawIn(lx, ly, lz)
    // Under the line that divides the mouth; at its corners the skin stretches between the two.
    const soft = lerp(0.07, 0.018, smooth(0.1, 0.34, lz))
    const jaw = smooth(-soft, soft, -(jy + ly + 0.087) / 2) * smooth(-0.06, 0.27, lz)
    found.push(['head', head * (1 - jaw)], ['jaw', head * jaw])
  }
  // A point is of a limb where it is on its flesh, and out of that of the body and of the others.
  for (const [name, far] of limbs) {
    const others = limbs.reduce((least, [other, d]) => (other === name ? least : Math.min(least, d)), body)
    const k = name === 'wing' ? 0.09 : 0.13
    const part = share(smooth(-k, k, others - far))
    if (part > 0) for (const [bone, pull] of onLimb[name](side, y, z)) found.push([bone, pull * part])
  }
  for (const [bone, pull] of onTrunk(x, y, z)) found.push([bone, pull * left])
  return found
}
/** The same, as if there were no limbs: for what hangs on the body. */
export const followTrunk = (p) => onTrunk(...p)
