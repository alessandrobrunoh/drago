/**
 * The bag of bile: a skin stretched too much over a burning liquid, on four short legs. It
 * is torn at the top, where the bile is seen between the last cords that hold it.
 */
import { Statue, blend, carve, clamp, dice, egg, hex, melt, mix, noise, onto, seg, smooth, uniform } from '../sculpt.js'
import { done, fang, heat, laid, pair, patches, ramp, scattered, thread, tubes } from './tissue.js'

const HIDE = [[0, hex(0x2c1034)], [0.3, hex(0x5a2560)], [0.55, hex(0x8c3f80)], [0.8, hex(0xb8648f)], [1, hex(0xdc9a9c)]]
const LEG = [[0, hex(0x1f0d2a)], [0.45, hex(0x44224f)], [0.8, hex(0x74427a)], [1, hex(0xa06f92)]]
const VEIN = hex(0x3a0a42)
const RAW = hex(0x8e2134)
const IVORY = [hex(0x8a6a4c), hex(0xf0dfbe)]
const NIGHT = hex(0x120814)

/** Where the skin is torn, and how it leans: the hole looks a little forward. */
const HOLE = [0.02, 1.16, 0.06]
const bag = blend(0.22, egg([0, 0.68, -0.02], [0.5, 0.37, 0.49]), egg([0.02, 0.92, 0], [0.43, 0.34, 0.42]))
/** Swellings, with their size. The first ones are about to burst too. */
const BLISTERS = [
  [-0.42, 0.66, 0.2, 0.135], [0.47, 0.6, -0.14, 0.125], [-0.26, 0.6, -0.42, 0.14],
  [0.4, 0.92, 0.16, 0.08], [-0.4, 0.95, -0.08, 0.095], [0.2, 0.84, -0.42, 0.1], [0.32, 0.5, 0.34, 0.085], [-0.5, 0.52, -0.08, 0.075],
]
const MOUTH = [0, 0.6, 0.52]
const EYES = [[0.2, 0.84, 0.4, 0.06], [-0.2, 0.82, 0.41, 0.05], [0.33, 0.76, 0.36, 0.034], [-0.32, 0.74, 0.38, 0.03]]

export function bloat() {
  const statue = new Statue()
  const random = dice(11)
  const angle = (x, z) => Math.atan2(x - HOLE[0], z - HOLE[2])
  /** The border of the hole is not a circle: the skin has given way more on some sides. */
  const torn = (x, z) => 0.275 + 0.03 * Math.sin(angle(x, z) * 3 + 1) + 0.022 * Math.sin(angle(x, z) * 7)

  const swollen = (x, y, z) => {
    let d = bag(x, y, z)
    for (const [a, b, c, r] of BLISTERS) {
      const far = Math.sqrt((x - a) ** 2 + (y - b) ** 2 + (z - c) ** 2) - r
      if (far < d + 0.07) d = melt(d, far, 0.07)
    }
    return d
  }
  // A short trunk, drawn together at its end as the neck of a sack.
  const snout = blend(0.05, seg([0, 0.62, 0.34], [0, 0.6, 0.53], 0.17, 0.125), (x, y, z) => {
    const r = Math.sqrt(x * x + (y - 0.6) ** 2) - 0.105
    return Math.sqrt(r * r + (z - 0.555) ** 2) - 0.052 - 0.014 * Math.cos(Math.atan2(x, y - 0.6) * 9)
  })
  const veins = tubes([
    [[-0.1, 0.42, 0.44, 0.024], [-0.24, 0.6, 0.46, 0.034], [-0.3, 0.8, 0.36, 0.03], [-0.24, 1.02, 0.26, 0.02]],
    [[-0.3, 0.8, 0.36, 0.028], [-0.4, 0.92, 0.2, 0.02], [-0.36, 1.08, 0.1, 0.01]],
    [[0.44, 0.42, 0.12, 0.026], [0.5, 0.64, 0.08, 0.036], [0.42, 0.86, 0.06, 0.03], [0.34, 1.06, 0.02, 0.018]],
    [[0.5, 0.7, 0.08, 0.028], [0.42, 0.84, 0.22, 0.022], [0.27, 1.04, 0.28, 0.012]],
    [[0.1, 0.42, -0.45, 0.026], [0.02, 0.66, -0.5, 0.036], [0.08, 0.92, -0.4, 0.03], [0.1, 1.1, -0.24, 0.018]],
    [[0.02, 0.7, -0.5, 0.028], [-0.12, 0.88, -0.4, 0.022], [-0.16, 1.08, -0.24, 0.012]],
    [[-0.46, 0.44, -0.12, 0.024], [-0.5, 0.72, -0.14, 0.032], [-0.36, 1.0, -0.18, 0.018]],
  ].map((line) => laid(swollen, thread(line, 8), 0.5)))

  const sockets = EYES.map(([x, y, z, r]) => ({ at: onto(swollen, [x, y, z], [0, 1, 0]), r }))
  // The upper lid is heavy, and lower on the side of the trunk: a look of hate.
  const lids = sockets.flatMap(({ at: { o, z }, r }) => {
    const s = Math.sign(o[0])
    const out = (k) => [o[0] + z[0] * r * k, o[2] + z[2] * r * k]
    const [[x, zz], [a, b]] = [out(0.1), out(0.65)]
    return [egg([x, o[1], zz], [r * 1.6, r * 1.35, r * 1.1]), seg([a - s * r * 1.1, o[1] + r * 0.25, b + 0.01], [a + s * r * 1.1, o[1] + r * 1.05, b - r * 0.5], r * 0.55, r * 0.45)]
  })
  const holes = sockets.map(({ at: { o, z }, r }) => egg([o[0] + z[0] * r * 0.9, o[1] - r * 0.25, o[2] + z[2] * r * 0.9], [r * 1.1, r * 0.72, r * 0.9]))
  const face = carve(0.012, blend(0.045, swollen, snout, ...lids), seg([0, 0.6, 0.4], [0, 0.6, 0.7], 0.05, 0.088), ...holes)
  const hole = (x, y, z) => Math.max(Math.hypot(x - HOLE[0], (y - HOLE[1]) * 0.6, z - HOLE[2]) - torn(x, z), 0.98 - y)

  const skin = (x, y, z) => {
    const d = face(x, y, z)
    if (d > 0.09 || d < -0.1) return d
    // Rolls of skin under its own weight, and folds drawn by the hole and by the trunk.
    let more = 0
    if (y < 0.7) more = smooth(0.7, 0.5, y) * 0.026 * (Math.abs(Math.sin(y * 24 + 1.6 * noise(x * 3, 1, z * 3))) - 0.6)
    let gap = 9
    if (y > 0.78) {
      const drawn = smooth(0.52, 0.32, Math.sqrt((x - HOLE[0]) ** 2 + (z - HOLE[2]) ** 2)) * smooth(0.78, 1.0, y)
      gap = hole(x, y, z)
      more += drawn * 0.03 * (Math.abs(Math.sin(angle(x, z) * 6.5 + 0.8 * Math.sin(y * 14))) - 0.5) + 0.05 * Math.max(0, 1 - Math.abs(gap) / 0.09) ** 2 * smooth(0.9, 1.02, y)
    }
    if (z > 0.4) more += smooth(0.4, 0.46, z) * smooth(0.21, 0.15, Math.sqrt(x * x + (y - 0.6) ** 2)) * 0.012 * Math.sin(z * 105)
    const whole = melt(d - more, veins(x, y, z), 0.016)
    return gap > 0.04 ? whole : -melt(-whole, gap, 0.03)
  }
  statue.sculpt('hide', skin, [[-0.66, 0.02, 0.66], [0.24, 0.02, 1.32], [-0.62, 0.02, 0.4, 0.013, 0.64]], (p, n) => {
    const [x, y, z] = p
    const blister = Math.min(...BLISTERS.map(([a, b, c, r]) => Math.hypot(x - a, y - b, z - c) / r))
    const tight = smooth(0.5, 1.1, y) * 0.3 + smooth(1.35, 0.9, blister) * 0.42
    let c = ramp(HIDE, 0.12 + tight + 0.34 * patches(p, 6) + 0.14 * n[1])
    c = mix(c, VEIN, 0.85 * smooth(0.018, -0.002, veins(x, y, z)))
    c = mix(c, RAW, 0.8 * smooth(0.075, 0.015, hole(x, y, z)) * smooth(0.95, 1.05, y))
    const lip = Math.hypot(x, y - 0.6)
    c = mix(c, RAW, 0.6 * smooth(0.5, 0.57, z) * smooth(0.2, 0.12, lip))
    return mix(c, NIGHT, 0.95 * smooth(0.1, 0.075, lip) * smooth(0.6, 0.55, z) * smooth(0.4, 0.45, z))
  })

  // The bile boils: large bubbles over the liquid, and dark lines where they meet.
  const bubbles = [[0.02, 1.13, 0.06, 0.15], [-0.14, 1.09, 0.13, 0.095], [0.16, 1.1, 0.13, 0.085], [0.13, 1.09, -0.09, 0.1], [-0.1, 1.09, -0.08, 0.09], [0.02, 1.07, 0.24, 0.07]]
  const bile = blend(0.012, egg([0.02, 0.9, 0.02], [0.37, 0.24, 0.37]), ...bubbles.map(([x, y, z, r]) => egg([x, y, z], [r, r, r])))
  statue.sculpt('glow', bile, [[-0.3, 0.016, 0.34], [1.0, 0.012, 1.3], [-0.26, 0.016, 0.38]], ([x, y, z], n) => {
    const crown = Math.max(...bubbles.map(([a, b, c, r]) => 1 - Math.hypot(x - a, z - c) / r))
    return heat(0.36 + 0.55 * clamp(crown * 1.15) * smooth(0, 0.9, n[1]) + 0.22 * (noise(x * 12, y * 12, z * 12) - 0.5))
  })
  // Two blisters are open as well.
  for (const [x, y, z, r] of BLISTERS.slice(0, 3)) {
    const at = onto(skin, [x * 1.3, y + 0.05, z * 1.3], [0, 1, 0], -0.012)
    statue.dome('glow', at, r * 0.5, 0.03, (k) => heat(0.95 - 0.75 * k * k), { sides: 9, rows: 3 })
  }

  // The last cords over the hole.
  const cords = tubes([[25, 172, 1.26], [100, 262, 1.24], [140, 318, 1.27]].map(([a, b, high]) => {
    const rim = (turn) => {
      const k = (turn * Math.PI) / 180
      return [HOLE[0] + Math.sin(k) * 0.31, 1.06, HOLE[2] + Math.cos(k) * 0.31, 0.038]
    }
    const [from, to] = [rim(a), rim(b)]
    return thread([from, [from[0] * 0.55 + to[0] * 0.12, high, from[2] * 0.55 + to[2] * 0.12, 0.019], [to[0] * 0.5 + from[0] * 0.15, high - 0.01, to[2] * 0.5 + from[2] * 0.15, 0.021], to], 8)
  }), 0.03)
  statue.sculpt('cords', cords, uniform([-0.36, 1.0, -0.32], [0.4, 1.32, 0.42], 0.0155), (p) => mix(RAW, HIDE[3][1], 0.25 + 0.5 * patches(p, 14)))

  for (const { at, r } of sockets) {
    const eye = { ...at, o: [at.o[0] - at.z[0] * r * 0.25, at.o[1] - r * 0.2, at.o[2] - at.z[2] * r * 0.25] }
    statue.dome('glowEyes', eye, r, r * 1.05, (k) => heat(1 - 0.75 * k ** 1.5), { sides: 9, rows: 4 })
  }
  for (let i = 0; i < 9; i++) {
    const turn = (i / 9) * Math.PI * 2 + 0.2
    const [s, c] = [Math.sin(turn), Math.cos(turn)]
    const tip = 0.045 + random(-0.012, 0.014)
    fang(statue, 'teeth', [[s * 0.1, MOUTH[1] + c * 0.1, 0.53, 0.028], [s * 0.088, MOUTH[1] + c * 0.088, 0.61, 0.021], [s * tip, MOUTH[1] + c * tip, 0.655, 0.002]], (u) => mix(IVORY[0], IVORY[1], smooth(0, 0.6, u)), { sides: 5, up: [s, c, 0] })
  }
  // Warts on the back, near each other.
  for (const [x, y, z] of scattered(40, [0, 0.72, -0.03], [0.52, 0.4, 0.5], ([a, b, c]) => b > 0.5 && b < 1.05 && (c < 0.2 || Math.abs(a) > 0.42) && noise(a * 4, b * 4, c * 4) > 0.45)) {
    const r = random(0.022, 0.042)
    statue.dome('hide', onto(skin, [x + random(-0.05, 0.05), y, z + random(-0.05, 0.05)], [0, 1, 0], -r * 0.3), r, r, (k) => mix(HIDE[4][1], HIDE[2][1], k * 0.8), { sides: 7, rows: 2 })
  }

  for (const s of [1, -1]) {
    pair(statue, (half) => {
      const hip = [0.2, 0.44, s * 0.17]
      const [knee, ankle] = s > 0 ? [[0.46, 0.33, 0.35], [0.44, 0.1, 0.36]] : [[0.46, 0.33, -0.34], [0.44, 0.1, -0.35]]
      const foot = ankle[2] + 0.05
      const flesh = blend(0.05, seg(hip, knee, 0.155, 0.1), seg(knee, ankle, 0.1, 0.082), egg([0.445, 0.055, foot], [0.115, 0.062, 0.125]),
        ...[-1, 0, 1].map((n) => egg([0.445 + n * 0.066, 0.045, foot + 0.1 - Math.abs(n) * 0.025], [0.04, 0.042, 0.055])))
      const field = (x, y, z) => {
        const d = flesh(x, y, z)
        if (d > 0.08) return d
        return Math.max(d + 0.022 * smooth(0.06, 0.12, y) * (0.5 - Math.abs(Math.sin(y * 30 + x * 16 + noise(x * 9, y * 9, z * 9) * 2))), -y)
      }
      half.sculpt('legs', field, uniform([0.06, -0.02, Math.min(hip[2], foot) - 0.2], [0.62, 0.62, Math.max(hip[2], foot) + 0.2], 0.0165), (p, n) => ramp(LEG, 0.12 + 0.75 * smooth(0, 0.45, p[1]) * 0.6 + 0.35 * patches(p, 9) + 0.12 * n[1]))
      for (const n of [-1, 0, 1]) {
        const [x, z] = [0.445 + n * 0.072, foot + 0.14 - Math.abs(n) * 0.025]
        fang(half, 'claws', [[x, 0.048, z - 0.025, 0.027], [x + n * 0.012, 0.045, z + 0.03, 0.021], [x + n * 0.02, 0.012, z + 0.075, 0.002]], (u) => mix(hex(0x33222c), hex(0xb79a80), u), { sides: 5 })
      }
    })
  }
  return done(statue, 'bloat', {
    edges: { claws: 'leather', teeth: 'stone' },
    // The skin around the hole lets the light through.
    warmth: ([x, y, z], part) => (part === 'legs' || part === 'claws' ? 0 : 0.5 * smooth(0.085, 0, Math.abs(hole(x, y, z))) * smooth(0.95, 1.08, y)),
  })
}
