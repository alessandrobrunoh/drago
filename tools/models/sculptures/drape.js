/**
 * Heavy cloth. Where `person.js` has plain sheets, here a cloth is drawn by its folds: a shape
 * says where it hangs, `(u, v) => point`, with u from one side to the other and v from the
 * top to the hem, and a `lift` says how the folds stand on it, from -1 in the valleys to 1 on
 * the ridges. The same number paints it: dark in the depth, light where the sun arrives.
 */
import { hypot } from '../hero-body.js'
import { add, clamp, cross, dice, dot, mix, mul, noise, outside, place, slope, smooth, sub, unit, way } from '../sculpt.js'

const { PI, abs, cos, max, min, sin } = Math

// ---------------------------------------------------------------- folds

/** How high a ridge is, `x` half widths from its middle: round above, with a sharp valley at its foot. */
const ridge = (x) => (x < 1 ? 1 - x ** 1.7 : 0)

/**
 * Cloth gathered above: `count` ridges, none like the next. Some die on their way down, others
 * are born there, and all go a little aside. `around` if its two sides meet. `tight` is how
 * strong they are at the top, `loose` at the hem.
 */
export function gathers(count, { seed = 1, around = false, tight = 0.6, loose = 1, sway = 0.5 } = {}) {
  const cast = dice(seed * 977 + 13)
  for (let i = 0; i < 5; i++) cast()
  const list = Array.from({ length: count }, (_, i) => {
    const kind = i % 3 === 1 ? 'short' : i % 5 === 3 ? 'late' : 'long'
    const wide = kind === 'long' ? cast(0.95, 1.3) : cast(0.6, 0.85)
    return { at: (i + 0.5 + cast(-0.2, 0.2)) / count, drift: (cast(-0.6, 0.6) * sway) / count, bend: cast(0, 6), wide: wide / count, end: cast(0.4, 0.75), kind, high: cast(0.75, 1) }
  })
  return (u, v) => {
    let best = 0
    for (const { at, drift, bend, wide, end, kind, high } of list) {
      let d = abs(u - at - drift * v - (0.12 / count) * sin(v * 5 + bend))
      if (around) d = min(d, 1 - d)
      if (d > wide) continue
      const alive = kind === 'long' ? tight + (loose - tight) * v : kind === 'short' ? tight * smooth(end, end * 0.4, v) : loose * smooth(end - 0.35, end + 0.15, v)
      best = max(best, high * alive * ridge(d / (wide * (kind === 'late' ? 0.4 + 0.6 * v : 1))))
    }
    return best * 1.5 - 0.5
  }
}

/**
 * Cloth that hangs between two points and pulls: folds in the shape of a V with a round foot,
 * one under the other. `at` is where their middle is, `half` how far they go to each side.
 */
export const swags = (list) => (u, v) => {
  let best = -1
  for (const { at, half, from, deep, wide, high = 1 } of list) {
    const aside = abs(u - at) / half
    if (aside > 1) continue
    const middle = from + deep * (1 - (hypot(aside, 0.18) - 0.18) / 0.836)
    const d = abs(v - middle) / (wide * (1 - 0.35 * aside))
    if (d < 1) best = max(best, high * smooth(1, 0.72, aside) * ridge(d) * 1.5 - 0.5)
  }
  return best
}
/** The highest of some folds; where one is gone the others are seen. */
export const over = (...lifts) => (u, v) => lifts.reduce((best, lift) => max(best, lift(u, v)), -1)

/** A torn hem: some notches, `[where, how wide, how deep]`, and a line that is not straight. */
export const torn = (notches, rough = 0.004) => (u) => {
  let cut = rough * sin(u * 47) * sin(u * 113 + 1)
  for (const [at, wide, deep] of notches) cut += deep * max(0, 1 - abs(u - at) / wide) ** 0.8
  return cut
}

// ---------------------------------------------------------------- the cloth

/** What a fold does to a paint: `w` as a lift, `v` the way to the hem. `deep` is what is left of the light in the valleys. */
export function inFold(color, w, v, [top, low, deep = 0.13] = [1, 0.74], p = [0, 0, 0]) {
  const light = clamp((w + 0.62) / 1.5)
  const stroke = 0.9 + 0.2 * noise(p[0] * 38, p[1] * 13, p[2] * 38)
  const k = (deep + (1.1 - deep) * light ** 1.35) * (top + (low - top) * v) * stroke
  // The depth of a fold is cold.
  return [color[0] * k, color[1] * k, color[2] * min(k + 0.03 * (1 - light), 1.2)].map((c) => clamp(c))
}

/**
 * A cloth. `high` metres is the depth of its folds, `tall` about how long it is. Its hem is a
 * roll of radius `hem`; with `around` its sides meet, or else they are turned too. A `border`
 * is a band before the hem: `{ matter, paint, wide }`. `torn(u)` metres are missing below.
 */
export function cloth(s, matter, shape, {
  rows = 14, columns = 60, tall = 0.5, wide = 0.5, around = false, high = 0.02, lift = () => 0, paint, light = [1, 0.74], hem = 0.009, border, torn: cut, out,
} = {}) {
  // The hem is a groove, a roll, and a little of the inner side.
  const rolls = [[1 - (hem * 3.4) / tall, 0], [1 - (hem * 2.2) / tall, -0.35], [1 - (hem * 1.1) / tall, 1], [1, 1.1], [1 + (hem * 0.9) / tall, 0.1], [1, -1], [1 - (hem * 3) / tall, -1.1]]
  const lines = [
    ...Array.from({ length: rows }, (_, i) => [(i / rows) * rolls[0][0], 0]),
    ...rolls,
  ]
  const sides = around || !hem ? [] : [[(hem * 2.6) / wide, -0.9], [(hem * 0.8) / wide, -0.9], [-(hem * 0.2) / wide, 0], [(hem * 0.5) / wide, 0.9], [(hem * 1.7) / wide, 0.5]]
  const across = [
    ...sides,
    ...Array.from({ length: columns + 1 }, (_, j) => (sides.length ? (hem * 2.6) / wide + (j / columns) * (1 - (hem * 5.2) / wide) : j / columns)).map((u) => [u, 0]),
    ...sides.map(([u, r]) => [1 - u, r]).reverse(),
  ]
  const missing = (u) => (cut ? clamp(cut(u) / tall, -0.2, 0.6) : 0)
  /** The point of the shape and where it looks, without folds. */
  const bare = (u, v) => {
    const e = 0.006
    const p = shape(u, v)
    const a = sub(shape(u + e, v), shape(u - e, v))
    const b = sub(shape(u, v + e), shape(u, v - e))
    const n = unit(cross(a, b))
    return { p, n: dot(n, out ? out(p) : [p[0], 0, p[2]]) < 0 ? mul(n, -1) : n }
  }
  const make = (name, list, paintOf, stand = 0) => {
    const [points, colors] = [[], []]
    for (const [v0, r] of list) for (const [u, q] of across) {
      const v = v0 - missing(u) * min(1, max(v0, 0) * 2)
      const w = lift(u, clamp(v))
      const { p, n } = bare(u, v)
      const flat = r < 0 || q < 0 ? 0.8 : 1
      points.push(add(p, n, w * high * flat + stand + hem * (abs(r) > abs(q) ? r : q)))
      colors.push(paintOf(p, n, w, clamp(v), r))
    }
    const m = across.length
    const faces = []
    for (let i = 0; i + 1 < list.length; i++) for (let j = 0; j + 1 < m; j++) {
      const a = i * m + j
      faces.push([a, a + 1, a + m + 1], [a, a + m + 1, a + m])
    }
    const normals = points.map(() => [0, 0, 0])
    for (const [a, b, c] of faces) {
      const n = cross(sub(points[b], points[a]), sub(points[c], points[a]))
      for (const i of [a, b, c]) normals[i] = add(normals[i], n)
    }
    // The two sides are one: their light is the same.
    if (around) for (let i = 0; i < list.length; i++) normals[i * m] = normals[i * m + m - 1] = add(normals[i * m], normals[i * m + m - 1])
    const middle = Math.floor(list.length / 3) * m + (m >> 1)
    const { n } = bare(across[m >> 1][0], list[Math.floor(list.length / 3)][0])
    const sign = dot(normals[middle], n) < 0 ? -1 : 1
    s.put(name, points, normals.map((v) => mul(unit(v), sign)), colors, faces)
  }
  const shade = (color) => (p, n, w, v, r) => inFold(color(p, n), r < 0 && r > -0.5 ? -0.6 : r < 0 ? -0.5 : max(w, r * 0.7), v, light, p)
  if (!border) return make(matter, lines, shade(paint))
  // The border lies on the cloth, that ends under it.
  const from = 1 - border.wide / tall
  make(matter, [...lines.filter(([v, r]) => r === 0 && v < from - 0.01), [from, 0], [from + 0.02, -0.3]], shade(paint))
  const edge = (hem * 0.7) / tall
  make(border.matter ?? matter, [[from - edge * 0.4, -0.3], [from, 0.55], [from + edge, 0.75], [from + edge * 2, 0.1], ...lines.filter(([v, r]) => r !== 0 || v > from + edge * 3)], shade(border.paint), 0.002)
}

/** Short stitches of thick thread on some points: `[point, way it looks, way it goes]`. They are never taken away. */
export function stitches(s, matter, list, paint, { long = 0.018, wide = 0.0055, off = 0.004 } = {}) {
  const [points, normals, colors, faces] = [[], [], [], []]
  for (const [p, n, t] of list) {
    const side = unit(cross(n, t))
    const first = points.length
    for (const [a, b] of [[-1, 0], [0, -1], [1, 0], [0, 1]]) {
      const at = add(add(add(p, n, off), t, a * long * 0.5), side, b * wide)
      points.push(at)
      normals.push(unit(add(n, side, b * 0.5)))
      colors.push(paint(at, n))
    }
    faces.push([first, first + 1, first + 2], [first, first + 2, first + 3])
  }
  s.put(matter, points, normals, colors, faces)
}

// ---------------------------------------------------------------- shapes

const angleOf = (u, from, to) => from + (to - from) * u
/** Over the shoulders and down: as the mantle of `person.js`. `point` metres lower in front and behind, `lie` is how flat it is above. */
export const onShoulders = ({ top = 1.53, low = 1.24, wide = 0.29, deep = 0.2, neck = 0.085, point = 0.05, lie = 2.4, from = -PI, to = PI } = {}) => (u, v) => {
  const angle = angleOf(u, from, to)
  const [sx, cz] = [sin(angle), cos(angle)]
  const t = max(v, 0)
  // Flat on the shoulders; on the breast it comes down at once.
  const round = 1 - (1 - min(t * 1.25, 1)) ** (2.4 + (lie - 2.4) * sx * sx)
  const [a, b] = [neck + (wide - neck) * round, neck + 0.003 + (deep - neck) * round]
  const r = 1 / hypot(sx / a, cz / b)
  const x = sx * r
  const lower = low - point * smooth(0.2, 0, abs(x)) + 0.02 * smooth(0.15, 0.33, abs(x))
  return [x, top - (top - lower) * v, cz * r - 0.012]
}
/** A bell from the waist: as the gown of `person.js`, between two angles; 0 is in front. `open` is how much each end goes back at the hem. */
export const bell = ({ top = 1.03, low = 0.05, wide = 0.36, deep = 0.31, from = -PI, to = PI, round = 1.25, waist = [0.186, 0.139], open = [0, 0] } = {}) => (u, v) => {
  const t = clamp(v, 0, 1.1)
  const back = Math.sign(to - from) * t ** 0.8
  const angle = angleOf(u, from + back * open[0], to - back * open[1])
  const [a, b] = [waist[0] + (wide - waist[0]) * t ** round, waist[1] + (deep - waist[1]) * t ** round]
  const r = 1 / hypot(sin(angle) / a, cos(angle) / b)
  return [sin(angle) * r, top - (top - low) * v, cos(angle) * r]
}
/** A strip in front (or behind, with `back`), that ends in a point. */
export const strip = ({ top = 1.0, low = 0.4, wide = 0.1, out = 0.165, away = 0.11, point = 0.06, round = 0.04, bell: curve = 1, x: aside = 0, back = false, spread = 0.24 } = {}) => (u, v) => {
  const a = u * 2 - 1
  const t = max(v, 0)
  const z = out + away * t ** curve - round * a * a
  return [aside + a * wide * (1 - spread / 2 + spread * t), top - (top - low) * v - (1 - abs(a)) * point * t ** 3, back ? -z : z]
}
/** From the shoulders to the heels, around the back. */
export const down = ({ top = 1.47, low = 0.12, wide = [0.2, 0.42], out = 0.03, shoulders = 0.11 } = {}) => (u, v) => {
  const a = u * 2 - 1
  const t = max(v, 0)
  const half = wide[0] + (wide[1] - wide[0]) * t ** 0.8
  // It lies on the shoulders above, and stands away from the heels below.
  return [a * half, top - (top - low) * v - 0.04 * (1 - a * a) * smooth(0.12, 0, t), -0.13 - out - 0.23 * t - 0.055 * smooth(0, 0.25, t) + shoulders * a ** 4 * (1 - 0.4 * t)]
}

// ---------------------------------------------------------------- on what is sculpted

/**
 * Folds on a field, each `[points, wide, high]` in metres, near its surface: a groove if `high`
 * is negative. Gives the field, and `depth(p)` from -1 to 1 for its paint.
 */
export function creased(field, folds) {
  const lines = folds.map(([points, wide, high]) => {
    const line = way(points, points.length * 3).map(({ u, p }) => {
      for (let i = 0; i < 8; i++) p = add(p, slope(field, p, 0.004), clamp(-field(...p), -0.03, 0.03) * 0.9)
      return { u, p }
    })
    const low = [0, 1, 2].map((e) => min(...line.map(({ p }) => p[e])) - wide)
    const top = [0, 1, 2].map((e) => max(...line.map(({ p }) => p[e])) + wide)
    return { line, wide, high, low, top }
  })
  const lifts = (x, y, z) => {
    let [up, deep] = [0, 0]
    for (const { line, wide, high, low, top } of lines) {
      if (x < low[0] || y < low[1] || z < low[2] || x > top[0] || y > top[1] || z > top[2]) continue
      let [best, at] = [wide * wide, 0]
      for (let i = 1; i < line.length; i++) {
        const [a, b] = [line[i - 1].p, line[i].p]
        const [ex, ey, ez] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
        const [wx, wy, wz] = [x - a[0], y - a[1], z - a[2]]
        const t = clamp((wx * ex + wy * ey + wz * ez) / (ex * ex + ey * ey + ez * ez || 1))
        const d = (wx - ex * t) ** 2 + (wy - ey * t) ** 2 + (wz - ez * t) ** 2
        if (d < best) [best, at] = [d, line[i - 1].u + (line[i].u - line[i - 1].u) * t]
      }
      if (best >= wide * wide) continue
      const h = high * ridge(Math.sqrt(best) / wide) * smooth(0, 0.22, at) * smooth(1, 0.72, at)
      if (h > 0) up = max(up, h)
      else deep = min(deep, h)
    }
    return up + deep
  }
  const most = max(...folds.map(([, , high]) => abs(high)))
  return {
    field: (x, y, z) => {
      const d = field(x, y, z)
      return abs(d) > 0.05 ? d : d - lifts(x, y, z)
    },
    depth: ([x, y, z]) => lifts(x, y, z) / most,
  }
}

/** The line where two surfaces cross, around the axis z of `at`: the edge of an opening. */
export function rim(one, two, at, size, count = 28) {
  return Array.from({ length: count + 1 }, (_, i) => {
    const a = (i / count) * PI * 2
    let p = outside(at, [sin(a) * size, cos(a) * size, 0])
    for (let k = 0; k < 40; k++) for (const field of [one, two]) p = add(p, slope(field, p, 0.004), clamp(-field(...p), -0.02, 0.02) * 0.7)
    return p
  })
}

/** Tufts of fur along a line, `[point, way it looks]`: they lie outwards and down, one on the other. */
export function fur(s, matter, spots, [dark, middle, light], { long = 0.075, wide = 0.024, seed = 3, fall = 0.55 } = {}) {
  const cast = dice(seed * 331 + 7)
  for (let i = 0; i < 4; i++) cast()
  for (const [p, n] of spots) {
    const reach = long * cast(0.8, 1.2)
    const go = unit(add(add(n, [0, -1, 0], fall), [cast(-0.3, 0.3), 0, cast(-0.3, 0.3)]))
    const at = place(p, go, [0, 1, 0])
    const tone = cast(0.55, 1.15)
    const bend = cast(-0.5, 0.5)
    const rings = [[-0.2, 0.8, 0], [0.35, 1, 0.016], [1, 0.05, -0.01]].map(([z, r, up]) =>
      [[-1, 0], [0, 0.9], [1, 0]].map(([x, y]) => outside(at, [(x * r + bend * z * z) * wide, y * r * wide + up, z * reach])))
    s.loft(matter, rings, (u, v) => mul(mix(mix(dark, middle, smooth(0, 0.6, u)), light, smooth(0.5, 1, u) * 0.75 + (v > 0.2 && v < 0.5 ? 0.2 * u : 0)), tone))
  }
}

/** How dark it is beside something that lies on it: 0 far away, 1 under it. */
export const beside = (d, reach = 0.03) => smooth(reach, 0, d)
