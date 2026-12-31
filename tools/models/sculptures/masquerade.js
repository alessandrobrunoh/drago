/**
 * The palace of the masks: marble nearly black, gilded edges worn by many hands, velvet in
 * deep folds, candles that melted during a feast that nobody ends.
 */
import {
  HALF, Work, along, both, board, brick, from, fuse, hex, lathe, lump, mix, moved, noise, over, paint, put, ramp, region, smooth,
  span, swollen, tones, tube, ways, without,
} from './dungeon-kit.js'

const { abs, atan2, cos, hypot, max, min, sin, PI } = Math

const MARBLE = tones(0x0d0914, 0x221a30, 0x3e3250, 0x9080a4)
const VEIN = hex(0xb09a9c)
const IVORY = tones(0x4c3a3c, 0x937f74, 0xcfbca0, 0xf8ecd0)
const GILT = tones(0x2c140e, 0x7a4318, 0xc88028, 0xffc866)
const VELVET = tones(0x20060f, 0x5c101e, 0xa4202a, 0xe25a42)
const PLUM = tones(0x170c22, 0x3a1e4c, 0x684078, 0xa878ac)
const WINE = tones(0x2a0410, 0x5a0a1c, 0x8c1428, 0xe06a5a)
const LEATHER = tones(0x20121a, 0x50303a, 0x865a50, 0xc09878)
const FLAME = tones(0xc84808, 0xff8a1a, 0xffc648, 0xfff0b0)
const SILVER = tones(0x1c2038, 0x3c4670, 0x7484b4, 0xd4e0f4)
const BLACK = () => [0.008, 0.004, 0.012]

/** A few pale veins, as wide as a finger. */
const marble = (colors = MARBLE, options = {}) => {
  const plain = paint(colors, { grain: [4, 4, 4], base: 0.44, up: 0.26, rough: 0.5, ...options })
  return (p, n) => {
    const [x, y, z] = p
    const line = abs(noise(x * 3 + y * 2 + 9, y * 3 - x, z * 3 + y) - 0.5) + 0.05 * noise(x * 11, y * 11, z * 11)
    return mix(plain(p, n), VEIN, 0.5 * smooth(0.055, 0.015, line))
  }
}
/** Old gold leaf: the shine of the metals of the game would make it white. */
const gilt = paint(GILT, { grain: [15, 15, 15], base: 0.52, up: 0.2, rough: 0.5, more: (p, n) => 0.24 * smooth(0.55, 0.95, n[1]) })
const cloth = (colors, more, base = 0.5) => paint(colors, { grain: [14, 5, 14], base, up: 0.14, rough: 0.24, more })
const wax = paint(tones(0x6a4a3a, 0xb89470, 0xe8cfa0, 0xfff2d2), { grain: [16, 7, 16], base: 0.6, up: 0.2, rough: 0.3 })

/** Edges eaten a little here and there. */
const worn = (form, by = 0.02) => swollen(form, by, (x, y, z) => by * 1.4 * (noise(x * 9, y * 9, z * 9) - 0.55))

/** A candle that melted, `tall` from its cup at `at`, with its flame. */
function candle(work, at, tall, r, seed = 0) {
  const drips = ways(4, seed).map(({ x, z, i }) => tube([[x * r * 0.7, tall * 0.96, z * r * 0.7, r * 0.42], [x * r * 1.02, tall * 0.7, z * r * 1.02, r * 0.4], [x * r * 1.1, tall * (0.42 - 0.13 * (i % 3)), z * r * 1.1, r * 0.5]], 3))
  const melted = without(r * 0.4, fuse(r * 0.4, lathe([[r * 0.95, -0.01], [r * 0.82, tall * 0.6], [r * 0.8, tall]], 0.008), ...drips), lump([r * 0.2, tall + r * 0.4, r * 0.3], [r * 0.7, r * 0.7, r * 0.7]))
  work.add('wax', melted, max(0.0135, r * 0.24), wax, { at })
  const top = from(at, put([0, tall, 0])).o
  const flame = (t, u) => ramp(FLAME, 0.95 - 0.75 * t - 0.2 * abs(u))
  for (const out of [[1, 0, 1], [1, 0, -1]]) work.leaf('glow', [[top[0], top[1] - 0.01, top[2]], [top[0] + r * 0.1, top[1] + r * 1.6, top[2]], [top[0] - r * 0.2, top[1] + r * 3.9, top[2]]], out, { wide: (t) => r * 0.95 * sin(PI * min(1, t * 0.86 + 0.14)) ** 0.8 + 0.001, thick: r * 0.7, rows: 5, across: 2 }, flame)
}

/**
 * A mask that looks along +Z, `1` from side to side: brow, nose, cheeks, and nothing behind
 * the eyes. The half one leaves the mouth free. `wide` opens the eyes, to be seen from far.
 */
function mask(work, at, size, colors, { half = false, matter = 'ivory', fine = 0.045, wide = 1 } = {}) {
  const s = size
  const at3 = ([x, y, z]) => [x * s, y * s, z * s]
  const round3 = (p, r) => lump(at3(p), at3(r))
  const limb = (...knots) => tube(knots.map(([x, y, z, r]) => [x * s, y * s, z * s, r * s]), 5)
  const shell = without(0.03 * s, round3([0, half ? 0.04 : -0.06, -0.14], half ? [0.5, 0.34, 0.33] : [0.46, 0.62, 0.36]), region((x, y, z) => z + 0.03 * s))
  const parts = [
    shell, limb([0, 0.13, 0.15, 0.05], [0, 0, 0.21, 0.06], [0, -0.1, 0.25, 0.07]), both(round3([0.075, -0.1, 0.19], [0.055, 0.045, 0.06])),
    both(limb([0.05, 0.14, 0.17, 0.045], [0.2, 0.2, 0.13, 0.05], [0.37, 0.13, 0.03, 0.03])), both(round3([0.24, -0.09, 0.08], [0.13, 0.1, 0.09])),
  ]
  if (!half) parts.push(limb([-0.11, -0.31, 0.15, 0.022], [0, -0.285, 0.2, 0.036], [0.11, -0.31, 0.15, 0.022]), limb([-0.08, -0.345, 0.155, 0.022], [0, -0.355, 0.185, 0.042], [0.08, -0.345, 0.155, 0.022]), round3([0, -0.52, 0.06], [0.13, 0.11, 0.11]))
  const eyes = both(moved(round3([0, 0, 0], [0.105 * (0.6 + 0.4 * wide), 0.05 * wide, 0.16]), put(at3([0.185, 0.045, 0.12]), [0, 12, 16])))
  const jaw = half ? [round3([0, -0.32, 0.1], [0.2, 0.17, 0.3])] : []
  const color = paint(colors, { grain: [8 / s, 8 / s, 8 / s].map((v) => v * 0.4), base: 0.62, up: 0.12, rough: 0.24, more: ([, y, z]) => 0.6 * (z / s - 0.1) + 0.1 * (y / s) })
  const lips = half || matter !== 'ivory' ? (first) => first : (first) => over(first, round3([0, -0.33, 0.18], [0.12, 0.05, 0.08]), paint(VELVET, { base: 0.55 }), 0.012 * s)
  work.add(matter, without(0.012 * s, fuse(0.055 * s, ...parts), eyes, ...jaw), fine * s, over(lips(color), eyes, BLACK, 0.02 * s), { at })
}
/** A plume that bends backwards. */
const plume = (work, at, turn, tall, wide, colors) => {
  const base = from(at, put([0, 0, 0], [0, 0, -turn]))
  const point = (y, z) => from(base, put([0, y, z])).o
  work.leaf('plain', [point(0.02, 0), point(tall * 0.5, 0.035), point(tall, -0.0)], at.z, { wide: (t) => wide * (0.35 + 0.65 * sin(min(1, t * 1.1) * PI * 0.6)) * (1 - 0.75 * smooth(0.75, 1, t)), cup: () => -0.012, thick: 0.02, rows: 7, across: 4, ridge: (t, u) => 0.012 * (1 - abs(u)) + 0.006 * cos(t * 26) * abs(u) },
    (t, u) => ramp(colors, 0.4 + 0.4 * t + 0.2 * cos(t * 26 - abs(u) * 3) * abs(u) + (abs(u) < 0.1 ? 0.2 : 0)))
}

// ---------------------------------------------------------------- walls

/** A pilaster: a sunk panel with a gilded lozenge on each side, a worked cap over it. */
function post() {
  const work = new Work()
  const shaft = without(0.012, brick([0, 0.94, 0], [0.265, 0.84, 0.265], 0.03), ...ways(4).map(({ x, z }) => brick([x * 0.27, 0.98, z * 0.27], [x ? 0.035 : 0.155, 0.56, z ? 0.035 : 0.155], 0.012)))
  const foot = fuse(0.01, worn(brick([0, 0.04, 0], [0.335, 0.13, 0.335], 0.03)), brick([0, 0.22, 0], [0.295, 0.06, 0.295], 0.045))
  work.add('stone', fuse(0.008, shaft, foot), 0.026, marble())
  for (const { a } of ways(4)) {
    const at = from(put([0, 1.0, 0], [0, 90 - (a * 180) / PI, 0]), put([0, 0, 0.245]))
    // A face looks out of the marble, and a long drop hangs from it.
    mask(work, from(at, put([0, 0.26, 0.0])), 0.34, GILT, { matter: 'gilt', fine: 0.07, wide: 1.5 })
    const drop = lathe([[0.01, -0.44], [0.05, -0.34], [0.045, -0.26], [0.014, -0.08], [0.012, 0.02]], 0.008)
    work.add('gilt', drop, 0.024, gilt, { at: from(at, put([0, 0, 0.01])) })
  }
  // The cap opens as a cup of leaves under a slab.
  const neck = swollen(lathe([[0.24, 1.66], [0.27, 1.7], [0.29, 1.8], [0.37, 1.88]], 0.012), 0.04, (x, y, z) => 0.05 * (abs(cos(atan2(z, x) * 4)) - 0.4) * smooth(1.68, 1.82, y))
  work.add('gilt', neck, 0.026, gilt)
  work.add('gilt', fuse(0.01, brick([0, 1.885, 0], [0.355, 0.035, 0.355], 0.018)), 0.028, gilt)
  // A line of gold is laid in the slab.
  const inlay = (x, y, z) => abs(max(abs(x), abs(z)) - 0.235) - 0.014
  const slab = swollen(brick([0, 1.95, 0], [0.335, 0.045, 0.335], 0.02), 0.012, (x, y, z) => -0.012 * smooth(0.012, 0, inlay(x, y, z)))
  work.add('stone', slab, 0.025, over(marble(MARBLE, { base: 0.3, up: 0.2 }), inlay, gilt, 0.012))
  // A bud, half open.
  const bud = swollen(lathe([[0.1, 1.98], [0.075, 2.02], [0.12, 2.07], [0.095, 2.14], [0.02, 2.19]], 0.01), 0.02, (x, y, z) => 0.024 * (abs(cos(atan2(z, x) * 2.5 + (y - 2) * 6)) - 0.5) * smooth(2.02, 2.06, y))
  work.add('gilt', bud, 0.02, gilt)
  return work.done('ball-post')
}

/** Velvet hangs from one pillar to the next, in front of the marble. */
function arm() {
  const work = new Work()
  // The folds are deep, and gathered under the garland.
  const fold = (u, y) => abs(cos(PI * (u * 5.6 + 0.12 * sin(y * 5) * u) + 0.0))
  const hem = (u) => 0.21 + 0.03 * cos(u * 21)
  const velvet = region((x, y, z) => {
    const u = along(x, z)
    const deep = 0.055 + 0.03 * smooth(1.3, 0.3, y)
    return max(abs(z) - 0.165 - deep * fold(u, y) - 0.02 * smooth(0.8, 0.2, y), y - 1.66, hem(u) - y) * 0.75
  }, [0, 0.18, -0.29], [1, 1.66, 0.29])
  const shade = ([x]) => -0.26 * smooth(0.38, 0.24, x)
  work.add('cloth', span(velvet), 0.025, cloth(VELVET, ([x, y, z]) => 0.55 * (fold(along(x, z), y) - 0.55) + shade([x]) - 0.12 * smooth(0.7, 0.2, y), 0.46), { x: HALF })
  // The garland over them.
  const drop = (u) => 1.27 + 1.25 * u * u
  const garland = region((x, y, z) => {
    const u = along(x, z)
    const down = (y - drop(u)) / (1.66 - drop(u))
    return max(abs(z) - 0.235 - 0.045 * abs(cos(PI * down * 2.6)) - 0.02 * (1 - 4 * u * u), y - 1.67, drop(u) - y) * 0.7
  }, [0, 1.25, -0.32], [1, 1.67, 0.32])
  work.add('cloth', span(garland), 0.024, cloth(VELVET, ([x, y, z]) => {
    const u = along(x, z)
    return 0.4 * (abs(cos(PI * ((y - drop(u)) / (1.66 - drop(u))) * 2.6)) - 0.45) + shade([x])
  }, 0.62), { x: HALF })
  const cord = region((x, y, z) => {
    const u = along(x, z)
    return hypot((y - drop(u) + 0.005) * 0.8, abs(z) - 0.27 - 0.02 * (1 - 4 * u * u)) - 0.028 - 0.01 * cos(u * 60)
  }, [0, 1.2, -0.33], [1, 1.62, 0.33])
  work.add('gilt', span(cord), 0.021, gilt, { x: HALF })
  work.add('stone', span(worn(brick([0.5, 0.05, 0], [0.7, 0.125, 0.29], 0.035))), 0.036, marble(), { x: HALF })
  // Between two gilded edges the cornice is of dark marble.
  const cornice = fuse(0.008, brick([0.5, 1.76, 0], [0.7, 0.075, 0.255], 0.02))
  work.add('stone', span(worn(cornice, 0.012)), 0.03, marble(MARBLE, { base: 0.3, up: 0.2 }), { x: HALF })
  const edge = region((x, y, z) => min(hypot(y - 1.795, abs(z) - 0.27) - 0.036, hypot(y - 1.7, abs(z) - 0.255) - 0.024) - 0.008 * cos((x - 0.5) * 50), [0, 1.66, -0.32], [1, 1.85, 0.32])
  work.add('gilt', span(edge), 0.023, gilt, { x: HALF })
  return work.done('ball-arm')
}

// ---------------------------------------------------------------- furniture that hides

/** Marble turned as a rope, with velvet that climbs in its groove. */
function column() {
  const work = new Work()
  const wave = (x, y, z) => cos(2 * atan2(z, x) - y * 7.4)
  const shaft = swollen(lathe([[0.235, 0.26], [0.225, 1.0], [0.21, 1.76]], 0.012), 0.05, (x, y, z) => 0.05 * wave(x, y, z) * smooth(0.28, 0.42, y) * smooth(1.76, 1.64, y))
  work.add('stone', shaft, 0.026, marble(IVORY, { base: 0.42, rough: 0.6, more: ([x, y, z]) => 0.24 * wave(x, y, z) + 0.12 * smooth(0.3, 1.7, y) }))
  work.add('stone', fuse(0.01, worn(brick([0, 0.03, 0], [0.39, 0.13, 0.39], 0.035)), lathe([[0.36, 0.1], [0.36, 0.2], [0.3, 0.22]], 0.012)), 0.03, marble())
  work.add('gilt', lathe([[0.29, 0.2], [0.325, 0.225], [0.325, 0.265], [0.27, 0.3]], 0.012), 0.026, gilt)
  const leaves = swollen(lathe([[0.215, 1.7], [0.24, 1.74], [0.25, 1.86], [0.335, 1.97], [0.3, 1.99]], 0.012), 0.05, (x, y, z) => 0.055 * (abs(cos(atan2(z, x) * 4)) - 0.45) * smooth(1.72, 1.9, y))
  work.add('gilt', leaves, 0.026, gilt)
  work.add('stone', worn(fuse(0.01, brick([0, 2.05, 0], [0.34, 0.055, 0.34], 0.025), lathe([[0.2, 2.08], [0.17, 2.13], [0.02, 2.15]], 0.015))), 0.028, marble(MARBLE, { base: 0.32, up: 0.2 }))
  work.add('gilt', region((x, y, z) => { const r = max(abs(x), abs(z)); return hypot(r - 0.335, y - 2.055) - 0.02 }, [-0.36, 2.03, -0.36], [0.36, 2.08, 0.36]), 0.021, gilt)
  // The ribbon follows the groove.
  const ribbon = Array.from({ length: 17 }, (_, i) => {
    const y = 0.42 + i * 0.077
    const a = y * 3.7 + PI / 2
    return [cos(a) * 0.215, y, sin(a) * 0.215, 0.05]
  })
  work.add('cloth', tube(ribbon, 36), 0.024, cloth(VELVET, ([x, y, z]) => 0.2 * cos(atan2(z, x) * 9 + y * 30), 0.6))
  const at = [0, 1.3, 0.27]
  for (const s of [1, -1]) {
    work.leaf('cloth', [[0, at[1], at[2] + 0.02], [s * 0.12, at[1] + 0.09, at[2] + 0.08], [s * 0.25, at[1] + 0.05, at[2] + 0.02]], [0, 0.2, 1], { wide: (t) => 0.03 + 0.085 * sin(t * PI * 0.72), cup: () => -0.03, thick: 0.05, rows: 5, ridge: (t, u) => 0.014 * cos(u * 7) }, (t, u) => ramp(VELVET, 0.5 + 0.3 * t + 0.12 * cos(u * 7)))
    work.leaf('cloth', [[0, at[1], at[2] + 0.01], [s * 0.07, at[1] - 0.18, at[2] + 0.05], [s * 0.12, at[1] - 0.42, at[2] + 0.02]], [0, 0, 1], { wide: (t) => 0.035 + 0.04 * t, thick: 0.03, rows: 5, ridge: (t, u) => 0.012 * cos(u * 6 + t * 5) }, (t, u) => ramp(VELVET, 0.55 - 0.2 * t + 0.12 * cos(u * 6)))
  }
  work.add('gilt', lump([0, at[1], at[2] + 0.05], [0.058, 0.062, 0.05]), 0.02, gilt)
  return work.done('ball-1')
}

/** `wine` in a cup of gold, `1` tall. */
function goblet(work, at, s, spilled = false) {
  const cup = without(0.004, lathe([[0.28 * s, 0], [0.24 * s, 0.05 * s], [0.07 * s, 0.13 * s], [0.06 * s, 0.24 * s], [0.1 * s, 0.3 * s], [0.06 * s, 0.38 * s], [0.24 * s, 0.52 * s], [0.31 * s, 0.75 * s], [0.28 * s, s]], 0.006), lathe([[0.16 * s, 0.66 * s], [0.23 * s, 0.85 * s], [0.22 * s, 1.1 * s]], 0.004))
  work.add('gilt', cup, max(0.0125, 0.055 * s), gilt, { at })
  if (!spilled) work.add('plain', lump([0, 0.88 * s, 0], [0.24 * s, 0.03 * s, 0.24 * s]), 0.06 * s, paint(WINE, { base: 0.4, up: 0.1 }), { at })
}

/** A cloth down to the ground, and what is left of the feast. */
function table() {
  const work = new Work()
  const skirt = region((x, y, z) => {
    const a = atan2(z, x)
    const open = smooth(0.7, 0, y)
    const k = abs(cos(a * 5.5 + 0.35 * sin(a * 3)))
    return max(hypot(x, z) - 0.365 - 0.05 * open - (0.075 * k - 0.02) * smooth(0.68, 0.3, y), y - 0.69) * 0.8
  }, [-0.5, -0.1, -0.5], [0.5, 0.69, 0.5])
  work.add('cloth', skirt, 0.027, cloth(VELVET, ([x, , z]) => { const a = atan2(z, x); return 0.5 * (abs(cos(a * 5.5 + 0.35 * sin(a * 3))) - 0.6) }))
  // The white cloth over it ends in points, with a tassel on each.
  const points = (a) => 0.52 + 0.14 * abs(sin(a * 3)) ** 0.8
  const linen = region((x, y, z) => {
    const a = atan2(z, x)
    return max(hypot(x, z) - 0.418 - 0.014 * cos(a * 12) * smooth(0.7, 0.55, y), y - 0.725, points(a) - y) * 0.8
  }, [-0.44, 0.5, -0.44], [0.44, 0.725, 0.44])
  work.add('linen', linen, 0.025, paint(IVORY, { base: 0.5, up: 0.24, rough: 0.3, grain: [9, 9, 9] }))
  for (const { x, z } of ways(6)) work.add('gilt', lump([x * 0.42, 0.5, z * 0.42], [0.03, 0.045, 0.03]), 0.024, gilt)
  // A cake of three floors, already cut.
  const cake = put([-0.07, 0.72, -0.08])
  work.add('gilt', lathe([[0.215, 0], [0.225, 0.02], [0.2, 0.035]], 0.006), 0.022, gilt, { at: cake })
  const slice = region((x, y, z) => max(-x + z * 0.3, -z + x * 0.1) + (y < 0.03 ? 1 : 0), [0, 0.03, 0], [0.3, 0.2, 0.3])
  const icing = (r, low, high) => swollen(lathe([[r, low], [r, high]], 0.012), 0.02, (x, y, z) => 0.024 * smooth(high - 0.07 - 0.025 * cos(atan2(z, x) * 7), high - 0.04, y))
  const body = without(0.004, fuse(0, icing(0.165, 0.04, 0.155), icing(0.11, 0.15, 0.26), icing(0.055, 0.25, 0.34)), slice)
  // Under the icing it is dark, and it is seen where the icing did not run.
  const bare = region((x, y, z) => { const a = atan2(z, x); return min(...[0.155, 0.26, 0.34].map((high) => max(y - high + 0.07 + 0.025 * cos(a * 7), high - 0.105 - y))) })
  work.add('linen', body, 0.0165, over(over(paint(IVORY, { base: 0.66, up: 0.2 }), bare, paint(WINE, { base: 0.5 }), 0.008), region((x, y, z) => max(slice(x, y, z) - 0.006, y - 0.13)), paint(LEATHER, { base: 0.55 }), 0.006), { at: cake })
  work.add('plain', fuse(0, lump([0, 0.385, 0], [0.036, 0.036, 0.036]), ...ways(5, 0.4).map(({ x, z }) => lump([x * 0.128, 0.185, z * 0.128], [0.022, 0.022, 0.022]))), 0.016, paint(WINE, { base: 0.6 }), { at: cake })
  goblet(work, put([0.24, 0.725, 0.12]), 0.22)
  goblet(work, put([0.02, 0.725, 0.27]), 0.19)
  candle(work, put([0.21, 0.725, -0.17]), 0.15, 0.034, 1)
  return work.done('ball-2')
}

/** As tall as a person. What it shows is not always who stands there. */
function mirror() {
  const work = new Work()
  const at = put([0, 1.08, 0], [-7, 0, 0])
  const egg = (x, y) => (hypot(x / 0.35, y / 0.74) - 1) * 0.42
  const frame = region((x, y, z) => {
    const a = atan2(y / 0.74, x / 0.35)
    const d = egg(x, y) - 0.03
    // A thick moulding, carved in leaves that follow one another.
    return max(hypot(d, z) - 0.062 - 0.018 * cos(a * 14 + d * 40), -0.05 - z) * 0.8
  }, [-0.48, -0.86, -0.08], [0.48, 0.86, 0.09])
  const scrolls = both(fuse(0.02, tube([[0, 0.83, 0, 0.07], [0.13, 0.9, 0, 0.058], [0.24, 0.84, 0, 0.045], [0.24, 0.75, 0.02, 0.035], [0.18, 0.76, 0.03, 0.026]], 10), tube([[0.34, 0.24, 0, 0.05], [0.45, 0.32, 0, 0.04], [0.46, 0.42, 0.01, 0.03], [0.4, 0.42, 0.02, 0.022]], 8), tube([[0.3, -0.42, 0, 0.05], [0.42, -0.42, 0, 0.04], [0.45, -0.32, 0.01, 0.028], [0.39, -0.3, 0.02, 0.02]], 8)))
  const crown = fuse(0.02, ...[-0.5, 0, 0.5].map((a) => tube([[sin(a) * 0.05, 0.86, 0, 0.045], [sin(a) * 0.17, 0.86 + cos(a) * 0.1, 0, 0.04], [sin(a) * 0.24, 0.86 + cos(a) * 0.17, 0, 0.012]], 5)))
  work.add('gilt', fuse(0.02, frame, scrolls, crown), 0.0245, gilt, { at })
  const glass = region((x, y, z) => max(egg(x, y) + 0.01, abs(z) - 0.018), [-0.37, -0.75, -0.02], [0.37, 0.75, 0.02])
  const gleam = (x, y) => min(abs(y - 0.55 * x - 0.44) - 0.055, abs(y - 0.55 * x + 0.46) - 0.028, abs(y - 0.55 * x + 0.55) - 0.012)
  work.add('metal', glass, 0.034, over((p) => ramp(SILVER, 0.16 + 0.42 * smooth(-0.7, 0.7, p[1]) + 0.2 * (noise(p[0] * 5, p[1] * 3, 1) - 0.5) + 0.12 * smooth(-0.12, 0, egg(p[0], p[1]))), gleam, () => ramp(SILVER, 0.85), 0.012), { at })
  // A white face comes out of it.
  mask(work, from(at, put([0, 0, 0.0], [0, 0, 5])), 0.4, IVORY)
  work.add('plain', lump([0, 0.89, 0.055], [0.05, 0.065, 0.04]), 0.018, paint(WINE, { base: 0.66, up: 0.3 }), { at })
  const legs = both(fuse(0.02, tube([[0.31, 0.5, -0.03, 0.05], [0.4, 0.28, 0, 0.06], [0.37, 0.09, 0.1, 0.056], [0.44, 0.03, 0.2, 0.052], [0.44, 0.1, 0.24, 0.03]], 12), tube([[0.33, 0.4, -0.04, 0.05], [0.38, 0.16, -0.18, 0.045], [0.4, 0.0, -0.28, 0.05]], 7)))
  work.add('gilt', fuse(0.02, legs, tube([[-0.38, 0.26, -0.02, 0.035], [0, 0.21, -0.02, 0.045], [0.38, 0.26, -0.02, 0.035]], 6)), 0.026, paint(GILT, { base: 0.42, up: 0.24, grain: [15, 15, 15] }))
  // A cloth that covered it slid to a side.
  work.leaf('cloth', [[-0.3, 1.86, -0.04], [-0.44, 1.7, 0.05], [-0.49, 1.2, 0.05], [-0.46, 0.7, 0.13], [-0.5, 0.34, 0.12]], [-0.35, 0, 1], { wide: (t) => 0.08 + 0.05 * t, thick: 0.05, rows: 10, across: 6, ridge: (t, u) => 0.032 * cos(u * 8 + t * 2) }, (t, u) => ramp(PLUM, 0.5 + 0.28 * cos(u * 8 + t * 2) - 0.1 * t))
  return work.done('ball-3')
}

/** Wax ran down from its arms. */
function candelabrum() {
  const work = new Work()
  const legs = ways(3, PI / 2).map(({ x, z }) => tube([[x * 0.02, 0.28, z * 0.02, 0.06], [x * 0.16, 0.24, z * 0.16, 0.055], [x * 0.28, 0.08, z * 0.28, 0.048], [x * 0.38, 0.04, z * 0.38, 0.06], [x * 0.41, 0.1, z * 0.41, 0.03]], 9))
  const stem = lathe([[0.05, 0.12], [0.1, 0.2], [0.05, 0.32], [0.04, 0.55], [0.1, 0.66], [0.105, 0.72], [0.045, 0.82], [0.036, 1.05], [0.08, 1.14], [0.045, 1.22], [0.04, 1.34], [0.115, 1.42], [0.11, 1.45]], 0.012)
  const twist = swollen(stem, 0.015, (x, y, z) => 0.014 * cos(atan2(z, x) * 3 + y * 16) * smooth(0.3, 0.36, y) * smooth(1.1, 1.04, y))
  const arms = ways(4, PI / 4).map(({ x, z }) => tube([[x * 0.03, 1.12, z * 0.03, 0.045], [x * 0.16, 0.98, z * 0.16, 0.04], [x * 0.3, 1.02, z * 0.3, 0.038], [x * 0.34, 1.2, z * 0.34, 0.032], [x * 0.33, 1.32, z * 0.33, 0.034]], 10))
  const curls = ways(4, PI / 4).map(({ x, z }) => tube([[x * 0.14, 0.99, z * 0.14, 0.03], [x * 0.16, 1.12, z * 0.16, 0.026], [x * 0.24, 1.14, z * 0.24, 0.02], [x * 0.24, 1.08, z * 0.24, 0.015]], 6))
  const cups = ways(4, PI / 4).map(({ x, z }) => lathe([[0.03, 1.28], [0.095, 1.34], [0.1, 1.365], [0.06, 1.37]], 0.008, [x * 0.33, z * 0.33]))
  work.add('gilt', fuse(0.022, twist, ...legs, ...arms, ...curls, ...cups), 0.0225, gilt)
  ways(4, PI / 4).forEach(({ x, z, i }) => {
    candle(work, put([x * 0.33, 1.365, z * 0.33]), [0.17, 0.11, 0.2, 0.14][i], 0.05, i)
    // What ran over the cup hangs under it.
    if (i % 2 === 0) work.add('wax', fuse(0.02, lump([x * 0.36, 1.36, z * 0.36], [0.075, 0.03, 0.075]), tube([[x * 0.4, 1.36, z * 0.4, 0.03], [x * 0.425, 1.28, z * 0.425, 0.026], [x * 0.42, 1.18, z * 0.42, 0.015]], 4)), 0.019, wax)
  })
  candle(work, put([0, 1.44, 0]), 0.22, 0.06, 2)
  work.add('wax', fuse(0.03, lump([0.03, 1.44, 0.04], [0.11, 0.035, 0.1]), tube([[0.09, 1.43, 0.06, 0.03], [0.11, 1.33, 0.07, 0.022]], 3), lump([0.12, 0.0, 0.2], [0.12, 0.022, 0.1])), 0.023, wax)
  return work.done('ball-4')
}

/** Empty: whoever sat there is dancing. */
function armchair() {
  const work = new Work()
  const legs = both(fuse(0.02, tube([[0.27, 0.3, 0.24, 0.06], [0.3, 0.16, 0.28, 0.05], [0.27, 0.02, 0.27, 0.045], [0.31, 0.02, 0.32, 0.04]], 7), tube([[0.26, 0.28, -0.22, 0.05], [0.28, -0.02, -0.27, 0.042]], 3)))
  const rail = swollen(brick([0, 0.27, 0.01], [0.33, 0.065, 0.29], 0.03), 0.02, (x, y, z) => 0.014 * cos((abs(z) > 0.25 ? x : z) * 38))
  const arms = both(fuse(0.02, tube([[0.3, 0.28, 0.2, 0.045], [0.33, 0.44, 0.17, 0.038], [0.32, 0.58, 0.22, 0.045]], 5), tube([[0.3, 0.72, -0.24, 0.055], [0.335, 0.66, -0.02, 0.05], [0.335, 0.61, 0.2, 0.056], [0.34, 0.56, 0.29, 0.06], [0.33, 0.48, 0.28, 0.035]], 12)))
  work.add('gilt', fuse(0.02, legs, rail, arms), 0.026, gilt)
  const dent = lump([0.02, 0.64, 0.06], [0.2, 0.13, 0.19])
  work.add('cloth', without(0.05, swollen(brick([0, 0.41, 0.03], [0.285, 0.105, 0.27], 0.075), 0.02, (x, y, z) => 0.02 * cos(atan2(z, x) * 9) * smooth(0.12, 0.26, hypot(x, z))), dent), 0.026, cloth(VELVET, ([x, , z]) => 0.1 * cos(atan2(z, x) * 9), 0.56))
  work.add('cloth', both(brick([0.325, 0.68, -0.01], [0.05, 0.035, 0.13], 0.03)), 0.026, cloth(VELVET, undefined, 0.5))
  // A tall back, as a shield with a crown.
  const back = put([0, 0.42, -0.24], [-9, 0, 0])
  const line = [[-0.27, 0], [0.27, 0], [0.31, 0.3], [0.36, 0.62], [0.31, 0.84], [0.17, 0.9], [0.1, 0.99], [0, 1.03], [-0.1, 0.99], [-0.17, 0.9], [-0.31, 0.84], [-0.36, 0.62], [-0.31, 0.3]]
  const shield = board(line, 0.062, 0.035)
  const inner = board(line.map(([x, y]) => [x * 0.76, 0.47 + (y - 0.47) * 0.8]), 0.12, 0.03)
  const horns = both(fuse(0.02, tube([[0.3, 0.8, 0, 0.05], [0.37, 0.9, 0, 0.045], [0.33, 0.97, 0.01, 0.03], [0.28, 0.93, 0.02, 0.02]], 8), tube([[0.12, 0.95, 0.02, 0.045], [0.05, 1.05, 0.02, 0.05], [0, 1.1, 0.02, 0.055]], 5)))
  work.add('gilt', fuse(0.02, without(0.02, shield, inner), horns), 0.025, gilt, { at: back })
  // Stuffed, and held by buttons: folds go from one to the other.
  const knobs = [[0, 0.72], [0.13, 0.55], [-0.13, 0.55], [0, 0.38], [0.13, 0.2], [-0.13, 0.2]]
  const deep = (x, y) => knobs.reduce((d, [a, b]) => min(d, hypot(x - a, y - b)), 9)
  const quilt = (x, y) => min(abs(((x / 0.13 + y / 0.17 + 0.235 + 40) % 2) - 1), abs(((x / 0.13 - y / 0.17 - 0.235 + 40) % 2) - 1))
  const stuffed = region((x, y, z) => {
    const d = board1(x, y)
    return max(d, abs(z) - 0.085 - 0.05 * smooth(0, 0.14, -d) + 0.05 * smooth(0.11, 0.02, deep(x, y)) + 0.022 * smooth(0.3, 0, quilt(x, y)) * smooth(0.01, 0.08, -d)) * 0.8
  }, [-0.3, 0.05, -0.14], [0.3, 0.95, 0.15])
  const flat = board(line.map(([x, y]) => [x * 0.79, 0.47 + (y - 0.47) * 0.83]), 5, 0.02)
  const board1 = (x, y) => flat(x, y, 0)
  work.add('cloth', stuffed, 0.023, cloth(VELVET, ([x, y]) => 0.35 * (smooth(0, 0.5, quilt(x, y)) - 0.6), 0.6), { at: back })
  for (const [x, y] of knobs.slice(0, 4)) work.add('gilt', lump([x, y, 0.09], [0.026, 0.026, 0.022]), 0.016, gilt, { at: back })
  work.add('plain', lump([0, 1.09, 0.06], [0.045, 0.055, 0.035]), 0.018, paint(PLUM, { base: 0.75, up: 0.3 }), { at: back })
  mask(work, put([0.03, 0.56, 0.1], [-62, 14, 0]), 0.36, IVORY, { half: true })
  return work.done('ball-5')
}

// ---------------------------------------------------------------- what people walk through

/** Low heaps to walk through. */
function cushions() {
  const work = new Work()
  const cushion = (at, half, thick, colors, trim) => {
    const body = region((x, y, z) => {
      const [a, b] = [abs(x) / half, abs(z) / half]
      const far = max(a, b)
      // Four corners that come out, sides that go in, and creases towards the button.
      const wide = half * (0.88 + 0.13 * smooth(0.5, 1, min(a, b) / (far || 1)))
      const high = thick * max(0, 1 - (max(abs(x), abs(z)) / wide) ** 3) ** 0.55
      const middle = hypot(x, z) / half
      return max((abs(y) - high * (1 - 0.42 * smooth(0.3, 0, middle)) - 0.012 * cos(atan2(z, x) * 8) * smooth(0.1, 0.4, middle) * smooth(1, 0.6, middle)) * 0.6, far * half - wide)
    }, [-half * 1.05, -thick, -half * 1.05], [half * 1.05, thick, half * 1.05])
    work.add('cloth', body, 0.025, cloth(colors, ([x, , z]) => 0.16 * cos(atan2(z, x) * 8) + 0.2 * smooth(0, half, hypot(x, z)) - 0.1, 0.52), { at })
    const cord = [[-1, -1], [0, -0.88], [1, -1], [0.88, 0], [1, 1], [0, 0.88], [-1, 1], [-0.88, 0], [-1, -1]].map(([x, z]) => [...from(at, put([x * half, 0, z * half])).o, 0.015])
    work.rope('gilt', cord, trim, { sides: 4, rows: 16 })
    for (const [x, z] of [[1, 1], [1, -1], [-1, 1], [-1, -1]]) work.add('gilt', lump([x * half * 1.06, 0, z * half * 1.06], [0.036, 0.034, 0.036]), 0.026, trim, { at })
    work.add('gilt', lump([0, thick * 0.6, 0], [0.034, 0.024, 0.034]), 0.02, trim, { at })
  }
  cushion(put([-0.18, 0.09, -0.15], [0, 12, 0]), 0.2, 0.1, PLUM, gilt)
  cushion(put([0.21, 0.085, -0.02], [0, -24, -4]), 0.19, 0.095, tones(0x2e1a12, 0x6e4420, 0xb07c38, 0xe8bc74), paint(VELVET, { base: 0.6 }))
  cushion(put([-0.07, 0.085, 0.25], [4, 38, 0]), 0.18, 0.09, tones(0x1a2030, 0x30485a, 0x557c84, 0x98bcb4), gilt)
  cushion(put([0.0, 0.245, 0.01], [12, 30, 8]), 0.19, 0.1, VELVET, gilt)
  return work.done('ball-6')
}

/** What was drunk, and who did not carry it back. */
function goblets() {
  const work = new Work()
  const tray = put([-0.08, 0, -0.08])
  work.add('gilt', without(0.006, swollen(lathe([[0.26, 0], [0.34, 0.03], [0.345, 0.055]], 0.008), 0.015, (x, y, z) => 0.014 * cos(atan2(z, x) * 10) * smooth(0.24, 0.33, hypot(x, z))), lathe([[0.25, 0.03], [0.3, 0.05], [0.3, 0.2]], 0.006)), 0.023, paint(GILT, { base: 0.42, up: 0.24, grain: [12, 12, 12] }), { at: tray })
  const bottle = from(tray, put([-0.1, 0.03, -0.09]))
  work.add('plain', lathe([[0.115, 0], [0.13, 0.05], [0.125, 0.22], [0.05, 0.34], [0.042, 0.45], [0.055, 0.46], [0.055, 0.485]], 0.008), 0.019, paint(tones(0x0e1a16, 0x1e3a30, 0x3c6850, 0x9cc4a0), { base: 0.45, up: 0.3 }), { at: bottle })
  work.add('wax', fuse(0.02, lathe([[0.05, 0.44], [0.058, 0.52], [0.045, 0.545]], 0.008), tube([[0.045, 0.46, 0.03, 0.02], [0.052, 0.36, 0.036, 0.016]], 3), tube([[-0.02, 0.46, 0.05, 0.02], [-0.02, 0.4, 0.056, 0.016]], 2)), 0.0155, paint(WINE, { base: 0.62 }), { at: bottle })
  work.add('linen', region((x, y, z) => max(abs(hypot(x, z) - 0.136) - 0.01, abs(y - 0.14) - 0.06, abs(x) - 0.09, -z), [-0.1, 0.07, 0.05], [0.1, 0.21, 0.15]), 0.018, paint(IVORY, { base: 0.6 }), { at: bottle })
  goblet(work, from(tray, put([0.15, 0.03, -0.06])), 0.32)
  goblet(work, from(tray, put([-0.02, 0.03, 0.17])), 0.28)
  // One fell, with its wine.
  const pool = region((x, y, z) => max(hypot(x - 0.31, (z - 0.31) * 1.1) - 0.125 - 0.03 * sin(atan2(z - 0.31, x - 0.31) * 3), abs(y) - 0.014), [0.14, -0.014, 0.14], [0.48, 0.014, 0.48])
  work.add('plain', pool, 0.035, paint(WINE, { base: 0.35, up: 0.1 }))
  goblet(work, from(put([0.3, 0.078, 0.02], [0, 8, 0]), put([0, 0, 0], [84, 0, 0])), 0.27, true)
  return work.done('ball-7')
}

/** Flat on the ground, with the feathers of who wore them. */
function masks() {
  const work = new Work()
  const gold = from(put([-0.15, 0.045, 0.2], [0, 48, 0]), put([0, 0, 0], [-80, 0, 0]))
  for (const [turn, tall, colors] of [[-42, 0.3, PLUM], [-15, 0.37, VELVET], [16, 0.36, VELVET], [42, 0.3, PLUM]]) plume(work, from(gold, put([turn * 0.0018, 0.07, -0.02])), turn, tall, 0.058, colors)
  mask(work, gold, 0.4, GILT, { half: true })
  mask(work, from(put([0.2, 0.05, -0.1], [0, 22, 0]), put([0, 0, 0], [-76, 0, 0])), 0.36, IVORY)
  return work.done('ball-8')
}

/** Paper, thinly spread: large pieces, and few. */
function confetti() {
  const work = new Work()
  const colors = [VELVET, GILT, PLUM, tones(0x5a3a40, 0x946068, 0xc89490, 0xf0cfc0), PLUM, GILT, VELVET, tones(0x3a4458, 0x5c7088, 0x90a8b4, 0xc8dcd8), VELVET]
  ;[[-0.05, 0.02], [0.2, -0.05], [-0.26, 0.1], [0.05, -0.27], [0.28, 0.19], [-0.24, -0.2], [0.03, 0.3], [-0.38, -0.06], [0.33, -0.26]].forEach(([x, z], i) => {
    const a = i * 1.35
    const [c, s] = [cos(a), sin(a)]
    // Each one bent as it fell.
    work.leaf('paper', [[x - c * 0.07, 0.012, z - s * 0.07], [x, 0.034 + 0.01 * (i % 3), z], [x + c * 0.07, 0.014, z + s * 0.07]], [0, 1, 0], { wide: i % 2 ? (t) => 0.056 * (1 - t) + 0.004 : () => 0.045, thick: 0.01, rows: 2, across: 2 }, (t) => ramp(colors[i], 0.5 + 0.35 * t))
  })
  for (const [x, z, turn, tone] of [[-0.14, 0.24, 0.4, VELVET], [0.14, -0.14, 3.5, GILT]]) {
    const [c, s] = [cos(turn), sin(turn)]
    const curl = Array.from({ length: 7 }, (_, i) => {
      const [a, b] = [-0.2 + i * 0.066, i % 2 ? 0.045 : -0.045]
      return [x + c * a - s * b, 0.02 + 0.02 * (i % 2), z + s * a + c * b]
    })
    work.leaf('paper', curl, [0, 1, 0], { wide: () => 0.026, thick: 0.01, rows: 12, across: 2 }, (t) => ramp(tone, 0.6 + 0.25 * cos(t * 19)))
  }
  return work.done('ball-9')
}

export const masquerade = {
  'ball-post': post, 'ball-arm': arm,
  'ball-1': column, 'ball-2': table, 'ball-3': mirror, 'ball-4': candelabrum, 'ball-5': armchair,
  'ball-6': cushions, 'ball-7': goblets, 'ball-8': masks, 'ball-9': confetti,
}
