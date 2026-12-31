/**
 * The heart of the mother of Vharok, as large as a cart: cords of muscle wound around a fire,
 * that is seen where the flesh has split. Its cut vessels go up, others have become roots, and
 * the ribs of the dragon close over it.
 */
import { Statue, blend, clamp, dice, egg, hex, melt, mix, noise, seg, smooth, uniform } from '../sculpt.js'
import { done, fang, heat, jagged, laid, pair, patches, ramp, rope, thread, tubes } from './tissue.js'

const MUSCLE = [[0, hex(0x22060f)], [0.3, hex(0x5a0d1b)], [0.6, hex(0x9c1b28)], [0.85, hex(0xc93a34)], [1, hex(0xe8745a)]]
const LOBE = [[0, hex(0x320a1c)], [0.4, hex(0x7a2034)], [0.75, hex(0xb8504e)], [1, hex(0xe89478)]]
const VESSEL = [[0, hex(0x1c0a1c)], [0.4, hex(0x4a1836)], [0.75, hex(0x84304c)], [1, hex(0xc06a68)]]
const CUT = hex(0xe8a088)
const BONE = [[0, hex(0x3d2a30)], [0.4, hex(0x907460)], [0.75, hex(0xd8c19a)], [1, hex(0xf8eacb)]]
const NIGHT = hex(0x12060e)

/** Where the ribs come out of the floor, in degrees from the front. The front is open. */
export const RIBS = [52, 98, 144]
/** @returns {[number, number, number]} */
export const way = (degrees, far, y) => {
  const angle = (degrees * Math.PI) / 180
  return [Math.sin(angle) * far, y, Math.cos(angle) * far]
}

/** The two halves, one larger than the other, that meet in a point down on one side. */
const mass = blend(0.3, egg([0.1, 1.42, -0.02], [0.92, 0.82, 0.86]), egg([-0.42, 1.36, 0.1], [0.6, 0.72, 0.68]), egg([0.02, 0.82, 0.06], [0.62, 0.58, 0.56]), seg([0, 0.7, 0.05], [0.06, 0.28, 0.08], 0.4, 0.24))

export function heart() {
  const statue = new Statue()
  const random = dice(3)
  /** A point near the skin, `degrees` from the front. */
  const at = (degrees, y, r, far = 0.95) => [...way(degrees, far * Math.sqrt(clamp(1.05 - ((y - 1.4) / 1.15) ** 2, 0.1, 1)), y), r]

  // The artery that goes down between the two halves, and the others.
  const arteries = tubes([
    [at(-34, 2.1, 0.085), at(-22, 1.86, 0.09), at(-32, 1.6, 0.08), at(-38, 1.3, 0.075), at(-26, 0.95, 0.06), at(-14, 0.62, 0.03)],
    [at(-32, 1.6, 0.07), at(-52, 1.42, 0.055), at(-60, 1.12, 0.045), at(-52, 0.82, 0.02)],
    [at(58, 2.08, 0.085), at(48, 1.8, 0.085), at(52, 1.45, 0.075), at(42, 1.05, 0.06), at(46, 0.7, 0.03)],
    [at(52, 1.5, 0.065), at(76, 1.3, 0.055), at(84, 0.98, 0.045), at(74, 0.7, 0.018)],
    [at(150, 2.05, 0.085), at(164, 1.7, 0.08), at(150, 1.35, 0.07), at(166, 0.9, 0.045), at(160, 0.6, 0.02)],
    [at(150, 1.4, 0.06), at(124, 1.15, 0.05), at(116, 0.8, 0.02)],
    [at(-110, 2.05, 0.085), at(-124, 1.75, 0.08), at(-108, 1.4, 0.07), at(-122, 1.0, 0.045), at(-110, 0.66, 0.02)],
    [at(-122, 1.7, 0.06), at(-152, 1.5, 0.055), at(-162, 1.1, 0.025)],
  ].map((line) => laid(mass, thread(line, 9), 0.4)), 0.02)

  // It has split in front, and from there the cracks run up and around.
  const GASH = [[4, 1.76, 0.03], [9, 1.6, 0.1], [2, 1.42, 0.17], [7, 1.2, 0.185], [1, 0.98, 0.12], [5, 0.78, 0.03]].map(([a, y, r]) => at(a, y, r))
  const cracks = [
    [at(4, 1.74, 0.045), at(10, 1.94, 0.04), at(-2, 2.12, 0.035), at(8, 2.24, 0.012, 0.8)],
    [at(9, 1.6, 0.045), at(24, 1.72, 0.036), at(30, 1.9, 0.028), at(38, 1.98, 0.01)],
    [at(3, 1.02, 0.045), at(17, 0.94, 0.034), at(26, 0.76, 0.024), at(24, 0.62, 0.008)],
    [at(0, 1.36, 0.045), at(-13, 1.28, 0.034), at(-17, 1.1, 0.024), at(-13, 0.94, 0.008)],
    [at(104, 1.86, 0.012), at(112, 1.68, 0.05), at(104, 1.48, 0.062), at(114, 1.26, 0.05), at(106, 1.06, 0.012)],
    [at(112, 1.66, 0.036), at(128, 1.72, 0.028), at(138, 1.86, 0.01)],
    [at(-82, 1.86, 0.012), at(-90, 1.64, 0.05), at(-82, 1.42, 0.06), at(-92, 1.18, 0.046), at(-86, 0.98, 0.012)],
    [at(-90, 1.62, 0.036), at(-72, 1.7, 0.026), at(-62, 1.84, 0.01)],
    [at(-172, 1.8, 0.012), at(176, 1.56, 0.05), at(-176, 1.3, 0.05), at(178, 1.08, 0.012)],
  ].map((line) => laid(mass, jagged(thread(line, 9), random, 0.018), 0))
  const gash = tubes([laid(mass, thread(GASH, 10), 0)])
  const split = tubes(cracks)
  const open = (x, y, z) => Math.min(gash(x, y, z), split(x, y, z))

  const flesh = (x, y, z) => {
    const d = mass(x, y, z)
    if (d > 0.24 || d < -0.3) return d
    // Cords of muscle: round, with sharp valleys, and all of them go down to the point.
    const turn = Math.atan2(x + 0.06, z)
    const cord = Math.abs(Math.sin(turn * 8 + y * 2.6 + 0.9 * noise(x * 2, y * 2, z * 2) * 2))
    const strand = Math.abs(Math.sin(turn * 21 + y * 5.5))
    const calm = smooth(0.3, 0.7, y)
    let muscle = d - (0.105 * cord ** 0.75 + 0.014 * strand - 0.065) * calm
    muscle = melt(muscle, arteries(x, y, z), 0.035)
    const hole = open(x, y, z)
    // The flesh is swollen along what is open.
    muscle -= 0.06 * Math.max(0, 1 - Math.abs(hole - 0.06) / 0.09) ** 2
    return -melt(-muscle, Math.max(hole, -d - 0.2), 0.025)
  }
  statue.sculpt('muscle', flesh, uniform([-1.24, 0.02, -1.06], [1.24, 2.42, 1.08], 0.04), (p, n) => {
    const [x, y, z] = p
    const turn = Math.atan2(x + 0.06, z)
    const cord = Math.abs(Math.sin(turn * 8 + y * 2.6 + 0.9 * noise(x * 2, y * 2, z * 2) * 2))
    let c = ramp(MUSCLE, 0.06 + 0.5 * cord + 0.3 * patches(p, 3.5) + 0.12 * n[1])
    c = mix(c, ramp(VESSEL, 0.3 + 0.35 * patches(p, 7) + 0.15 * n[1]), smooth(0.03, -0.01, arteries(x, y, z)))
    // Burnt along what is open.
    return mix(c, NIGHT, 0.85 * smooth(0.085, 0.02, open(x, y, z)))
  })
  // The fire, under the skin and only where it can be seen.
  const core = (x, y, z) => {
    const [large, thin] = [gash(x, y, z), split(x, y, z)]
    const hole = Math.min(large, thin)
    if (hole > 0.12) return hole
    // Large lumps in the great split, and a thread of fire near the surface in the others.
    return Math.max(mass(x, y, z) + (large < thin ? 0.075 - 0.035 * Math.sin(x * 21 + y * 9) * Math.sin(y * 19) : 0.01), hole - 0.03)
  }
  statue.sculpt('glow', core, uniform([-1.1, 0.5, -0.96], [1.1, 2.3, 1.0], 0.034), ([x, y, z]) => {
    const [large, thin] = [gash(x, y, z), split(x, y, z)]
    const lumps = Math.sin(x * 21 + y * 9) * Math.sin(y * 19)
    return heat(0.24 + Math.max(smooth(0.02, -0.12, large) * (0.46 + 0.26 * lumps), 0.52 * smooth(0.015, -0.03, thin)) + 0.2 * (noise(x * 9, y * 9, z * 9) - 0.5))
  })
  // Threads of flesh still hold the split.
  for (const [a, b, y, high] of [[-7, 17, 1.52, 0.05], [-10, 18, 1.26, -0.07], [-6, 13, 1.04, 0.06]]) {
    const [from, to] = laid(mass, [at(a, y, 0.045), at(b, y + high, 0.045)], 0.4)
    const middle = from.map((v, i) => (v + to[i]) / 2)
    fang(statue, 'muscle', thread([from, [middle[0], middle[1] - 0.02, middle[2] - 0.005, 0.022], to], 6), () => ramp(MUSCLE, 0.45), { sides: 6 })
  }

  // Two ears on its shoulders, full of folds.
  for (const [s, [x, y, z], [rx, ry, rz]] of [[1, [0.68, 1.98, 0.12], [0.44, 0.36, 0.48]], [-1, [-0.7, 1.95, 0.14], [0.4, 0.4, 0.44]]]) {
    const ear = blend(0.12, egg([x, y, z], [rx, ry, rz]), egg([x + s * 0.12, y - 0.16, z + 0.3], [0.24, 0.2, 0.22]), egg([x + s * 0.1, y - 0.06, z - 0.32], [0.24, 0.24, 0.2]))
    const folds = (px, py, pz) => {
      const d = ear(px, py, pz)
      if (d > 0.14) return d
      return d - 0.095 * Math.abs(Math.sin(pz * 7.5 + py * -5 + s + 1.6 * noise(px * 3, py * 3, pz * 3))) ** 0.7 + 0.06 - 0.014 * Math.sin(px * 30 + pz * 12)
    }
    statue.sculpt('lobes', folds, uniform([x - 0.62, y - 0.6, z - 0.72], [x + 0.62, y + 0.5, z + 0.72], 0.036), (p, n) => {
      const crest = Math.abs(Math.sin(p[2] * 7.5 + p[1] * -5 + s + 1.6 * noise(p[0] * 3, p[1] * 3, p[2] * 3)))
      return ramp(LOBE, 0.02 + 0.55 * crest + 0.3 * patches(p, 4) + 0.15 * n[1])
    })
  }

  // The great vessel goes up and turns, cut and still open; others stand behind and beside it.
  const arch = thread([[0.05, 1.9, -0.12, 0.38], [0.09, 2.3, -0.15, 0.33], [0.02, 2.68, -0.14, 0.305], [-0.24, 2.93, -0.09, 0.29], [-0.56, 2.95, 0.0, 0.28], [-0.84, 2.76, 0.07, 0.29]], 14)
  const aorta = rope(arch)
  const stumps = [
    [[-0.02, 2.75, -0.14, 0.13], [0.06, 3.02, -0.17, 0.115], [0.1, 3.17, -0.18, 0.13]],
    [[-0.3, 2.85, -0.1, 0.115], [-0.28, 3.1, -0.14, 0.1], [-0.27, 3.24, -0.15, 0.115]],
    [[0.32, 1.9, -0.26, 0.24], [0.46, 2.34, -0.34, 0.2], [0.56, 2.62, -0.36, 0.225]],
    [[-0.3, 1.9, -0.42, 0.23], [-0.42, 2.3, -0.52, 0.19], [-0.56, 2.54, -0.58, 0.215]],
    [[0.2, 1.95, 0.24, 0.23], [0.28, 2.26, 0.3, 0.17], [0.38, 2.5, 0.38, 0.185]],
  ].map((line) => thread(line, 6))
  const [small, large] = [tubes(stumps.slice(0, 2)), tubes(stumps.slice(2))]
  const ends = [arch, ...stumps].map((line) => {
    const [a, b] = [line.at(-2), line.at(-1)]
    const u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
    const k = 1 / Math.hypot(...u)
    return { o: b, u: u.map((v) => v * k), r: b[3] }
  })
  /** Cut straight at each end, and hollow. */
  const bored = (d, x, y, z) => {
    for (const { o, u, r } of ends) {
      const [px, py, pz] = [x - o[0], y - o[1], z - o[2]]
      const out = px * u[0] + py * u[1] + pz * u[2]
      if (out < -0.34 || out > r * 2.2) continue
      const off = Math.sqrt(Math.max(0, px * px + py * py + pz * pz - out * out))
      if (off > r * 1.7) continue
      // A thick lip, a little uneven, turned out by the cut.
      const lip = Math.hypot(off - r * 0.98, out + 0.05) - 0.062 - 0.012 * Math.sin(Math.atan2(px + py, pz) * 5)
      d = melt(Math.max(d, out + 0.03), lip, 0.05)
      d = -melt(-d, Math.max(off - r * 0.7, -0.26 - out), 0.02)
    }
    return d
  }
  const vessels = (x, y, z) => {
    const { d, t } = aorta(x, y, z)
    const both = melt(d - 0.045 * Math.abs(Math.sin(t * 31)) ** 0.8 + 0.025, small(x, y, z) - 0.012 * Math.sin(y * 34), 0.07)
    return both > 0.16 ? both : bored(both, x, y, z)
  }
  const others = (x, y, z) => {
    const d = large(x, y, z) - 0.014 * Math.sin(y * 32)
    return d > 0.16 ? d : bored(d, x, y, z)
  }
  const vesselPaint = (p, n) => {
    const [x, y, z] = p
    let c = ramp(VESSEL, 0.06 + 0.4 * patches(p, 5) + 0.22 * n[1] + 0.34 * Math.abs(Math.sin(aorta(x, y, z).t * 31)))
    for (const { o, u, r } of ends) {
      const [px, py, pz] = [x - o[0], y - o[1], z - o[2]]
      const out = px * u[0] + py * u[1] + pz * u[2]
      const off = Math.sqrt(Math.max(0, px * px + py * py + pz * pz - out * out))
      if (Math.abs(out) > 0.4 || off > r * 1.6) continue
      c = mix(c, CUT, 0.9 * smooth(-0.1, -0.03, out))
      c = mix(c, NIGHT, smooth(r * 0.78, r * 0.68, off) * smooth(-0.03, -0.1, out))
    }
    return c
  }
  statue.sculpt('vessels', vessels, uniform([-1.22, 1.88, -0.58], [0.5, 3.36, 0.44], 0.037), vesselPaint)
  statue.sculpt('stumps', others, uniform([-0.84, 1.86, -0.86], [0.94, 2.8, 0.62], 0.037), vesselPaint)
  // In the great one the fire comes up to the cut.
  const { o, u, r } = ends[0]
  const side = [u[1], -u[0], 0].map((v) => v / Math.hypot(u[0], u[1]))
  statue.dome('glow', { o: o.slice(0, 3).map((v, i) => v - u[i] * 0.22), x: side, y: [u[1] * side[2] - u[2] * side[1], u[2] * side[0] - u[0] * side[2], u[0] * side[1] - u[1] * side[0]], z: u }, r * 0.78, 0.1, (k) => heat(1 - 0.7 * k), { sides: 12, rows: 3 })

  // Its roots, on the floor where the ribs are not. Each has two ends.
  const roots = [[0, 1.75], [28, 1.4], [-26, 1.9], [75, 1.95], [-75, 1.65], [122, 1.75], [-120, 1.95], [170, 1.8]].flatMap(([a, far], i) => {
    const s = i % 2 ? 1 : -1
    const main = thread([[...way(a, 0.12, 0.62), 0.26], [...way(a, 0.52, 0.27), 0.2], [...way(a + 9 * s, far * 0.55, 0.1), 0.135], [...way(a - 3 * s, far * 0.78, 0.075), 0.09], [...way(a - 9 * s, far, 0.0), 0.02]], 14)
    const from = main[8]
    return [main, thread([from, [...way(a + 17 * s, far * 0.74, 0.05), 0.07], [...way(a + 15 * s, far * 0.92, 0.0), 0.016]], 6)]
  })
  const root = tubes(roots, 0.05, 0.2)
  const floor = (x, y, z) => {
    const d = root(x, y, z)
    if (d > 0.1) return d
    return Math.max(d - 0.018 * Math.sin(Math.hypot(x, z) * 26 + 3 * noise(x * 3, 1, z * 3)) - 0.012 * Math.abs(Math.sin(Math.atan2(x, z) * 30)), -y - 0.01)
  }
  statue.sculpt('roots', floor, uniform([-1.98, -0.04, -1.9], [1.98, 0.72, 1.9], 0.042), (p, n) => ramp(VESSEL, 0.1 + 0.4 * patches(p, 5) + 0.3 * n[1] + 0.25 * smooth(0.1, 0.4, p[1])))

  // The ribs of the mother, that close over it like a hand: old bone, with a groove behind, chips and cracks.
  RIBS.forEach((angle, i) => {
    const tall = [0.86, 1, 0.94][i]
    const line = thread([[1.42, -0.1, 0.2], [1.72, 0.6, 0.165], [1.79, 1.35, 0.15], [1.52, 2.1, 0.12], [0.98, 2.62, 0.02]].map(([far, y, k]) => [...way(angle, far, y * tall), k]), 10)
    const bone = rope(line)
    const [sx, , sz] = way(angle + 90, 1, 0)
    const [ox, , oz] = way(angle, 1, 0)
    const field = (x, y, z) => {
      const { d, t } = bone(x, y, z)
      if (d > 0.12) return d
      const across = x * sx + z * sz
      // Round, with a ridge that looks out, two knots, and pieces that have gone.
      const ridge = 0.035 * smooth(0.07, 0, Math.abs(across)) * smooth(1, 0.7, t)
      const knots = 0.045 * (smooth(0.07, 0, Math.abs(t - 0.24)) + smooth(0.06, 0, Math.abs(t - 0.6))) + 0.02 * noise(x * 5, y * 3, z * 5)
      const chips = 0.045 * smooth(0.7, 0.8, noise(x * 5 + i * 5, y * 5, z * 5))
      const crack = 0.03 * smooth(0.02, 0, Math.abs(across - 0.07 - 0.04 * Math.sin(y * 9 + i))) * smooth(0.4, 0.55, noise(y * 2.6, i, 2))
      return d - ridge - knots + chips + crack + 0.01
    }
    pair(statue, (half) => {
      const [low, high] = [0, 1, 2].map((e) => [Math.min(...line.map((k) => k[e])) - 0.24, Math.max(...line.map((k) => k[e])) + 0.24]).reduce(([a, b], [c, d]) => [[...a, c], [...b, d]], [[], []])
      half.sculpt('ribs', field, uniform([low[0], -0.08, low[2]], high, 0.041), (p, n) => {
        const { t } = bone(...p)
        return mix(ramp(BONE, 0.32 + 0.5 * patches(p, 4) + 0.12 * n[1] + 0.12 * (n[0] * ox + n[2] * oz)), hex(0x4a1c26), 0.55 * smooth(0.22, 0.02, t) + 0.2 * smooth(0.85, 1, t))
      })
    })
  })
  return done(statue, 'heart', {
    by: 0.5, edges: { ribs: 'stone' }, fire: [0.75, 0.05, 0.008],
    warmth: ([x, y, z], part) => (part === 'muscle' ? 0.5 * Math.max(smooth(0.1, -0.02, gash(x, y, z)), 0.8 * smooth(0.04, -0.01, split(x, y, z))) : 0),
  })
}
