/**
 * Inside the dead dragon: walls made of its spine, its ribs and the muscle between them,
 * and what grew in there since. Wine-red flesh, old ivory, and embers that do not go out.
 */
import {
  HALF, Work, along, both, brick, clamp, fuse, lathe, lump, mix, noise, over, paint, put, ramp, region, shining, smooth, span, swollen, tones, tube, ways, without,
} from './dungeon-kit.js'

const { abs, atan2, cos, hypot, max, sin, PI } = Math

const FLESH = tones(0x1e081a, 0x541432, 0x922e44, 0xd06a62)
const DEEP = tones(0x160614, 0x380c24, 0x621a34, 0x964048)
const SINEW = tones(0x54203a, 0x984856, 0xd4867a, 0xf6cab0)
const BONE = tones(0x382220, 0x86664e, 0xc4a27a, 0xeed9ae)
const TOOTH = tones(0x4a2a20, 0x9c7850, 0xdcc190, 0xfff0ca)
const SAC = tones(0x3c1a22, 0x864438, 0xc27e58, 0xecc08e)
const CHAR = tones(0x140a10, 0x2c161a, 0x4c2a28, 0x7c4a3c)
const FIRE = tones(0x5a1008, 0xb8300a, 0xff7a16, 0xffc34a, 0xfff0b0)
const BLACK = () => [0.012, 0.004, 0.01]

const flesh = paint(FLESH, { grain: [8, 5, 8], up: 0.24, base: 0.46 })
const deep = paint(DEEP, { grain: [8, 5, 8], up: 0.24, base: 0.46 })
const sinew = paint(SINEW, { grain: [16, 6, 16], up: 0.16, base: 0.5 })
/** Pale at the ends, brown where it comes out of the flesh. */
const bone = (from, to, colors = BONE, base = 0.5) => paint(colors, { grain: [13, 5, 13], up: 0.16, rough: 0.5, base, more:([, y]) => 0.34 * (smooth(from, to, y) - 0.5) })

/** Flesh that swelled around what comes out of the ground: a mound in lobes. */
const mound = (r, tall, lobes, turn = 0) => swollen(
  lathe([[r, -0.1], [r * 0.96, tall * 0.25], [r * 0.72, tall * 0.8], [r * 0.3, tall]], 0.03), 0.07,
  (x, y, z) => 0.075 * (abs(cos((atan2(z, x) + turn + y * 0.8) * lobes * 0.5)) - 0.55) * smooth(0.03, r * 0.8, hypot(x, z)) + 0.02 * (noise(x * 9, y * 9, z * 9) - 0.5))
/** A lip of flesh around something round. */
const collar = ([x, y, z], r, thick, seed = 0) => tube([0, 1, 2, 3, 4, 5, 6, 7].map((i) => {
  const a = (i / 7) * PI * 2
  return [x + cos(a) * r, y + 0.03 * sin(a * 2 + seed), z + sin(a) * r, thick * (1 + 0.28 * sin(a * 3 + seed))]
}), 14)

// ---------------------------------------------------------------- walls

/** A vertebra over a pillar of twisted muscle: along a wall they make the back of the dragon. */
function post() {
  const work = new Work()
  const strand = (x, y, z) => abs(cos((atan2(z, x) + y * 0.95) * 2.5)) - 0.5
  const trunk = swollen(
    lathe([[0.31, -0.1], [0.28, 0.12], [0.22, 0.42], [0.195, 0.9], [0.215, 1.3], [0.2, 1.58]], 0.03), 0.07,
    // Each strand swells at its own height, as a muscle does.
    (x, y, z) => (0.085 + 0.05 * sin(y * 7 + 2.4 * Math.floor(((atan2(z, x) + y * 0.95) * 2.5) / PI + 0.5))) * (strand(x, y, z) + 0.1) + 0.025 * (noise(x * 8, y * 5, z * 8) - 0.5))
  const roots = ways(4, 0.6).map(({ x, z, i }) => tube([[x * 0.16, 0.62, z * 0.16, 0.05], [x * 0.27, 0.3, z * 0.27, 0.075], [x * (0.38 + 0.03 * (i % 2)), 0, z * 0.38, 0.06]], 5))
  work.add('flesh', fuse(0.09, trunk, ...roots), 0.028, paint(FLESH, { grain: [9, 4, 9], up: 0.2, base: 0.44, more: ([x, y, z]) => 0.45 * strand(x, y, z) }))

  const wings = ways(4, PI / 4).map(({ x, z, i }) => tube([[x * 0.1, 1.68, z * 0.1, 0.12], [x * 0.29, 1.74 + 0.03 * (i % 2), z * 0.29, 0.088], [x * 0.41, 1.62, z * 0.41, 0.07], [x * 0.43, 1.5, z * 0.43, 0.04]], 7))
  const crest = tube([[0, 1.68, 0, 0.17], [0.03, 1.9, 0.02, 0.125], [0.05, 2.04, 0.03, 0.085], [0.12, 2.17, 0.05, 0.05]], 8)
  const body = lathe([[0.15, 1.5], [0.27, 1.55], [0.235, 1.64], [0.27, 1.74], [0.16, 1.82]], 0.02)
  // Worn by the years: the tip is chipped, and each wing has a hollow over it.
  const worn = without(0.03, fuse(0.07, body, crest, ...wings), lump([0.2, 2.2, 0.06], [0.07, 0.09, 0.1]), ...ways(4).map(({ x, z }) => lump([x * 0.2, 1.88, z * 0.2], [0.06, 0.08, 0.06])))
  work.add('bone', swollen(worn, 0.02, (x, y, z) => 0.028 * (noise(x * 13, y * 8, z * 13) - 0.6)), 0.024, bone(1.45, 1.95, BONE, 0.38))

  for (const { x, z, i } of ways(4, PI / 4)) if (i !== 2) work.add('sinew', tube([[x * 0.4, 1.56, z * 0.4, 0.04], [x * 0.33, 1.28, z * 0.33, 0.028], [x * 0.25, 0.96, z * 0.25, 0.034], [x * 0.19, 0.76, z * 0.19, 0.025]], 6), 0.022, sinew)
  return work.done('dragon-post')
}

/** Muscle that hangs between two vertebrae, with a rib across it on each side. */
function arm() {
  const work = new Work()
  const muscle = region((x, y, z) => {
    const u = along(x, z)
    const sag = y + 0.15 * (1 - 4 * u * u)
    const wave = 0.03 * sin(u * 9 + y * 2)
    const bundle = abs(cos((PI * (sag + wave)) / 0.37))
    const half = 0.165 + 0.065 * smooth(0.55, 0, y) - 0.03 * smooth(1, 1.7, y)
    const [a, b] = [abs(z) - half - 0.075 * (bundle - 0.35) + 0.07, sag - 1.78 + 0.07]
    return (Math.min(max(a, b), 0) + hypot(max(a, 0), max(b, 0)) - 0.07) * 0.8
  }, [0, -0.1, -0.32], [1, 1.82, 0.32])
  const veins = [
    tube([[0.12, 1.3, 0.24, 0.02], [0.27, 1.14, 0.245, 0.028], [0.36, 0.86, 0.25, 0.024], [0.52, 0.76, 0.24, 0.02]], 8),
    tube([[0.3, 1.09, 0.25, 0.02], [0.24, 0.82, 0.25, 0.022], [0.3, 0.5, 0.27, 0.02], [0.24, 0.2, 0.28, 0.012]], 7),
  ]
  const bulges = (y) => 0.24 * abs(cos(PI * y * 2.7))
  work.add('flesh', span(fuse(0.03, muscle, ...veins)), 0.026, over(
    paint(FLESH, { grain: [4, 12, 9], base: 0.34, up: 0.24, more: ([x, y]) => bulges(y) - 0.3 * smooth(0.3, 0.16, x) }),
    fuse(0, ...veins), paint(SINEW, { base: 0.36 }), 0.008), { x: HALF })
  // The cord of the back.
  const cord = swollen(tube([[0, 1.8, 0, 0.1], [0.25, 1.78, 0, 0.115], [0.5, 1.72, 0, 0.13], [0.75, 1.78, 0, 0.115], [1, 1.8, 0, 0.1]], 14), 0.03,
    (x, y, z) => 0.026 * cos(4 * atan2(y - 1.76, z) + (x - 0.5) * 16))
  work.add('sinew', span(cord), 0.024, paint(SINEW, { grain: [5, 14, 14], base: 0.4, up: 0.26 }), { x: HALF })
  const rib = tube([[0.34, 1.86, 0.02, 0.05], [0.37, 1.72, 0.17, 0.066], [0.42, 1.38, 0.275, 0.07], [0.43, 0.9, 0.31, 0.064], [0.41, 0.42, 0.31, 0.055], [0.37, 0.06, 0.36, 0.045]], 14)
  work.add('bone', without(0.02, rib, lump([0.47, 1.1, 0.37], [0.035, 0.05, 0.05]), lump([0.37, 0.62, 0.36], [0.03, 0.04, 0.05])), 0.021, bone(0.1, 1.7, BONE, 0.4))
  return work.done('dragon-arm')
}

// ---------------------------------------------------------------- furniture that hides

/** A rib as wide as its tile, that bends over who hides behind it, and one that broke. */
function rib() {
  const work = new Work()
  const great = tube([[-0.1, -0.1, 0, 0.2], [-0.23, 0.6, -0.02, 0.185], [-0.22, 1.25, 0, 0.155], [-0.04, 1.84, 0.02, 0.115], [0.2, 2.12, 0.03, 0.07], [0.4, 2.2, 0.03, 0.03]], 18)
  // Hollowed along its inner side, and chipped along the edge.
  const chips = [[-0.4, 0.98, 0.1, 0.08], [-0.02, 1.3, 0.13, 0.06], [-0.24, 1.72, -0.1, 0.07], [0.27, 2.22, 0.07, 0.045], [-0.05, 0.62, -0.17, 0.07]]
  const hollow = tube([[0.1, 0.2, 0.03, 0.05], [-0.03, 0.65, 0.02, 0.055], [-0.045, 1.25, 0.03, 0.05], [0.08, 1.68, 0.03, 0.03]], 12)
  work.add('bone', swollen(without(0.03, great, hollow, ...chips.map(([x, y, z, r]) => lump([x, y, z], [r, r * 1.25, r]))), 0.02,
    (x, y, z) => 0.02 * (noise(x * 12, y * 3, z * 12) - 0.5) - 0.022 * smooth(0.93, 1, sin(y * 7 + 5 * noise(x * 6, y * 2, z * 6)))), 0.026, bone(0.1, 2))

  const broken = without(0.012, tube([[0.2, -0.1, 0.14, 0.13], [0.19, 0.36, 0.2, 0.12], [0.25, 0.9, 0.24, 0.115]], 8), brick([0.24, 1.0, 0.24], [0.3, 0.24, 0.3]),
    ...[[0.37, 0.76, 0.28, 0.1], [0.13, 0.8, 0.28, 0.08], [0.25, 0.82, 0.38, 0.1]].map(([x, y, z, r]) => lump([x, y, z], [r, r * 1.3, r])))
  const marrow = tube([[0.21, 0.4, 0.21, 0.05], [0.235, 0.95, 0.225, 0.068]], 2)
  work.add('bone', without(0.012, broken, marrow), 0.019, over(bone(0, 0.7), marrow, deep, 0.02))

  const climbing = [
    tube([[0.12, 0.05, 0.22, 0.09], [-0.05, 0.36, 0.16, 0.06], [-0.18, 0.7, 0.14, 0.04], [-0.24, 0.96, 0.11, 0.015]], 9),
    tube([[-0.32, 0.03, 0.16, 0.09], [-0.36, 0.34, 0.1, 0.055], [-0.4, 0.62, 0.02, 0.02]], 7),
    tube([[0.14, 0.05, -0.18, 0.1], [0, 0.32, -0.13, 0.06], [-0.1, 0.56, -0.13, 0.018]], 7),
  ]
  const foot = fuse(0.07, mound(0.41, 0.24, 7), collar([-0.13, 0.2, 0], 0.22, 0.065), collar([0.2, 0.18, 0.17], 0.14, 0.05, 2), ...climbing)
  work.add('flesh', foot, 0.027, over(flesh, fuse(0.02, ...climbing), sinew, 0.03))
  return work.done('dragon-1')
}

/** Teeth that came through the ground. */
function fangs() {
  const work = new Work()
  const teeth = [
    { x: -0.07, z: -0.09, lean: [0.04, -0.12], tall: 1.62, r: 0.15 }, { x: -0.23, z: 0.18, lean: [-0.2, 0.1], tall: 0.98, r: 0.115 },
    { x: 0.23, z: -0.12, lean: [0.22, -0.02], tall: 1.16, r: 0.12 }, { x: 0.17, z: 0.21, lean: [0.12, 0.16], tall: 0.66, r: 0.1 },
  ]
  teeth.forEach(({ x, z, lean: [a, b], tall, r }, i) => {
    const tooth = tube([[x, -0.05, z, r], [x + a * 0.15, tall * 0.35, z + b * 0.15, r * 0.96], [x + a * 0.5, tall * 0.72, z + b * 0.5, r * 0.58], [x + a * 1.3, tall, z + b * 1.3, 0.018]], 12)
    const chips = [[lump([x + r, tall * 0.6, z + r * 0.4], [0.05, 0.09, 0.06])], [lump([x + a * 1.3, tall, z + b * 1.3], [0.09, 0.12, 0.09])], [], [lump([x - r, tall * 0.55, z + r * 0.6], [0.05, 0.06, 0.05])]][i]
    // The furrows that go from the root to the tip.
    work.add('bone', swollen(without(0.015, tooth, ...chips), 0.02, (px, y, pz) => -0.016 * smooth(0.8, 1, abs(sin(atan2(pz - z, px - x) * 2.5 + i + y))) * smooth(tall * 0.8, tall * 0.4, y)), 0.023, bone(0.08, tall * 0.85, TOOTH))
  })
  const gums = teeth.flatMap(({ x, z, r }, i) => [collar([x, 0.2, z], r + 0.025, 0.062, i), lump([x, 0.1, z], [r * 1.6, 0.16, r * 1.6])])
  work.add('flesh', fuse(0.055, mound(0.42, 0.2, 7, 1), ...gums), 0.026, over(flesh, fuse(0.02, ...gums.filter((_, i) => i % 2 === 0)), paint(SINEW, { base: 0.3 }), 0.02))
  return work.done('dragon-2')
}

/** Somebody is about to come out of it. */
function cocoon() {
  const work = new Work()
  const sac = swollen(lathe([[0.13, 0.08], [0.28, 0.34], [0.345, 0.72], [0.3, 1.08], [0.18, 1.38], [0.09, 1.58], [0.06, 1.7]], 0.03), 0.05, (x, y, z) => {
    const a = atan2(z, x)
    // Threads wound on it both ways, one over the other.
    return 0.034 * max(abs(cos(a + y * 9.5)) ** 0.7, 0.95 * abs(cos(1.5 * a - y * 7 + 1)) ** 0.7) - 0.018
  })
  const slit = region((x, y, z) => (hypot((x - 0.03 * sin(y * 7)) / 0.185, (y - 0.78) / 0.36) - 1) * 0.15 + (z < 0.1 ? 0.3 : 0), [-0.22, 0.4, 0.1], [0.22, 1.16, 0.6])
  const strands = ways(6, 0.4).map(({ x, z, i }) => tube([[x * 0.29, 0.5 + 0.1 * (i % 2), z * 0.29, 0.03], [x * 0.35, 0.24, z * 0.35, 0.034], [x * 0.45, -0.02, z * 0.45, 0.06]], 5))
  const hook = tube([[0, 1.62, 0, 0.09], [0.05, 1.82, 0, 0.066], [0.18, 1.92, 0.02, 0.05], [0.29, 1.82, 0.04, 0.03], [0.3, 1.72, 0.05, 0.016]], 10)
  const lips = tube([0, 1, 2, 3, 4, 5, 6, 7, 8].map((i) => {
    const a = (i / 8) * PI * 2
    const y = 0.78 + sin(a) * 0.36
    return [cos(a) * 0.17 + 0.03 * sin(y * 7), y, 0.32 - 0.26 * (y - 0.74) ** 2 - (y > 0.95 ? 0.06 : 0), 0.036]
  }), 16)
  work.add('sac', fuse(0.05, without(0.03, sac, slit), lips, hook, ...strands), 0.024, over(
    paint(SAC, { grain: [11, 11, 11], base: 0.44, up: 0.2, more: ([x, y, z]) => 0.16 * smooth(0.3, 1.5, y) + 0.12 * (abs(cos(atan2(z, x) + y * 9.5)) - 0.5) }), lips, sinew, 0.02))
  work.add('glow', lump([0, 0.77, 0.06], [0.21, 0.4, 0.19]), 0.03, shining(FIRE, [0.02, 0.78, 0.25], 0.42))
  // Who is curled up inside.
  const back = [[0.06, 0.93, 0.25, 0.062], [-0.05, 0.92, 0.25, 0.046], [-0.1, 0.8, 0.255, 0.044], [-0.07, 0.68, 0.255, 0.036], [0.01, 0.65, 0.26, 0.026], [0.045, 0.71, 0.265, 0.012]]
  work.add('flesh', tube(back, 14), 0.017, paint(DEEP, { base: 0.2 }))
  work.add('flesh', mound(0.33, 0.16, 6), 0.03, flesh)
  return work.done('dragon-3')
}

/** Two lungs, and the pipe that comes out of them. */
function windpipe() {
  const work = new Work()
  const lungs = [1, -1].map((s) => {
    const lobes = fuse(0.05, lump([s * 0.23, 0.36, 0.02], [0.2, 0.32, 0.22]), lump([s * 0.2, 0.72, 0], [0.165, 0.27, 0.185]), lump([s * 0.12, 1.02, -0.02], [0.1, 0.2, 0.12]), lump([s * 0.29, 0.2, 0.14], [0.13, 0.2, 0.13]))
    return swollen(lobes, 0.03, (x, y, z) => 0.03 * (noise(x * 11, y * 11, z * 11) - 0.5))
  })
  const veins = [1, -1].flatMap((s) => [
    tube([[s * 0.08, 1.06, 0.09, 0.028], [s * 0.18, 0.86, 0.175, 0.026], [s * 0.23, 0.6, 0.21, 0.022], [s * 0.19, 0.34, 0.24, 0.012]], 9),
    tube([[s * 0.21, 0.7, 0.2, 0.02], [s * 0.32, 0.52, 0.15, 0.018], [s * 0.4, 0.36, 0.08, 0.01]], 6),
  ])
  work.add('flesh', fuse(0.03, ...lungs, ...veins), 0.026, over(paint(FLESH, { grain: [9, 9, 9], base: 0.56, up: 0.26 }), fuse(0, ...veins), paint(SINEW, { base: 0.5 }), 0.01))
  const pipe = swollen(tube([[0, 0.98, -0.01, 0.1], [0.02, 1.3, 0, 0.105], [-0.02, 1.62, 0.01, 0.115], [0.02, 1.9, 0.05, 0.14]], 10), 0.02, (x, y) => 0.018 * sin(y * 42))
  work.add('flesh', without(0.02, pipe, lump([0.03, 1.99, 0.06], [0.105, 0.14, 0.105])), 0.024, deep)
  // Its rings are open behind.
  for (const [y, x, z, r] of [[1.2, 0.015, 0, 0.115], [1.36, 0.02, 0, 0.118], [1.52, 0, 0.005, 0.122], [1.68, -0.018, 0.015, 0.128], [1.84, 0.01, 0.035, 0.142]]) {
    const ring = tube(Array.from({ length: 8 }, (_, i) => {
      const a = -0.75 + (i / 7) * (PI + 1.5)
      return [x + cos(a) * r, y + 0.012 * sin(a * 3), z + sin(a) * r, i % 7 ? 0.038 : 0.022]
    }), 12)
    work.add('bone', ring, 0.02, bone(1, 1.9))
  }
  for (const s of [1, -1]) work.add('bone', tube([[0, 1.16, 0.03, 0.075], [s * 0.1, 1.04, 0.06, 0.06], [s * 0.19, 0.88, 0.11, 0.035]], 5), 0.022, bone(0.7, 1.4))
  work.add('glow', lump([0.022, 1.88, 0.05], [0.095, 0.05, 0.095]), 0.022, shining(FIRE, [0.02, 1.92, 0.05], 0.13))
  work.add('flesh', mound(0.36, 0.2, 6, 2), 0.03, deep)
  return work.done('dragon-4')
}

/** One of them is already open. */
function eggs() {
  const work = new Work()
  const laid = [{ at: put([-0.08, 0.02, -0.1], [-6, 0, 3]), r: 0.205 }, { at: put([-0.24, 0.02, 0.2], [4, 20, 12]), r: 0.15 }, { at: put([0.27, 0.02, -0.17], [-4, -30, -12]), r: 0.155 }]
  laid.forEach(({ at, r }, i) => {
    const veins = ways(5, i).map(({ x, z }) => tube([[x * r * 0.55, r * 0.15, z * r * 0.55, 0.018], [x * r * 1.02, r * 0.9, z * r * 1.02, 0.02], [x * r * 0.72 + z * 0.03, r * 1.75, z * r * 0.72, 0.013]], 6))
    const shell = fuse(0.03, lathe([[r * 0.5, 0], [r * 0.92, r * 0.6], [r * 0.94, r * 1.1], [r * 0.62, r * 1.85], [r * 0.12, r * 2.25]], 0.012), ...veins)
    const slit = region((x, y, z) => (hypot((x + 0.02 * sin(y * 22)) / (r * 0.34), (y - r * 1.08) / (r * 0.72)) - 1) * r * 0.32 + (z < 0 ? 0.3 : 0), [-r * 0.5, r * 0.2, 0], [r * 0.5, r * 2, r * 1.3])
    work.add('sac', without(0.02, shell, slit), 0.02, paint(SAC, { grain: [14, 14, 14], base: 0.48, more: ([, y]) => 0.4 * (y / (r * 2.2) - 0.5) }), { at })
    work.add('glow', lump([0, r * 1.05, 0], [r * 0.78, r * 0.95, r * 0.8]), 0.028, shining(FIRE, [0, r, r * 0.8], r * 1.1), { at })
  })
  // The empty shell opened as a flower.
  const at = put([0.17, 0.02, 0.21])
  const cup = without(0.012, lathe([[0.08, 0], [0.145, 0.09], [0.15, 0.17], [0.14, 0.21]], 0.012), lathe([[0.05, 0.05], [0.115, 0.1], [0.12, 0.3]], 0.01))
  work.add('sac', cup, 0.018, paint(SAC, { base: 0.5 }), { at })
  for (const { x, z } of ways(5, 0.3)) {
    work.leaf('sac', [[0.17 + x * 0.135, 0.17, 0.21 + z * 0.135], [0.17 + x * 0.17, 0.26, 0.21 + z * 0.17], [0.17 + x * 0.25, 0.29, 0.21 + z * 0.25]], [-x, 0.3, -z], { wide: (t) => 0.085 * (1 - t) ** 0.7 + 0.004, cup: () => 0.03, thick: 0.02, rows: 3 }, (t) => ramp(SAC, 0.4 + 0.5 * t))
  }
  work.add('glow', lump([0.17, 0.1, 0.21], [0.115, 0.05, 0.115]), 0.026, shining(FIRE, [0.17, 0.13, 0.21], 0.15))
  work.add('flesh', mound(0.42, 0.12, 8, 1), 0.03, deep)
  return work.done('dragon-5')
}

// ---------------------------------------------------------------- what people walk through

/** Leaves of skin that part in front of who walks through them. */
function membranes() {
  const work = new Work()
  const leaves = [[230, 0.27, 0.78, 0.2], [150, 0.24, 0.6, 0.26], [310, 0.24, 0.64, 0.25], [80, 0.21, 0.4, 0.32], [10, 0.21, 0.44, 0.31], [45, 0.17, 0.26, 0.3]]
  leaves.forEach(([turn, wide, tall, far], i) => {
    const [x, z] = [sin((turn * PI) / 180), cos((turn * PI) / 180)]
    const spine = [[x * 0.05, 0.0, z * 0.05], [x * 0.08, tall * 0.42, z * 0.08], [x * (0.05 + far * 0.5), tall * 0.88, z * (0.05 + far * 0.5)], [x * (0.1 + far * 1.05), tall * 0.93, z * (0.1 + far * 1.05)]]
    work.leaf('membrane', spine, [-x, 0.15, -z], {
      wide: (t) => wide * (0.32 + 0.68 * sin(min1(t * 1.25) * PI * 0.5)) * (1 - 0.55 * smooth(0.82, 1, t)),
      cup: (t) => 0.1 * t, thick: 0.03, rows: 7, across: 6,
      ridge: (t, u) => 0.022 * cos(u * PI * 3) * smooth(0.1, 0.5, t),
    }, (t, u) => ramp(mixed(i % 2 ? FLESH : SINEW), 0.2 + 0.5 * t + 0.14 * cos(u * PI * 3) + 0.14 * smooth(0.8, 1, abs(u))))
  })
  work.add('flesh', fuse(0.05, mound(0.27, 0.13, 6), ...ways(5, 0.4).map(({ x, z }) => lump([x * 0.24, 0.03, z * 0.24], [0.09, 0.08, 0.09]))), 0.034, deep)
  work.add('glow', lump([0.03, 0.17, 0.03], [0.065, 0.13, 0.065]), 0.03, shining(FIRE, [0.03, 0.26, 0.03], 0.2))
  return work.done('dragon-6')
}
const min1 = (t) => Math.min(t, 1)
/** Between flesh and sinew. */
const mixed = (colors) => colors.map((c, i) => mix(c, FLESH[i], 0.45))

/** Hairs that swept the throat, with a spark at the tip of a few of them. */
function hairs() {
  const work = new Work()
  const all = [[20, 0.02, 0.7, 0.066], [225, 0.18, 0.62, 0.06], [100, 0.2, 0.52, 0.06], [345, 0.21, 0.56, 0.06], [165, 0.25, 0.36, 0.052], [285, 0.25, 0.42, 0.052], [45, 0.26, 0.34, 0.05]]
  const stalks = all.map(([turn, far, tall, r], i) => {
    const [x, z] = [sin((turn * PI) / 180), cos((turn * PI) / 180)]
    const at = (d, y, k, side = 0) => [x * d + z * side, y, z * d - x * side, r * k]
    const bend = i % 2 ? 0.05 : -0.05
    // Those without a spark end in a closed bud.
    return { tip: at(far + 0.19, tall * 0.88, 1.05), stalk: tube([at(far, 0.02, 1.35), at(far - 0.01, tall * 0.42, 0.85, bend), at(far + 0.05, tall * 0.9, 0.62, bend * 0.4), at(far + 0.14, tall * 0.97, 0.6), at(far + 0.18, tall * 0.92, i % 2 ? 1.05 : 0.66)], 9) }
  })
  work.add('flesh', fuse(0.05, mound(0.38, 0.12, 8), ...stalks.map(({ stalk }) => stalk)), 0.027, paint(FLESH, { grain: [7, 14, 7], base: 0.36, up: 0.18, more: ([, y]) => 0.5 * smooth(0.1, 0.7, y) }))
  stalks.forEach(({ tip: [x, y, z, r] }, i) => {
    if (i % 2) return
    work.add('glow', lump([x, y - 0.03, z], [r * 1.3, r * 1.45, r * 1.3]), 0.026, shining(FIRE, [x, y + 0.03, z], 0.17))
  })
  return work.done('dragon-7')
}

/** What is left of who was here before. People walk over it. */
function bones() {
  const work = new Work()
  const long = (x, z, turn, half, r) => {
    const ends = [1, -1].flatMap((s) => [1, -1].map((c) => lump([s * half, r * 0.9, c * r * 0.85], [r * 1.25, r * 1.1, r * 1.05])))
    work.add('bone', fuse(0.03, tube([[-half, r, 0, r], [0, r * 1.1, 0.012, r * 0.7], [half, r, 0, r]], 4), ...ends), 0.022, paint(BONE, { base: 0.42, grain: [18, 9, 18] }), { at: put([x, 0, z], [0, turn, 0]) })
  }
  long(-0.17, 0.2, 28, 0.23, 0.04)
  long(-0.2, -0.13, -50, 0.19, 0.036)
  // It looks up at who plays.
  const at = put([0.16, 0.1, 0], [-34, 22, 8])
  const skull = fuse(0.035, lump([0, 0.02, -0.02], [0.13, 0.115, 0.145]), both(lump([0.065, -0.045, 0.1], [0.045, 0.035, 0.04])), brick([0, -0.075, 0.09], [0.055, 0.045, 0.05], 0.025), both(lump([0.05, 0.045, 0.1], [0.055, 0.025, 0.04])))
  const holes = [...[1, -1].map((s) => lump([s * 0.054, 0.0, 0.135], [0.036, 0.034, 0.055])), lump([0, -0.042, 0.15], [0.017, 0.026, 0.04])]
  work.add('bone', without(0.01, skull, ...holes), 0.0145, over(paint(BONE, { base: 0.62, grain: [15, 15, 15] }), fuse(0, ...holes), BLACK, 0.012), { at })
  return work.done('dragon-8')
}

/** Embers in a hollow of the flesh. */
function emberPool() {
  const work = new Work()
  const rim = tube(Array.from({ length: 11 }, (_, i) => {
    const a = (i / 10) * PI * 2
    const r = 0.355 + 0.035 * sin(a * 3 + 1)
    return [cos(a) * r, 0.01, sin(a) * r, 0.055 + 0.016 * sin(a * 5)]
  }), 20)
  work.add('flesh', rim, 0.032, deep)
  const crust = [[0.14, 0.1, 0.1, 0.4], [-0.15, -0.08, 0.11, 1.4], [0.06, -0.19, 0.075, 0.2], [-0.12, 0.17, 0.08, 2.2]]
  crust.forEach(([x, z, r, turn]) => work.add('char', brick([0, 0.024, 0], [r, 0.034, r * 0.72], 0.022), 0.03, paint(CHAR, { base: 0.5 }), { at: put([x, 0, z], [7, turn * 57, -6]) }))
  const near = ([x, z]) => crust.reduce((d, [a, b, r]) => Math.min(d, hypot(x - a, z - b) - r), 9)
  work.add('glow', lathe([[0.33, -0.04], [0.33, 0.026]], 0.004), 0.045, ([x, , z]) => ramp(FIRE, clamp(0.72 - 1.5 * hypot(x, z) + 0.7 * smooth(0.08, 0, near([x, z])) * 0.4 + 0.5 * (noise(x * 14, 3, z * 14) - 0.5))))
  return work.done('dragon-9')
}

export const deadDragon = {
  'dragon-post': post, 'dragon-arm': arm,
  'dragon-1': rib, 'dragon-2': fangs, 'dragon-3': cocoon, 'dragon-4': windpipe, 'dragon-5': eggs,
  'dragon-6': membranes, 'dragon-7': hairs, 'dragon-8': bones, 'dragon-9': emberPool,
}
