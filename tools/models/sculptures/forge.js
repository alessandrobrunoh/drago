/** What the smith of the heroes knows: plates with their edges, runes cut in the metal, gems, blades. */
import { hypot, polygon } from '../hero-body.js'
import { add, clamp, cross, hex, melt, mix, mul, noise, onto, outside, slope, smooth, sub, uniform, unit, way, worked } from '../sculpt.js'

// ---------------------------------------------------------------- metals and lights

export const METAL = {
  /** Nearly black, blue in the light: most of an armour. */
  dark: worked(hex(0x566080), hex(0x272c44), hex(0x98a2c2), 16),
  steel: worked(hex(0x868da4), hex(0x434960), hex(0xc6cbdc), 16),
  blade: worked(hex(0xb4bccf), hex(0x6a7188), hex(0xf0f3fb), 12),
  bronze: worked(hex(0xc47c34), hex(0x6e3c1a), hex(0xf6c070), 30),
  gold: worked(hex(0xf0b040), hex(0xa8661e), hex(0xffe79a), 30),
}

/** The light of each rune: its edge, its colour, its heart. */
export const LIGHT = {
  stone: [hex(0xc26a12), hex(0xffb43a), hex(0xfff0b0)],
  fire: [hex(0xc62c06), hex(0xff7a18), hex(0xffe28a)],
  holy: [hex(0xd08a18), hex(0xffd44c), hex(0xfffbe0)],
  arcane: [hex(0x5a1fc0), hex(0xa95cff), hex(0xf0dcff)],
}
/** Three colours, from the edge to the heart, for `t` from 0 to 1. */
export const shine = ([edge, color, heart], t) => (t < 0.5 ? mix(edge, color, t * 2) : mix(color, heart, t * 2 - 1))

// ---------------------------------------------------------------- shapes

/** Cuts `field` where `cut` is above zero, with an edge `k` round. */
export const cut = (field, by, k = 0.006) => (x, y, z) => -melt(-field(x, y, z), -by(x, y, z), k)
/** The part of a plate near its edge, `wide`, standing `high` on it. */
export const edge = (field, by, wide, high) => (x, y, z) => -melt(-(field(x, y, z) - high), -(Math.abs(by(x, y, z) + wide / 2 - high) - wide / 2), 0.005)

/** A plate that has seen battles: broad dents, up to `deep`. */
export const battered = (field, deep = 0.007, seed = 0) => (x, y, z) => {
  const d = field(x, y, z)
  return d > 0.04 || d < -0.04 ? d : d + deep * smooth(0.55, 0.85, noise(x * 15 + seed, y * 15, z * 15 + seed))
}
/** An edge that has lost some chips. */
export const chipped = (by, deep = 0.012, seed = 0) => (x, y, z) => by(x, y, z) + deep * smooth(0.6, 0.8, noise(x * 34 + seed, y * 34, z * 34 - seed))
/** Bare metal shows at the edge `by`, the paint is darker where the rim lies on it, and scratches cross it. */
export const worn = (paint, by, { bare = hex(0xb8c0d6), wide = 0.022, rim = 0 } = {}) => (p, n) => {
  const d = by(...p)
  const patch = noise(p[0] * 45, p[1] * 45, p[2] * 45)
  const scratch = smooth(0.8, 0.92, noise(p[0] * 26 + p[1] * 60, p[1] * 16 - p[0] * 40, p[2] * 30))
  const c = mul(paint(p, n), 1 - 0.5 * smooth(-rim - 0.016, -rim, d))
  return mix(c, bare, clamp(0.75 * smooth(-rim - wide, -rim - wide * 0.3, d) * smooth(0.45, 0.7, patch) + 0.35 * scratch))
}
/** Heads of nails on a field, near each of `spots`. For `Sketch.keep`. */
export function rivets(s, field, spots, size = 0.0095, paint = METAL.bronze) {
  for (const spot of spots) {
    const at = onto(field, spot, [0.1, 1, 0.1])
    s.dome('metal', at, size, size * 0.8, (r) => mul(paint(at.o, at.z), 1.15 - 0.6 * r), { sides: 5, rows: 1 })
  }
}

/**
 * A feather of metal, or a long leaf: `points` are its middle, `out` where its back looks.
 * It has a ridge, and is widest at `peak`.
 */
export function feather(s, matter, points, out, wide, paint, { rows = 6, peak = 0.45, high = 0.3, root = 0.45 } = {}) {
  const rings = way(points, rows).map(({ u, p, t }) => {
    const side = unit(cross(out, t))
    const up = cross(t, side)
    const w = wide * (u < peak ? root + (1 - root) * smooth(0, peak, u) : Math.max(1 - ((u - peak) / (1 - peak)) ** 2.2, 0.03))
    return [[-1, -0.25], [-0.55, 0.25], [0, 1], [0.55, 0.25], [1, -0.25], [0, -0.35]].map(([a, b]) => add(add(p, side, a * w), up, b * wide * high))
  })
  s.loft(matter, rings, (u, v, p) => {
    const k = v * 6
    // The ridge shines, the root is in the shade of the one above.
    const light = [0.85, 0.7, 1.35, 0.75, 1, 0.5][Math.round(k) % 6] * (0.45 + 0.6 * smooth(0, 0.6, u))
    return mul(paint(p, out), light).map((c) => clamp(c))
  })
}

/**
 * Feathers on a shoulder, row over row, from the lowest: each row is `{ from, to, count, wide,
 * lift, matter, paint }`, where `from` and `to` are angles from the top of the shoulder down
 * the arm. `side` is 1 for the left one.
 */
export function plumes(s, side, rows, { middle = [0.232, 1.392, -0.012], size = [0.135, 0.128, 0.142] } = {}) {
  const spot = (fall, turn, lift) => [side * Math.sin(fall) * Math.cos(turn), Math.cos(fall), Math.sin(fall) * Math.sin(turn)]
    .map((v, i) => (i ? middle[i] : side * middle[0]) + v * (size[i] + lift))
  for (const { from, to, count, wide, lift = 0, spread = 1.15, matter = 'metal', paint = METAL.gold } of rows) {
    for (let i = 0; i < count; i++) {
      const turn = count > 1 ? ((i / (count - 1)) * 2 - 1) * spread : 0
      // Those at the ends are shorter, and lie under the middle one.
      const end = to - 0.28 * (turn / spread) ** 2
      const under = 0.008 * Math.abs(turn)
      const points = [0, 0.35, 0.7, 1].map((t) => spot(from + (end - from) * t, turn, lift - under + 0.02 * t ** 3))
      const out = unit(sub(points[1], [side * middle[0], middle[1], middle[2]]))
      feather(s, matter, points, out, wide, paint, { rows: 5 })
    }
  }
}

/** A tube along some points: a hem, a rim, a horn. `r` is a radius, or a function of the way done, from 0 to 1. */
export function piping(s, matter, points, r, paint, { sides = 6, rows = points.length * 2, flat = 1, up } = {}) {
  const thick = typeof r === 'function' ? r : () => r
  const rings = way(points, rows).map(({ u, p, t }) => {
    const side = unit(cross(up ?? (Math.abs(t[1]) < 0.9 ? [0, 1, 0] : [0, 0, 1]), t))
    const high = cross(t, side)
    return Array.from({ length: sides }, (_, i) => {
      const a = (i / sides) * Math.PI * 2
      return add(add(p, side, Math.cos(a) * thick(u)), high, Math.sin(a) * thick(u) * flat)
    })
  })
  s.loft(matter, rings, (u, v, p) => paint(p, [0, 1, 0], u))
}

/** A round gem with its light, in a ring of metal. */
export function gem(s, at, size, light, { tall = 1, high = 0.6, setting = METAL.bronze, sides = 10 } = {}) {
  s.dome('glow', at, size, size * high, (r, turn) => shine(light, clamp(1.05 - r * 1.05 + 0.18 * Math.sin(turn * 2 + 1))), { sides, rows: 3, tall })
  if (!setting) return
  const ring = Array.from({ length: sides + 1 }, (_, i) => {
    const a = (i / sides) * Math.PI * 2
    return outside(at, [Math.cos(a) * size * 1.06, Math.sin(a) * size * 1.06 * tall, size * 0.1])
  })
  piping(s, 'metal', ring, size * 0.24, setting, { sides: 5, rows: sides, up: at.z })
}

/** A crystal: two points, the upper one longer. `at.y` is its way. */
export function crystal(s, at, wide, tall, light, { sides = 5, matter = 'glow' } = {}) {
  const rings = [[-0.62, 0.02], [-0.32, 0.8], [0.1, 1], [0.66, 0.02]].map(([y, r], k) => Array.from({ length: sides }, (_, i) => {
    const a = (i / sides) * Math.PI * 2 + k * 0.25
    return outside(at, [Math.cos(a) * r * wide, y * tall, Math.sin(a) * r * wide])
  }))
  s.loft(matter, rings, (u, v) => shine(light, clamp(0.25 + 0.75 * u * (0.55 + 0.45 * Math.sin(v * Math.PI * 4)))))
}

// ---------------------------------------------------------------- runes

/** The strokes of each rune, in a square from -1 to 1. */
export const RUNES = {
  stone: [[[0, 1], [0.72, 0.2], [0, -0.6], [-0.72, 0.2], [0, 1]], [[-0.6, -1], [0, -0.6], [0.6, -1]]],
  fire: [[[0, -1], [0, 0.1]], [[-0.7, -0.35], [0, 1], [0.7, -0.35]], [[-0.4, -1], [0, -0.45], [0.4, -1]]],
  holy: [[[0, -1], [0, 1]], [[-0.65, 0.15], [0, 0.62], [0.65, 0.15]], [[-0.65, -0.45], [0, 0.02], [0.65, -0.45]]],
  arcane: [[[0.55, 1], [-0.45, 0.4], [0.45, -0.3], [-0.55, -1]], [[-0.62, 0.95], [-0.45, 0.4]], [[0.62, -0.95], [0.45, -0.3]]],
}
/** Distance from the strokes of a rune, `size` half its height. */
export function rune(name, size, [ox, oy] = [0, 0], turn = 0) {
  const [cos, sin] = [Math.cos(turn), Math.sin(turn)]
  const lines = RUNES[name].flatMap((stroke) => stroke.slice(1).map((b, i) => [...stroke[i], ...b].map((v) => v * size)))
  return (x, y) => {
    const [px, py] = [(x - ox) * cos + (y - oy) * sin, (y - oy) * cos - (x - ox) * sin]
    let best = Infinity
    for (const [ax, ay, bx, by] of lines) {
      const [ex, ey, wx, wy] = [bx - ax, by - ay, px - ax, py - ay]
      const t = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey))
      best = Math.min(best, hypot(wx - ex * t, wy - ey * t))
    }
    return best
  }
}

/** A rune of light on a surface: flat strokes that lie on `field`, `wide` each. `at` is near the surface and looks out of it. */
export function brand(s, field, at, name, size, light, { wide = size * 0.17, off = 0.004 } = {}) {
  for (const stroke of RUNES[name]) {
    const points = stroke.flatMap((p, i) => (i ? [mix2(stroke[i - 1], p, 0.5), p] : [p])).map(([x, y]) => {
      let p = outside(at, [x * size, y * size, 0])
      for (let i = 0; i < 12; i++) p = add(p, slope(field, p, 0.004), clamp(off - field(...p), -0.02, 0.02) * 0.9)
      return p
    })
    const rings = points.map((p, i) => {
      const t = unit(sub(points[Math.min(i + 1, points.length - 1)], points[Math.max(i - 1, 0)]))
      const side = unit(cross(at.z, t))
      return [[1, 0], [0.5, 0.6], [-0.5, 0.6], [-1, 0], [0, -1.6]].map(([a, b]) => add(add(p, side, a * wide * 0.5), at.z, b * wide * 0.32))
    })
    s.loft('glow', rings, (_, v) => shine(light, v > 0.15 && v < 0.5 ? 0.85 : 0.35))
  }
}
const mix2 = ([a, b], [c, d], t) => [a + (c - a) * t, b + (d - b) * t]

// ---------------------------------------------------------------- blades

/**
 * A blade drawn on x and y, thick `thick` in the middle and sharp at its edge, that is `bevel`
 * wide. `line(x, y)` is the distance from what is cut in both its faces, `wide` and full of light.
 */
export function blade(s, points, { thick = 0.026, bevel = 0.05, line, wide = 0.012, light, paint = METAL.blade, matter = 'metal', step = 0.0062, at } = {}) {
  const plan = polygon(points)
  const half = (d) => 0.004 + thick * 0.5 * smooth(0, bevel, -d) ** 0.8
  const body = (x, y, z) => {
    const d = plan(x, y)
    if (d > 0.05) return d
    const face = Math.abs(z) - half(d) + (line ? 0.008 * smooth(wide, wide * 0.45, line(x, y)) : 0)
    return -melt(-d, -face * 0.85, 0.004)
  }
  const [xs, ys] = [points.map((p) => p[0]), points.map((p) => p[1])]
  const [low, high] = [[Math.min(...xs), Math.min(...ys)], [Math.max(...xs), Math.max(...ys)]]
  // Polished along its edge, dark in the middle.
  const color = (p, n) => mix(mul(paint(p, n), 0.8), hex(0xf4f7ff), 0.6 * smooth(-bevel * 0.75, -bevel * 0.2, plan(p[0], p[1])))
  s.sculpt(matter, body, [[low[0] - 0.012, step, high[0] + 0.012], [low[1] - 0.012, step, high[1] + 0.012], [-thick / 2 - 0.012, 0.0042, thick / 2 + 0.012]], color, at)
  if (!line) return
  const glowing = (x, y, z) => {
    const d = plan(x, y)
    if (d > -0.012) return Math.max(d + 0.012, 0.01)
    return Math.max(line(x, y) - wide * 0.92, Math.abs(z) - half(d) - 0.002) * 0.8
  }
  s.sculpt('glow', glowing, [[low[0], 0.0052, high[0]], [low[1], step, high[1]], [-thick / 2 - 0.01, 0.0042, thick / 2 + 0.01]],
    ([x, y]) => shine(light, clamp(1 - line(x, y) / wide)), at)
}

/** A handle of wood or of metal bound in leather. */
export function handle(s, low, high, r, paint, { turns = 60 } = {}) {
  const field = (x, y, z) => {
    const bound = 0.0035 * Math.sin(y * turns * 3 + Math.atan2(x, z))
    const middle = (y - low) / (high - low)
    const wide = r * (1 + 0.16 * Math.sin(middle * Math.PI))
    return Math.max(hypot(x, z) - wide - bound, Math.abs(y - (low + high) / 2) - (high - low) / 2) * 0.85
  }
  s.sculpt('leather', field, uniform([-r * 1.5, low - 0.01, -r * 1.5], [r * 1.5, high + 0.01, r * 1.5], 0.005), paint)
}
