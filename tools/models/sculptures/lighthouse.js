/**
 * The tower of the light that went out: wet stone eaten by the sea, planks swollen by the
 * water, bronze gone green, barnacles and weed, and lamps that still hold some oil.
 */
import {
  HALF, Work, add, along, blocks, both, brick, board, from, fuse, hex, lathe, lump, masonry, mix, moved, noise, onto, outside, over, paint, put,
  ramp, region, shining, smooth, span, swollen, tones, tube, ways, without,
} from './dungeon-kit.js'

const { abs, atan2, cos, hypot, max, min, round, sin, PI } = Math

const STONE = tones(0x111826, 0x283a4e, 0x527082, 0xa4c0bc)
const PALE = tones(0x1e2734, 0x465a6a, 0x80969c, 0xc8d4c8)
const WEED = tones(0x0d1a18, 0x1e3a2e, 0x47683a, 0x8aa04c)
const TIMBER = tones(0x17161e, 0x37343a, 0x665a54, 0xa8967e)
const BRONZE = tones(0x1e1818, 0x5e4026, 0xaa7834, 0xecc67c)
const GREEN = tones(0x1a2c2c, 0x34645a, 0x64a08a, 0xa8d4b8)
const RUST = tones(0x15121a, 0x2e2428, 0x523630, 0x94603e)
const ROPE = tones(0x32241f, 0x74583a, 0xb4905e, 0xe4cc96)
const SHELL = tones(0x4c4a50, 0x908e88, 0xcec8b0, 0xf4ecd0)
const WOOL = tones(0x3c4256, 0x767c90, 0xb0b2b8, 0xece6d8)
const GLASS = tones(0x164050, 0x347a88, 0x7cc0bc, 0xd8f4dc)
const LIGHT = tones(0x6a2c08, 0xc86410, 0xffa62c, 0xffd86a, 0xfff6c8)
const DARK = () => [0.006, 0.008, 0.016]

/** Wet and green near the ground, and wherever the water ran down. */
const damp = (colors, high = 0.42) => over(
  paint(colors, { grain: [6, 5, 6], base: 0.5, up: 0.24, rough: 0.5, more: ([x, y, z]) => -0.3 * smooth(0.62, 0.86, noise(x * 9, y * 0.8, z * 9)) }),
  (x, y, z) => 0.1 * (y - high - 0.55 * (noise(x * 5, 1, z * 5) - 0.45)), paint(WEED, { base: 0.4, up: 0.3 }), 0.014)
/** Gone green in its hollows. */
const bronze = (colors = BRONZE) => over(paint(colors, { grain: [12, 12, 12], base: 0.55, up: 0.24 }), (x, y, z) => 0.1 * (0.46 - noise(x * 7 + 4, y * 7, z * 7)), paint(GREEN, { base: 0.5 }), 0.012)
const rust = paint(RUST, { grain: [14, 14, 14], base: 0.5, up: 0.24, rough: 0.8 })
/** Long fibres along one of the axes. */
const planks = (axis, base = 0.5) => paint(TIMBER, { grain: [0, 1, 2].map((i) => (i === axis ? 2 : 18)), base, up: 0.26, rough: 0.7 })
const grain = (v, w) => 0.016 * (noise(v * 26, w * 26, 1) - 0.5)

/** Barnacles where they hold best: `[place, size]`, on the shape under them. */
function barnacles(work, form, spots) {
  spots.forEach(([p, r], i) => {
    const at = onto(form, p, [0.3, 1, 0.2], -0.008)
    const rings = [[1, 0], [0.84, 0.42], [0.56, 0.8], [0.34, 0.74], [0.2, 0.4]].map(([wide, high], k) =>
      ways(6, i).map(({ x, z }, j) => outside(at, [x * wide * r * (j % 2 && k < 3 ? 0.86 : 1), z * wide * r, high * r])))
    work.statue.loft('shell', rings, (t, v) => (t > 0.8 ? DARK() : ramp(SHELL, 0.25 + 0.6 * t + (round(v * 6) % 2 ? 0.12 : -0.08))))
  })
}
/** Weed that hangs from `p`, over what is under it. */
function weed(work, p, out, long, wide) {
  const side = [out[2], 0, -out[0]]
  for (const [k, s] of [[1, 0], [0.72, 1], [0.55, -1]]) {
    const at = (down, off, slide) => [p[0] + out[0] * off + side[0] * (s * wide * 1.1 + slide), p[1] - down * long * k, p[2] + out[2] * off + side[2] * (s * wide * 1.1 + slide)]
    work.leaf('weed', [at(-0.02, -0.04, 0), at(0.06, 0.02, 0), at(0.5, 0.035, 0.03 * (s || 1)), at(1, 0.02, -0.01)], out, { wide: (t) => wide * (0.75 + 0.35 * sin(t * 9)) * (1 - 0.75 * t ** 3), thick: 0.018, rows: 5, across: 2 }, (t) => ramp(WEED, 0.72 - 0.45 * t))
  }
}
/** A nail with a round head. */
const rivet = (work, matter, p, out, r, color) => work.statue.dome(matter, { o: p, ...turnedTo(out) }, r, r * 0.7, color, { sides: 6, rows: 2 })
const turnedTo = (z) => {
  const y = abs(z[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]
  return { x: [y[1] * z[2] - y[2] * z[1], y[2] * z[0] - y[0] * z[2], y[0] * z[1] - y[1] * z[0]], y, z }
}

// ---------------------------------------------------------------- walls

/** A pier of large blocks, held by a band of bronze. */
function post() {
  const work = new Work()
  const shaft = swollen(brick([0, 0.95, 0], [0.265, 0.82, 0.265], 0.045), 0.04, (x, y, z) => blocks(masonry((abs(x) > abs(z) ? z * Math.sign(x) : -x * Math.sign(z)) + 0.27, y - 0.2, 0.31, 0.36), 0.036))
  const foot = without(0.03, swollen(brick([0, 0.06, 0], [0.33, 0.18, 0.33], 0.045), 0.02, (x, y, z) => 0.03 * (noise(x * 7, y * 7, z * 7) - 0.5)), lump([0.34, 0.26, 0.3], [0.1, 0.08, 0.12]), lump([-0.33, 0.24, -0.1], [0.06, 0.07, 0.1]))
  work.add('stone', fuse(0.02, shaft, foot), 0.026, damp(STONE))
  const band = brick([0, 1.44, 0], [0.31, 0.062, 0.31], 0.02)
  work.add('bronze', band, 0.03, bronze())
  for (const { x, z } of ways(4)) for (const s of [0.17, -0.17]) rivet(work, 'bronze', [x * 0.31 + z * s, 1.44, z * 0.31 + x * s], [x, 0, z], 0.036, () => ramp(BRONZE, 0.85))
  // The slab on top split long ago, a corner of it is gone, and half of another lies on it.
  const slab = without(0.02, brick([0, 1.82, 0], [0.345, 0.1, 0.345], 0.05), tube([[-0.4, 1.93, 0.02, 0.03], [-0.1, 1.92, 0.1, 0.022], [0.08, 1.93, 0.04, 0.026], [0.4, 1.92, 0.16, 0.03]], 8), lump([0.36, 1.92, -0.33], [0.15, 0.13, 0.12]), lump([-0.36, 1.95, 0.2], [0.07, 0.08, 0.11]))
  const upper = moved(without(0.02, brick([0, 0, 0], [0.24, 0.055, 0.14], 0.035), lump([-0.24, 0.05, 0.13], [0.1, 0.08, 0.08])), put([-0.06, 1.955, -0.14], [3, 14, -2]))
  const moss = (x, y, z) => 0.1 * (0.6 - noise(x * 6 + 2, 1, z * 6 + 8)) + (y > 1.9 ? 0 : 0.03)
  work.add('stone', swollen(fuse(0.008, slab, upper), 0.015, (x, y, z) => 0.028 * (noise(x * 8, y * 8, z * 8) - 0.5)), 0.026, over(paint(PALE, { grain: [6, 6, 6], base: 0.3, up: 0.24 }), moss, paint(WEED, { base: 0.4, up: 0.3 }), 0.012))
  barnacles(work, foot, [[[0.3, 0.2, 0.36], 0.055], [[0.2, 0.12, 0.4], 0.07], [[0.36, 0.14, 0.14], 0.05], [[-0.36, 0.12, 0.2], 0.065]])
  barnacles(work, shaft, [[[0.14, 0.42, 0.3], 0.05], [[-0.3, 0.38, 0.14], 0.05]])
  weed(work, [-0.05, 1.9, 0.355], [0, 0, 1], 0.42, 0.055)
  return work.done('tower-post')
}

/** Courses of stone under a beam taken from a ship. */
function arm() {
  const work = new Work()
  const wall = region((x, y, z) => {
    const cell = masonry(along(x, z) + 0.2, y - 0.17, 0.295, 0.44)
    const [a, b] = [abs(z) - 0.225 - blocks(cell, 0.034) - 0.05 * smooth(0.2, 0.14, y), y - 1.68]
    return max(a, b) * 0.85
  }, [0, -0.1, -0.3], [1, 1.68, 0.3])
  const dark = ([x]) => -0.26 * smooth(0.38, 0.24, x)
  work.add('stone', span(wall), 0.027, over(paint(STONE, { grain: [5, 5, 5], base: 0.5, up: 0.2, more: ([x, y, z]) => dark([x]) + 0.5 * (masonry(along(x, z) + 0.2, y - 0.17, 0.295, 0.44).id - 0.5) }),
    (x, y, z) => 0.1 * (y - 0.4 - 0.5 * (noise(x * 5, 1, z * 5) - 0.45)), paint(WEED, { base: 0.36, up: 0.3 }), 0.014), { x: HALF })
  // Swollen by the water, it is split along its fibres.
  const beam = swollen(brick([0.5, 1.75, 0], [0.7, 0.115, 0.285], 0.05), 0.03, (x, y, z) => {
    const v = abs(z)
    return 0.05 * (0.5 - abs(noise(3, y * 9, v * 11) - 0.5) * 2) - 0.045 * smooth(0.035, 0, abs(v - 0.1 - 0.018 * cos((x - 0.5) * 11))) + grain(y, v)
  })
  work.add('wood', span(beam), 0.024, planks(0, 0.5), { x: HALF })
  const strap = brick([0.37, 1.745, 0], [0.042, 0.14, 0.312], 0.022)
  work.add('rust', strap, 0.026, rust)
  for (const z of [0.18, -0.18]) rivet(work, 'rust', [0.37, 1.88, z], [0, 1, 0], 0.034, () => ramp(RUST, 0.85))
  barnacles(work, wall, [[[0.44, 0.26, 0.3], 0.052], [[0.34, 0.14, 0.32], 0.066], [[0.42, 0.1, -0.32], 0.06]])
  return work.done('tower-arm')
}

// ---------------------------------------------------------------- furniture that hides

/** One link of a chain, longer than wide, along x. */
const link = (long, wide, thick) => tube(Array.from({ length: 9 }, (_, i) => {
  const a = (i / 8) * PI * 2
  return [cos(a) * long, sin(a) * wide, 0, thick]
}), 10)

/** A column with a lamp in a niche, and the chain of the great light around it. */
function column() {
  const work = new Work()
  const shaft = swollen(lathe([[0.36, 0.1], [0.345, 0.26], [0.275, 0.38], [0.245, 1], [0.255, 1.62], [0.31, 1.78], [0.32, 1.86]], 0.02), 0.04, (x, y, z) => blocks(masonry(atan2(z, x) * 0.27 + 2, y - 0.05, 0.3, 0.424), 0.03) * smooth(0.3, 0.4, y))
  const foot = without(0.03, brick([0, 0.05, 0], [0.4, 0.14, 0.4], 0.045), lump([0.42, 0.2, 0.36], [0.13, 0.12, 0.12]), lump([-0.42, 0.18, 0.1], [0.08, 0.08, 0.12]))
  const niche = region((x, y, z) => max(hypot(x, max(y - 1.3, 0)) - 0.105, 1.08 - y, 0.05 - z), [-0.12, 1.05, 0.05], [0.12, 1.42, 0.5])
  const frame = region((x, y, z) => max(abs(hypot(x, max(y - 1.3, 0)) - 0.13) - 0.03, 1.02 - y, abs(z - 0.24) - 0.055), [-0.17, 1.02, 0.18], [0.17, 1.47, 0.3])
  const sill = brick([0, 1.03, 0.25], [0.19, 0.038, 0.07], 0.018)
  work.add('stone', without(0.015, fuse(0.025, shaft, foot, frame, sill), niche), 0.025, damp(STONE, 0.36))
  work.add('glow', lump([0, 1.21, 0.15], [0.075, 0.13, 0.07]), 0.026, shining(LIGHT, [0, 1.2, 0.2], 0.17, 0.1))
  const cap = without(0.03, brick([0, 1.95, 0], [0.35, 0.095, 0.35], 0.045), lathe([[0.245, 2.0], [0.245, 2.1]], 0.016), lump([-0.36, 2.06, 0.34], [0.16, 0.12, 0.12]), lump([0.37, 2.05, -0.1], [0.06, 0.06, 0.1]))
  work.add('stone', fuse(0.02, cap, lathe([[0.2, 2.0], [0.17, 2.1], [0.03, 2.13]], 0.02)), 0.028, paint(PALE, { grain: [6, 6, 6], base: 0.42, up: 0.26 }))
  work.add('bronze', lathe([[0.27, 1.6], [0.305, 1.62], [0.305, 1.68], [0.27, 1.7]], 0.012), 0.024, bronze())
  const count = 11
  for (let i = 0; i < count; i++) {
    const a = -0.35 + (i / count) * PI * 2
    const y = 0.8 - 0.2 * sin(a)
    const r = 0.3
    work.add('rust', link(0.1, 0.056, 0.029), 0.024, rust, { at: from(put([sin(a) * r, y, cos(a) * r], [0, (a * 180) / PI, 0]), put([0, 0, 0], [i % 2 ? 68 : 8, 0, 38 * cos(a) * -1])) })
  }
  barnacles(work, foot, [[[0.2, 0.2, 0.44], 0.07], [[0.32, 0.12, 0.44], 0.055], [[0.44, 0.12, 0.2], 0.07], [[-0.14, 0.14, 0.44], 0.05]])
  weed(work, [-0.18, 2.03, 0.355], [0, 0, 1], 0.4, 0.05)
  weed(work, [0.355, 2.03, 0.12], [1, 0, 0], 0.5, 0.055)
  return work.done('light-1')
}

/** Staves that bulge between their hoops. `at` is the middle of its bottom. */
function barrel(work, at, r, tall, { open = false, broken = false } = {}) {
  const profile = [[r * 0.78, 0], [r * 0.95, tall * 0.25], [r, tall * 0.5], [r * 0.95, tall * 0.75], [r * 0.8, tall]]
  const body = swollen(lathe(profile, 0.008), 0.02, (x, y, z) => {
    const a = (atan2(z, x) / (PI * 2)) * 11
    const k = abs(a - round(a))
    return -0.024 * smooth(0.13, 0, k) + 0.02 * (noise(Math.floor(a + 0.5) * 3.1, y * 3, 2) - 0.5)
  })
  const well = lathe([[r * 0.67, tall - (open ? 0.07 : 0.035)], [r * 0.67, tall + 0.1]], 0.004)
  const gap = lump([r * 0.55, tall, r * 0.6], [0.09, 0.14, 0.09])
  work.add('wood', without(0.01, body, well, ...(broken ? [gap] : [])), 0.02, planks(1, 0.52), { at })
  for (const t of [0.16, 0.8]) {
    const near = r * (0.8 + 0.2 * sin(t * PI))
    work.add('rust', lathe([[near - 0.02, tall * t - 0.03], [near + 0.022, tall * t - 0.026], [near + 0.022, tall * t + 0.026], [near - 0.02, tall * t + 0.03]], 0.008), 0.021, rust, { at })
  }
  if (open) work.add('glow', lump([0, tall - 0.065, 0], [r * 0.7, 0.024, r * 0.7]), 0.028, shining(LIGHT, [0.02, tall - 0.05, 0.03], r * 1.05, 0.5), { at })
}

/** Oil for the lamp: one is open and shines. */
function barrels() {
  const work = new Work()
  barrel(work, put([-0.17, -0.01, -0.18], [2, 20, 3]), 0.24, 0.62, { open: true })
  barrel(work, put([0.26, -0.01, -0.13], [0, 50, -4]), 0.185, 0.47, { broken: true })
  const lying = put([-0.32, 0.175, 0.2], [0, 24, -90])
  barrel(work, lying, 0.17, 0.46)
  weed(work, [0.3, 0.46, 0.05], [0.2, 0, 1], 0.3, 0.04)
  return work.done('light-2')
}

/** One of the great lenses of the lamp, in its frame. It fell here with its yoke. */
function lens() {
  const work = new Work()
  const foot = without(0.03, fuse(0.02, brick([0, 0.05, 0], [0.4, 0.11, 0.25], 0.04), brick([0, 0.2, 0], [0.28, 0.07, 0.17], 0.03)), lump([0.42, 0.16, 0.24], [0.13, 0.1, 0.1]), lump([-0.3, 0.27, 0.18], [0.07, 0.06, 0.06]))
  work.add('stone', foot, 0.028, damp(STONE, 0.12))
  const at = put([0, 1.0, 0], [-9, 0, 0])
  const yoke = both(tube([[0.05, 0.24, -0.02, 0.075], [0.26, 0.34, -0.02, 0.068], [0.47, 0.58, 0, 0.055], [0.555, 0.98, 0, 0.05]], 10))
  work.add('bronze', fuse(0.03, yoke, both(lump([0.555, 1.0, 0], [0.085, 0.085, 0.085])), lump([0, 0.3, 0], [0.13, 0.09, 0.12])), 0.026, bronze())
  const ring = region((x, y, z) => hypot(max(abs(hypot(x, y) - 0.46) - 0.02, 0), max(abs(z - 0.01) - 0.035, 0)) - 0.03, [-0.51, -0.51, -0.06], [0.51, 0.51, 0.08])
  work.add('bronze', ring, 0.025, bronze(), { at })
  // The claws that held the panes.
  for (const { x, y, a } of ways(6, PI / 6).map(({ x, z, a }) => ({ x, y: z, a }))) work.add('bronze', brick([0, 0, 0], [0.075, 0.03, 0.03], 0.014), 0.026, bronze(), { at: from(at, put([x * 0.44, y * 0.44, 0.07], [0, 0, (a * 180) / PI])) })
  // Rings of glass, each one thicker, with the light in the middle.
  const steps = [[0.42, 0.02], [0.33, 0.05], [0.24, 0.08], [0.15, 0.11]]
  const glass = region((x, y, z) => {
    const r = hypot(x, y)
    let high = 0
    for (const [wide, tall] of steps) if (r < wide) high = tall - 0.05 * (1 - smooth(wide - 0.09, wide - 0.015, r))
    return max(r - 0.425, abs(z) - high) * 0.6
  }, [-0.43, -0.43, -0.12], [0.43, 0.43, 0.12])
  const crack = (x, y) => abs(y - 0.55 * x - 0.05 * cos(x * 30)) + (x < 0.08 ? 1 : 0) - 0.006
  const pane = (p) => {
    const r = hypot(p[0], p[1])
    const inRing = steps.reduce((v, [wide]) => (r < wide ? 1 - smooth(wide - 0.09, wide, r) : v), 0)
    return mix(ramp(GLASS, 0.62 - 0.5 * inRing + 0.25 * smooth(-0.4, 0.4, p[1] - p[0])), ramp(LIGHT, 0.66 - 0.3 * inRing), 0.85 * smooth(0.36, 0.12, r))
  }
  work.add('plain', glass, 0.021, over(pane, crack, () => ramp(GLASS, 1), 0.008), { at })
  work.add('glow', lump([0, 0, 0.06], [0.15, 0.15, 0.085]), 0.026, shining(LIGHT, [0.01, 0.02, 0.14], 0.22, 0.05), { at })
  weed(work, [-0.3, 1.38, 0.11], [0, 0.0, 1], 0.4, 0.045)
  barnacles(work, foot, [[[-0.3, 0.16, 0.3], 0.06], [[-0.16, 0.1, 0.32], 0.05], [[0.16, 0.2, 0.3], 0.045]])
  return work.done('light-3')
}

/** A moth on a place whose +Y is its head and +Z looks away from what it stands on. */
function moth(work, at, size, open, colors) {
  const s = size
  for (const side of [1, -1]) {
    const point = (x, y, z) => outside(at, [side * x * s, y * s, z * s])
    const out = add(at.z, at.x, -side * open)
    const wing = (dark) => (t) => ramp(colors, 0.5 + 0.22 * t + 0.2 * cos(t * 15) - 0.45 * smooth(0.84, 1, t) - dark)
    // The lower wing goes under the upper one, and both under the body.
    work.leaf('wool', [point(0, 0.02, 0.0), point(0.28, -0.24, 0.02 + open * 0.2), point(0.56, -0.62, open * 0.4)], out, { wide: (t) => s * (0.13 + 0.16 * sin(t * PI * 0.75)), thick: 0.05 * s, rows: 5, across: 2 }, wing(0.16))
    work.leaf('wool', [point(0, 0.12, 0.05), point(0.42, 0.22, 0.09 + open * 0.3), point(1.02, 0.46, 0.04 + open * 0.9)], out, { wide: (t) => s * (0.13 + 0.23 * sin(min(1, t * 1.1) * PI * 0.6)) * (1 - 0.55 * smooth(0.82, 1, t)), thick: 0.05 * s, rows: 7, across: 4 }, wing(0))
    // An eye on each, that looks back.
    const eye = { ...at, o: point(0.68, 0.31, 0.1 + open * 0.55) }
    work.statue.dome('wool', eye, 0.15 * s, 0.03 * s, (r) => (r < 0.6 ? DARK() : ramp(BRONZE, 0.95)), { sides: 8, rows: 3 })
  }
  const body = fuse(0.03 * s, lump([0, -0.2 * s, 0.1 * s], [0.11 * s, 0.34 * s, 0.1 * s]), lump([0, 0.12 * s, 0.13 * s], [0.16 * s, 0.18 * s, 0.14 * s]), lump([0, 0.33 * s, 0.13 * s], [0.1 * s, 0.09 * s, 0.09 * s]))
  work.add('wool', swollen(body, 0.01, (x, y) => 0.012 * cos((y / s) * 44) * smooth(0, -0.1, y / s)), max(0.016, 0.07 * s), paint(colors, { base: 0.62 }), { at })
}

/** What the great moths came out of, and one that is still there. */
function cocoons() {
  const work = new Work()
  const nest = (at, r, tall, seed) => {
    const silk = swollen(lathe([[r * 0.62, -0.05], [r * 0.94, tall * 0.16], [r, tall * 0.4], [r * 0.82, tall * 0.62], [r * 0.5, tall * 0.8], [r * 0.24, tall * 0.94], [r * 0.08, tall]], 0.015), 0.06, (x, y, z) => {
      const a = atan2(z, x)
      return r * 0.17 * (max(abs(cos((y / r) * 3.6 + a * 0.5 + seed)) ** 0.8, 0.9 * abs(cos((y / r) * 2.4 - a * 1.5 + seed)) ** 0.8) - 0.55)
    })
    return { at, silk }
  }
  const color = paint(WOOL, { grain: [12, 20, 12], base: 0.42, up: 0.18, rough: 0.4, more: ([, y]) => 0.2 * smooth(0.1, 1.5, y) })
  const tall = nest(put([-0.1, 0, -0.1], [0, 0, 2]), 0.31, 1.94, 0)
  const hole = region((x, y, z) => (hypot(x / 0.13, (y - 0.52) / 0.26) - 1) * 0.12 + (z < 0.05 ? 0.3 : 0), [-0.15, 0.24, 0.05], [0.15, 0.8, 0.5])
  // Its threads were torn outwards.
  const lips = tube(Array.from({ length: 9 }, (_, i) => {
    const a = (i / 8) * PI * 2
    return [cos(a) * 0.135, 0.52 + sin(a) * 0.265, 0.27 - 0.09 * max(0, sin(a)), 0.034 + 0.012 * cos(a * 4)]
  }), 14)
  work.add('wool', without(0.02, fuse(0.04, tall.silk, lips), hole), 0.026, over(color, region((x, y, z) => max(hole(x, y, z), z - 0.24), hole.low, hole.high), DARK, 0.03), { at: tall.at })
  for (const [at, r, high, seed] of [[put([0.28, 0, -0.1], [0, 14, -9]), 0.175, 0.94, 1], [put([-0.17, 0, 0.29], [4, -10, 7]), 0.165, 0.72, 2]]) {
    const { silk } = nest(at, r, high, seed)
    const slit = region((x, y, z) => (hypot(x / 0.075, (y - high * 0.42) / 0.14) - 1) * 0.07 + (z < 0 ? 0.3 : 0), [-0.1, high * 0.2, 0], [0.1, high * 0.65, 0.4])
    work.add('wool', without(0.02, silk, slit), 0.023, color, { at })
    work.add('glow', lump([0, high * 0.42, 0.01], [r * 0.72, 0.19, r * 0.78]), 0.03, shining(LIGHT, [0, high * 0.42, r * 0.8], 0.17, 0.2), { at })
  }
  // Threads from one to the other, and on the ground.
  const threads = [[[-0.05, 1.05, 0.12], [0.18, 0.86, 0.06], [0.33, 0.66, -0.02]], [[-0.3, 0.7, 0.08], [-0.28, 0.5, 0.22], [-0.22, 0.42, 0.32]], [[0.1, 0.5, 0.1], [0.3, 0.14, 0.24], [0.4, 0, 0.32]], [[-0.34, 0.6, -0.1], [-0.42, 0.24, -0.04], [-0.46, 0, 0.02]]]
  for (const line of threads) work.rope('wool', line.map((p, i) => [...p, i === 1 ? 0.018 : 0.034]), paint(WOOL, { base: 0.5 }), { sides: 5, rows: 4 })
  work.add('wool', swollen(lathe([[0.42, -0.04], [0.36, 0.03], [0.1, 0.08]], 0.02), 0.03, (x, y, z) => 0.05 * (noise(x * 8, 1, z * 8) - 0.5)), 0.036, color)
  moth(work, from(tall.at, put([0.03, 1.13, 0.27], [-16, 4, -30])), 0.4, -0.12, tones(0x2e2434, 0x6a5058, 0xb08a68, 0xe8c890))
  return work.done('light-4')
}

/** What holds a brazier: its own foot comes out of the middle of this one. */
function plinth() {
  const work = new Work()
  const eight = (r) => (x, z) => max(max(abs(x), abs(z)), (abs(x) + abs(z)) * 0.7071) - r
  const step = (r, low, high) => region((x, y, z) => {
    const [a, b] = [eight(r - 0.025)(x, z), abs(y - (low + high) / 2) - (high - low) / 2 + 0.025]
    return min(max(a, b), 0) + hypot(max(a, 0), max(b, 0)) - 0.025
  }, [-r, low, -r], [r, high, r])
  const joints = (x, y, z) => {
    const a = (atan2(z, x) / (PI * 2)) * 8 + 0.5
    return abs(a - round(a)) * hypot(x, z) * 0.78
  }
  const low = swollen(step(0.46, -0.1, 0.115), 0.03, (x, y, z) => -0.03 * smooth(0.03, 0, joints(x, y, z)) + 0.02 * (noise(x * 8, y * 8, z * 8) - 0.5))
  const base = without(0.025, low, lump([0.36, 0.14, 0.34], [0.09, 0.07, 0.11]), lump([-0.47, 0.13, -0.06], [0.05, 0.05, 0.09]))
  work.add('stone', base, 0.026, damp(STONE, 0.02))
  work.add('stone', step(0.375, 0.05, 0.222), 0.026, paint(PALE, { base: 0.42, up: 0.24 }))
  work.add('bronze', region((x, y, z) => max(abs(eight(0.385)(x, z)) - 0.02, abs(y - 0.165) - 0.026), [-0.41, 0.13, -0.41], [0.41, 0.2, 0.41]), 0.019, bronze())
  barnacles(work, base, [[[0.12, 0.12, 0.46], 0.05], [[0.24, 0.1, 0.44], 0.062], [[0.46, 0.1, -0.1], 0.056]])
  return work.done('light-5')
}

// ---------------------------------------------------------------- what people walk through

/** A heap of nets with its floats. */
function nets() {
  const work = new Work()
  const heap = swollen(lathe([[0.4, -0.06], [0.37, 0.06], [0.27, 0.18], [0.14, 0.3], [0.02, 0.34]], 0.03), 0.05, (x, y, z) => 0.045 * sin(atan2(z, x) * 3 + y * 5) * smooth(0, 0.2, hypot(x, z)))
  work.add('net', heap, 0.045, paint(tones(0x122028, 0x263e46, 0x466468, 0x7c9a92), { base: 0.44, up: 0.3 }))
  // Large meshes, that go around the heap both ways.
  for (const way of [1, -1]) for (const { a } of ways(7)) {
    const knots = [[0.46, 0.02], [0.38, 0.13], [0.25, 0.26], [0.06, 0.37]].map(([r, y], i) => {
      const turn = a + way * i * 0.45
      return [...onto(heap, [sin(turn) * r, y, cos(turn) * r], [0, 1, 0], 0.012).o, 0.025]
    })
    work.rope('rope', knots, paint(ROPE, { base: 0.62, up: 0.3 }), { sides: 4, rows: 5 })
  }
  work.add('rope', tube(Array.from({ length: 9 }, (_, i) => [cos((i / 8) * PI * 2) * 0.43, 0.03, sin((i / 8) * PI * 2) * 0.43, 0.036]), 16), 0.034, paint(ROPE, { base: 0.5, up: 0.24 }))
  for (const [x, y, z, r, isLit] of [[0.2, 0.22, 0.22, 0.115, true], [-0.2, 0.25, 0.14, 0.1, false], [0.14, 0.32, -0.14, 0.095, false]]) {
    work.add(isLit ? 'glow' : 'plain', lump([x, y, z], [r, r, r]), 0.028, isLit ? shining(LIGHT, [x - 0.02, y + 0.06, z + 0.06], 0.23, 0.1) : paint(GLASS, { base: 0.45, up: 0.5, rough: 0.2 }))
    const at = put([x, y, z], [20, 40, 12])
    for (const inner of [put(), put([0, 0, 0], [0, 90, 0])]) work.rope('rope', Array.from({ length: 9 }, (_, i) => [...outside(from(at, inner), [cos((i / 8) * PI * 2) * r * 1.06, sin((i / 8) * PI * 2) * r * 1.06, 0]), 0.015]), paint(ROPE, { base: 0.6 }), { sides: 4, rows: 9 })
  }
  weed(work, [-0.02, 0.34, 0.2], [0, 0.3, 1], 0.26, 0.04)
  return work.done('light-6')
}

/** A coil of rope with its anchor. */
function coil() {
  const work = new Work()
  // The last one lies inside, or the coil would be a well.
  const turns = [[0.07, 0.34, 0, 0], [0.19, 0.315, 0.015, -0.01], [0.17, 0.165, 0, 0.01]]
  const twisted = turns.map(([y, r, cx, cz]) => region((x, py, z) => {
    const [px, pz] = [x - cx, z - cz]
    const [a, b] = [hypot(px, pz) - r, py - y]
    // Three strands wound together.
    return hypot(a, b) - 0.068 - 0.02 * (abs(cos(1.5 * atan2(b, a) + atan2(pz, px) * 11)) - 0.4)
  }, [cx - r - 0.09, y - 0.09, cz - r - 0.09], [cx + r + 0.09, y + 0.09, cz + r + 0.09]))
  const strand = (y, r, cx, cz) => ([x, py, z]) => 0.36 * (abs(cos(1.5 * atan2(py - y, hypot(x - cx, z - cz) - r) + atan2(z - cz, x - cx) * 11)) - 0.5)
  twisted.forEach((form, i) => work.add('rope', form, 0.022, paint(ROPE, { base: 0.5, up: 0.16, grain: [9, 9, 9], more: strand(...turns[i]) })))
  // It leans on the coil, with its arms towards who plays.
  const at = put([0.02, 0.25, 0.36], [-66, 14, 0])
  const shank = tube([[0, 0, 0, 0.066], [0, 0.3, 0.012, 0.05], [0, 0.6, 0, 0.042]], 5)
  const arms = tube([[-0.33, 0.26, 0, 0.026], [-0.26, 0.08, 0, 0.055], [0, -0.03, 0, 0.072], [0.26, 0.08, 0, 0.055], [0.33, 0.26, 0, 0.026]], 14)
  const flukes = both(moved(board([[-0.1, -0.05], [0.1, -0.05], [0.07, 0.06], [0, 0.18], [-0.07, 0.06]], 0.03, 0.014), put([0.3, 0.14, 0.02], [0, 0, -16])))
  const eye = tube(Array.from({ length: 9 }, (_, i) => [cos((i / 8) * PI * 2) * 0.075, 0.67 + sin((i / 8) * PI * 2) * 0.075, 0, 0.028]), 10)
  work.add('bronze', fuse(0.025, shank, arms, flukes, eye), 0.023, bronze(tones(0x1a161c, 0x4c3a34, 0x8c6444, 0xd8a468)), { at })
  work.add('wood', tube([[-0.21, 0.5, 0, 0.042], [0, 0.5, 0, 0.056], [0.21, 0.5, 0, 0.042]], 4), 0.024, planks(0, 0.6), { at })
  weed(work, [0.3, 0.27, 0.16], [0.7, 0, 0.7], 0.24, 0.04)
  return work.done('light-7')
}

/** Still water, with the sky in it. */
function puddle() {
  const work = new Work()
  const edge = (x, z) => {
    const a = atan2(z, x)
    return hypot(x, z * 1.15) - 0.355 - 0.05 * sin(a * 3 + 1) - 0.03 * sin(a * 5)
  }
  const water = (far) => region((x, y, z) => max(edge(x, z) + far, abs(y) - 0.022), [-0.45, -0.02, -0.4], [0.45, 0.022, 0.4])
  const gleam = (x, z) => abs(z + 0.45 * x + 0.03 * sin(x * 14)) - 0.052 * smooth(0.24, 0.02, abs(x))
  work.add('plain', water(0), 0.04, (p) => {
    const inside = -edge(p[0], p[2])
    const deep = ramp(tones(0x33424e, 0x16303e, 0x1f5266, 0x2f7280), smooth(0, 0.3, inside) * 0.9 + 0.3 * (noise(p[0] * 6, 0, p[2] * 6) - 0.5))
    return mix(deep, hex(0xa8dcd8), smooth(0.02, -0.02, gleam(p[0] + 0.05, p[2] - 0.03)) * 0.85)
  })
  for (const [x, z, r, turn] of [[0.36, 0.14, 0.1, 20], [-0.33, -0.22, 0.12, 70], [0.12, -0.33, 0.07, 10]]) {
    work.add('stone', without(0.012, brick([0, 0.01, 0], [r, 0.05, r * 0.7], 0.026), lump([r, 0.05, r * 0.6], [0.05, 0.05, 0.05])), 0.034, damp(PALE, -0.2), { at: put([x, 0, z], [6, turn, -8]) })
  }
  barnacles(work, brick([0.36, 0.01, 0.14], [0.1, 0.045, 0.08]), [[[0.36, 0.1, 0.15], 0.034]])
  return work.done('light-8')
}

/** What the moths leave: dust, and one of them. */
function dust() {
  const work = new Work()
  for (const [x, z, r, high] of [[0.03, 0.02, 0.36, 0.034], [-0.25, -0.16, 0.17, 0.03], [0.27, 0.2, 0.15, 0.028]]) {
    const up = put([x, -0.004, z], [-90, 0, 0])
    work.statue.dome('dust', up, r, high, (far, a) => ramp(tones(0x363e50, 0x4c566a, 0x707a8a, 0xa4a8a8), 0.72 - 0.62 * far + 0.14 * sin(a * 4 + x * 9)), { sides: 11, rows: 3, tall: 0.86 })
  }
  moth(work, from(put([0.02, 0.055, 0.03], [0, 28, 0]), put([0, 0, 0], [-90, 0, 0])), 0.36, 0.12, tones(0x3c3040, 0x786470, 0xb09a90, 0xe6d2b4))
  return work.done('light-9')
}

export const lighthouse = {
  'tower-post': post, 'tower-arm': arm,
  'light-1': column, 'light-2': barrels, 'light-3': lens, 'light-4': cocoons, 'light-5': plinth,
  'light-6': nets, 'light-7': coil, 'light-8': puddle, 'light-9': dust,
}
