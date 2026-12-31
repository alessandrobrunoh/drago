/**
 * The moths of the lighthouse: a thorax as thick as a bear, feathers instead of antennae, and
 * four wings that are looked at from above. Both are written at the size of the great one.
 */
import { Statue, blend, clamp, cross, dice, egg, hex, melt, mix, noise, onto, seg, smooth, sub, uniform, unit } from '../sculpt.js'
import { done, fang, fur, heat, pair, patches, ramp, rope, scattered, thread } from './tissue.js'

const NIGHT = hex(0x140a1c)

/** Where the wings are joined to the body, over its height. */
export const FORE = [0.24, 0.2, 0.2]
export const HIND = [0.2, 0.1, -0.12]

/**
 * How high the body is, and the wings lying flat, from their roots: `[x, z]`, where x goes out
 * and z to the front. The bones are in the middle of them.
 */
export const GREAT = {
  high: 1.55,
  fore: { lead: [[0, 0.16], [0.6, 0.62], [1.2, 0.98], [1.8, 1.12], [2.3, 0.86]], trail: [[0, -0.24], [0.62, -0.46], [1.24, -0.5], [1.84, -0.42], [2.24, 0.14]] },
  hind: { lead: [[0, 0.1], [0.6, 0.02], [1.15, -0.28], [1.4, -0.85]], trail: [[0, -0.34], [0.16, -0.95], [0.36, -1.62], [0.88, -1.6]] },
}
export const SMALL = {
  high: 2.75,
  fore: { lead: [[0, 0.2], [0.6, 0.72], [1.2, 0.95], [1.62, 0.66]], trail: [[0, -0.24], [0.6, -0.5], [1.2, -0.5], [1.58, 0.04]] },
  hind: { lead: [[0, 0.06], [0.55, -0.04], [1.0, -0.42]], trail: [[0, -0.3], [0.3, -0.85], [0.78, -0.98]] },
}

/** A smooth line through points of the plane. */
const bent = (points, t) => {
  const s = clamp(t) * (points.length - 1)
  const i = Math.min(Math.floor(s), points.length - 2)
  const f = s - i
  const at = (n) => points[clamp(n, 0, points.length - 1)]
  return [0, 1].map((e) => {
    const [p, q, r, u] = [at(i - 1)[e], at(i)[e], at(i + 1)[e], at(i + 2)[e]]
    return 0.5 * (2 * q + (r - p) * f + (2 * p - 5 * q + 4 * r - u) * f * f + (3 * q - p - 3 * r + u) * f ** 3)
  })
}

/** Where the veins are between the back border and the front one. */
const VEINS = [0.1, 0.27, 0.43, 0.59, 0.75, 0.9]

/**
 * One wing: thick in the middle and sharp at its border, which has a wave between each vein and
 * the next. `eye` is the false eye on it, `[x, z, radius]`.
 */
function wing(statue, name, { root, lead, trail, eye, long, wide, paint, columns, rows, wave, rings, sides = 16 }) {
  const flat = (u, v) => {
    const [a, b] = [bent(trail, v), bent(lead, v)]
    const [dx, dz] = [b[0] - a[0], b[1] - a[1]]
    const chord = Math.hypot(dx, dz)
    const near = VEINS.findIndex((at) => at > u)
    const [low, high] = [near < 1 ? 0 : VEINS[near - 1], near < 0 ? 1 : near < 1 ? VEINS[0] : VEINS[near]]
    const bow = Math.sin((Math.PI * (u - low)) / (high - low))
    // The outer border is round, and hangs between the veins.
    const out = smooth(0.72, 1, v) * (wave * 2.2 * Math.sin(Math.PI * u) + wave * (bow - 0.6))
    const back = smooth(0.24, 0, u) * smooth(0.25, 0.5, v) * wave * (Math.abs(Math.sin(v * Math.PI * 6)) - 0.5)
    return [a[0] + dx * u - (dx / chord) * back + (dz / chord) * out, a[1] + dz * u - (dz / chord) * back - (dx / chord) * out]
  }
  const border = (u, v) => Math.min(u * wide(v), (1 - u) * wide(v), (1 - v) * long)
  const far = ([x, z]) => Math.hypot(x - eye[0], z - eye[1]) / eye[2]
  const point = (u, v, side) => {
    const at = flat(u, v)
    const vein = VEINS.reduce((most, one) => Math.max(most, 1 - Math.abs(u - one) * wide(v) / 0.034), 0)
    const thick = 0.034 * Math.sqrt(clamp(border(u, v) / 0.07)) + 0.018 * Math.sqrt(vein) * smooth(0, 0.05, border(u, v)) * smooth(1, 0.8, v)
    const swell = 0.045 * smooth(1.05, 0.5, far(at))
    const y = 0.09 * Math.sin(Math.PI * u) * smooth(0, 0.25, v) - 0.1 * v * v + 0.015 * Math.sin(u * 19 + v * 5) * v
    return [root[0] + at[0], root[1] + y + side * (thick + swell), root[2] + at[1]]
  }
  for (const side of [1, -1]) {
    const [points, normals, colors, faces] = [[], [], [], []]
    for (let j = 0; j <= rows; j++) for (let i = 0; i <= columns; i++) {
      const [u, v] = [i / columns, j / rows]
      points.push(point(u, v, side))
      const [e, f] = [0.006, 0.006]
      const n = unit(cross(sub(point(u, Math.min(1, v + f), side), point(u, Math.max(0, v - f), side)), sub(point(Math.min(1, u + e), v, side), point(Math.max(0, u - e), v, side))))
      normals.push(n[1] * side < 0 ? n.map((k) => -k) : n)
      const at = flat(u, v)
      const vein = VEINS.reduce((most, one) => Math.max(most, 1 - Math.abs(u - one) * wide(v) / 0.03), 0)
      const c = paint({ u, v, border: border(u, v), far: far(at), vein, at })
      colors.push(side > 0 ? c : mix(c, NIGHT, 0.25))
      if (i < columns && j < rows) {
        const a = j * (columns + 1) + i
        faces.push([a, a + 1, a + columns + 2], [a, a + columns + 2, a + columns + 1])
      }
    }
    statue.put(name, points, normals, colors, faces)
    spot(side)
  }

  /** The false eye: rings of colour with a clean border, that follow the wing a little over it. */
  function spot(side) {
    const place = (x, z) => {
      let [u, v] = [0.5, 0.6]
      for (let i = 0; i < 12; i++) {
        const [at, du, dv] = [flat(u, v), flat(u + 0.01, v), flat(u, v + 0.01)]
        const [a, b, c, d] = [(du[0] - at[0]) * 100, (dv[0] - at[0]) * 100, (du[1] - at[1]) * 100, (dv[1] - at[1]) * 100]
        const [ex, ez, k] = [x - at[0], z - at[1], a * d - b * c]
        u = clamp(u + (ex * d - ez * b) / k, 0.02, 0.98)
        v = clamp(v + (ez * a - ex * c) / k, 0.02, 0.98)
      }
      const p = point(u, v, side)
      return [p[0], p[1] + side * 0.032, p[2]]
    }
    for (const [from, to, inner, outer, isLit] of rings) {
      const [points, colors, faces] = [[], [], []]
      for (const [i, r] of [from, to].entries()) for (let n = 0; n < sides; n++) {
        const turn = ((n + 0.5) / sides) * Math.PI * 2
        points.push(place(eye[0] + Math.cos(turn) * eye[2] * r, eye[1] + Math.sin(turn) * eye[2] * r))
        colors.push(i ? outer : inner)
        if (i) faces.push([n, ((n + 1) % sides) + sides, n + sides])
        if (i && from) faces.push([n, (n + 1) % sides, ((n + 1) % sides) + sides])
      }
      const part = (isLit ? 'glow' : 'spot') + (name === 'fore' ? 'Fore' : 'Hind')
      statue.put(part, points, points.map(() => [0, side, 0]), side > 0 || isLit ? colors : colors.map((c) => mix(c, NIGHT, 0.25)), faces)
    }
  }
}

/** Two feathers on the forehead: a stem, and barbs that become shorter towards its tip. */
function antenna(statue, stem, wide, barbs, [dark, light]) {
  const line = thread(stem, 12)
  fang(statue, 'antennae', line, (u) => mix(dark, light, 0.3 + 0.4 * u), { sides: 5 })
  for (let i = 0; i < barbs; i++) {
    const t = 0.1 + (0.86 * i) / barbs
    const at = line[Math.round(t * 12)]
    const way = unit(sub(line[Math.min(12, Math.round(t * 12) + 1)], line[Math.round(t * 12) - 1]))
    const side = unit(cross([0, 1, 0], way))
    const far = wide * Math.sin(Math.PI * (0.14 + 0.8 * t)) ** 0.7
    for (const s of [1, -1]) {
      const tip = (k, w, drop) => [0, 1, 2].map((e) => at[e] + side[e] * s * far * k + way[e] * far * w + (e === 1 ? -drop : 0))
      fang(statue, 'antennae', [[at[0], at[1], at[2], 0.024], [...tip(0.55, 0.2, -0.015), 0.027], [...tip(1, 0.62, 0.02), 0.003]], (u) => mix(dark, light, 0.25 + 0.75 * u), { sides: 4, flat: 0.6 })
    }
  }
}

function moth({ high, fore, hind }, { name, wings, tufts, coat, belly, head, antennae, legs, by }) {
  const statue = new Statue()
  const random = dice(21)
  const Y = high
  pair(statue, (half) => {
    for (const [part, plan, root] of [['fore', fore, FORE], ['hind', hind, HIND]]) {
      wing(half, part, { ...plan, ...wings[part], root: [root[0], Y + root[1], root[2]] })
    }
    antenna(half, antennae.stem.map(([x, y, z, r]) => [x, y + Y, z, r]), antennae.wide, antennae.barbs, antennae.dyes)
    for (const line of legs.lines) fang(half, 'legs', thread(line.map(([x, y, z, r]) => [x, y + Y, z, r]), 6), (u) => mix(legs.dyes[0], legs.dyes[1], u), { sides: 6, up: [0, 0, 1] })
  })

  const chest = egg([0, Y + 0.04, 0], coat.size)
  statue.sculpt('thorax', chest, uniform([-coat.size[0] - 0.05, Y - coat.size[1], -coat.size[2] - 0.05], [coat.size[0] + 0.05, Y + coat.size[1] + 0.1, coat.size[2] + 0.05], 0.05), () => coat.paint(0, 0.5, [0, Y, 0]))
  const roots = scattered(tufts, [0, Y + 0.04, 0], coat.size, ([x, y, z]) => y > Y - 0.16 && z < 0.4 && !(Math.abs(x) > 0.27 && y < Y + 0.12 && y > Y - 0.05))
  fur(statue, 'fur', chest, roots, {
    long: coat.long, wide: coat.wide, lift: 0.3, random, color: coat.paint,
    flow: ([x, y, z]) => unit([x * 1.4, (y - Y) * 0.7, -0.75 + z * 0.4]),
  })
  // A collar around the neck, that stands up like the one of a king.
  for (let i = 0; i < coat.collar; i++) {
    const turn = (i / coat.collar) * Math.PI * 2 + 0.1
    const [s, c] = [Math.sin(turn), Math.cos(turn)]
    if (c < -0.75) continue
    const long = coat.long * random(1.05, 1.35)
    const [r, z] = [coat.size[0] * 0.66, coat.size[2] * 0.72]
    const at = (out, back, w) => [s * (r + out), Y + 0.07 + c * (r + out) * 0.95, z + back, w]
    const tone = random()
    fang(statue, 'fur', [at(-0.04, 0.03, coat.wide), at(long * 0.45, 0.02, coat.wide * 1.25), at(long * 0.85, -0.1, coat.wide * 0.8), at(long * 1.05, -0.24, 0.004)], (u, v, p) => coat.paint(u * 0.9 + 0.1, tone, p), { sides: 5, up: [0, 0, 1], flat: 0.5 })
  }

  // The abdomen: fat rings, each over the next, down to a point.
  const line = thread(belly.line.map(([x, y, z, r]) => [x, y + Y, z, r]), 14)
  const spine = rope(line)
  const rings = (x, y, z) => {
    const { d, t } = spine(x, y, z)
    if (d > 0.15) return d
    const s = (t * belly.rings) % 1
    return (d - 0.035 * s ** 1.5 * smooth(1.02, 0.85, t) + 0.012 - 0.008 * Math.sin(Math.atan2(x, y - Y) * 16) * s) * 0.9
  }
  const [last, thick] = [line.at(-1), Math.max(...line.map((k) => k[3])) + 0.06]
  statue.sculpt('abdomen', rings, uniform([-thick, last[1] - 0.12, last[2] - 0.1], [thick, Y + thick, line[0][2] + 0.12], 0.032), (p, n) => {
    const { t } = spine(...p)
    const s = (t * belly.rings) % 1
    return mix(belly.paint(s, Math.floor(t * belly.rings), patches(p, 9)), NIGHT, 0.5 * smooth(0.12, 0, s) + 0.15 * (1 - n[1]))
  })

  // The head is little more than two eyes.
  const skull = blend(0.07, egg([0, Y + 0.1, 0.56], head.size), ...[1, -1].map((s) => egg([s * head.eye[0] * 0.8, Y + head.eye[1] + 0.02, head.eye[2] - 0.06], [head.eye[3] * 0.95, head.eye[3] * 1.05, head.eye[3] * 0.9])),
    ...[1, -1].map((s) => seg([s * 0.06, Y - 0.02, 0.72], [s * 0.075, Y - 0.17, 0.88], 0.07, 0.035)))
  const field = (x, y, z) => {
    const d = skull(x, y, z)
    return d > 0.1 ? d : melt(d, d - 0.02 * Math.abs(Math.sin(Math.atan2(x, y - Y - 0.1) * 7 + z * 9)) * smooth(0.8, 0.6, z), 0.01)
  }
  const wide = head.eye[0] + head.eye[3] + 0.08
  statue.sculpt('head', field, uniform([-wide, Y - 0.26, 0.26], [wide, Y + 0.46, 1.0], 0.03), (p, n) => ramp(head.dyes, 0.3 + 0.45 * patches(p, 8) + 0.25 * n[1]))
  for (const s of [1, -1]) {
    const [x, y, z, r] = head.eye
    const at = onto(skull, [s * (x + 0.09), Y + y + 0.02, z + 0.12], [0, 1, 0], -r * 0.35)
    statue.dome(head.isLit ? 'glowEyes' : 'eyes', at, r, r * 0.85, head.gaze, { sides: 14, rows: 5, tall: 1.12, bend: 1.75 })
    if (head.spark) statue.dome('glowEyes', onto(skull, [s * (x + 0.05), Y + y + 0.12, z + 0.2], [0, 1, 0], r * 0.42), r * 0.2, r * 0.1, () => head.spark, { sides: 6, rows: 2 })
  }
  return done(statue, name, { by, edges: { legs: 'leather' } })
}

const streaks = (u, v) => 0.6 * noise(u * 34, v * 7, 1) + 0.4 * noise(u * 70, v * 13, 5) - 0.5

/** The boss: a carpet with four eyes that hangs in the air. */
export function greatMoth() {
  const [plum, violet, lilac, cream, gold, rust] = [hex(0x2a1442), hex(0x5b3a86), hex(0xa98bd0), hex(0xf2dfc2), hex(0xd99632), hex(0x8e3a2c)]
  const paint = (far, wide) => ({ v, u, border, vein, far: d }) => {
    const s = streaks(u, v)
    // From the root: fur, dusk, a pale band, a dark border with a line of gold.
    let c = mix(plum, violet, clamp(0.35 + 1.3 * s + 0.7 * smooth(0.05, 0.5, v)))
    const zigzag = v * far - 0.62 + 0.09 * Math.abs(((u * 6) % 2) - 1)
    c = mix(c, cream, smooth(0.075, 0.04, Math.abs(zigzag)))
    c = mix(c, NIGHT, 0.8 * smooth(0.035, 0.015, Math.abs(zigzag + 0.1)))
    const edge = border + 0.05 * s
    c = mix(c, mix(lilac, cream, 0.25 + s), smooth(wide * 2.1, wide * 1.5, edge) * smooth(0.12, 0.35, v))
    c = mix(c, plum, smooth(wide * 1.12, wide * 0.98, edge) * smooth(0.1, 0.25, v))
    c = mix(c, mix(gold, rust, 0.3 + s), smooth(0.022, 0.01, Math.abs(border - wide * 0.55 - 0.02 * vein)) * smooth(0.15, 0.3, v))
    c = mix(c, NIGHT, 0.75 * smooth(0.045, 0.02, border))
    c = mix(c, NIGHT, 0.55 * smooth(0.2, 0.8, vein) * smooth(1.05, 1.25, d))
    return mix(c, NIGHT, smooth(1.35, 1.1, d))
  }
  const EYE = [
    [0, 0.36, NIGHT, NIGHT], [0.36, 0.5, heat(0.95), heat(0.76), true], [0.5, 0.73, heat(0.76), heat(0.38), true],
    [0.73, 0.85, NIGHT, NIGHT], [0.85, 1.02, cream, mix(cream, lilac, 0.6)], [1.02, 1.15, NIGHT, NIGHT],
  ]
  return moth(GREAT, {
    name: 'great-moth', by: 0.5, tufts: 104,
    wings: {
      fore: { eye: [1.36, 0.3, 0.4], long: 2.3, wide: (v) => 0.4 + 1.2 * Math.sin(Math.PI * Math.min(0.92, 0.1 + v * 0.8)), wave: 0.08, columns: 48, rows: 58, rings: EYE, paint: paint(2.3, 0.15) },
      hind: { eye: [0.84, -0.76, 0.27], long: 1.6, wide: (v) => 0.42 + 0.75 * Math.sin(Math.PI * Math.min(0.9, 0.1 + v * 0.7)), wave: 0.09, columns: 34, rows: 38, rings: EYE, paint: paint(1.6, 0.13) },
    },
    coat: {
      size: [0.36, 0.33, 0.47], long: 0.3, wide: 0.075, collar: 24,
      // Dark roots, pale tips, and on the back the shadow of a skull.
      paint: (u, tone, [x, y, z]) => {
        const skull = Math.max(smooth(0.13, 0.08, Math.hypot(Math.abs(x) - 0.14, z - 0.02)), smooth(0.07, 0.03, Math.hypot(x, (z + 0.2) * 0.6))) * smooth(1.68, 1.76, y)
        return mix(mix(mix(violet, cream, smooth(0, 0.45, u)), lilac, tone * 0.45), NIGHT, skull * 0.85)
      },
    },
    belly: {
      line: [[0, 0.0, -0.22, 0.27], [0, -0.03, -0.5, 0.285], [0, -0.1, -0.85, 0.235], [0, -0.18, -1.15, 0.15], [0, -0.22, -1.42, 0.03]], rings: 8,
      paint: (s, i, k) => (i % 2 ? mix(plum, violet, k) : mix(gold, rust, 0.65 - 0.6 * s + 0.3 * k)),
    },
    head: {
      size: [0.25, 0.22, 0.24], eye: [0.185, 0.15, 0.68, 0.155], dyes: [[0, NIGHT], [0.5, plum], [1, violet]], isLit: true,
      gaze: (k, turn) => heat(0.98 - 0.95 * k ** 1.6 - 0.1 * (Math.round(turn * 2.23) % 2) * smooth(0, 0.5, k)),
    },
    antennae: { stem: [[0.1, 0.27, 0.64, 0.045], [0.24, 0.47, 0.88, 0.036], [0.48, 0.6, 1.1, 0.028], [0.82, 0.58, 1.22, 0.012]], wide: 0.24, barbs: 11, dyes: [rust, gold] },
    legs: {
      dyes: [violet, NIGHT],
      lines: [
        [[0.14, -0.18, 0.28, 0.075], [0.32, -0.3, 0.46, 0.06], [0.3, -0.56, 0.5, 0.036], [0.24, -0.74, 0.62, 0.006]],
        [[0.16, -0.2, 0.08, 0.075], [0.4, -0.34, 0.14, 0.06], [0.38, -0.62, 0.16, 0.036], [0.3, -0.82, 0.24, 0.006]],
        [[0.14, -0.2, -0.12, 0.07], [0.34, -0.36, -0.22, 0.055], [0.32, -0.6, -0.3, 0.034], [0.26, -0.78, -0.26, 0.006]],
      ],
    },
  })
}

/** The small ones: a ball of fur, two large eyes, wings too short for it. */
export function smallMoth() {
  const [umber, brown, sand, cream, orange] = [hex(0x2e1620), hex(0x74402e), hex(0xcf9152), hex(0xf6e2bc), hex(0xd2622a)]
  const paint = (far, wide, field) => ({ v, u, border, vein, far: d }) => {
    const s = streaks(u, v)
    let c = mix(mix(brown, orange, 0.35), field, clamp(0.3 + 0.9 * s + 0.9 * smooth(0.1, 0.6, v)))
    c = mix(c, umber, 0.4 * smooth(0.2, 0.8, vein))
    c = mix(c, cream, smooth(wide * 1.65, wide * 1.4, border + 0.05 * s) * smooth(0.15, 0.4, v))
    c = mix(c, mix(umber, brown, 0.2 + s), smooth(wide * 1.12, wide * 0.96, border + 0.04 * s))
    return mix(c, umber, Math.max(smooth(1.5, 1.2, d), 0.7 * smooth(0.12, 0.05, Math.abs(v * far - 0.42))))
  }
  const EYE = [[0, 0.5, NIGHT, NIGHT], [0.5, 0.85, orange, mix(orange, sand, 0.6)], [0.85, 1.12, cream, cream]]
  return moth(SMALL, {
    name: 'moth', by: 0.45, tufts: 46,
    wings: {
      fore: { eye: [0.98, 0.24, 0.3], long: 1.62, wide: (v) => 0.44 + 1.0 * Math.sin(Math.PI * Math.min(0.9, 0.1 + v * 0.75)), wave: 0.09, columns: 30, rows: 32, rings: EYE, sides: 12, paint: paint(1.62, 0.16, sand) },
      hind: { eye: [0.58, -0.5, 0.2], long: 1.1, wide: (v) => 0.36 + 0.45 * Math.sin(Math.PI * Math.min(0.9, 0.1 + v * 0.7)), wave: 0.08, columns: 24, rows: 24, rings: EYE, sides: 10, paint: paint(1.1, 0.13, orange) },
    },
    coat: { size: [0.44, 0.41, 0.46], long: 0.34, wide: 0.115, collar: 15, paint: (u, tone) => mix(mix(brown, cream, smooth(0, 0.5, u)), sand, tone * 0.6) },
    belly: {
      line: [[0, -0.04, -0.25, 0.32], [0, -0.1, -0.5, 0.33], [0, -0.17, -0.8, 0.24], [0, -0.22, -1.08, 0.04]], rings: 5,
      paint: (s, i, k) => (i % 2 ? mix(brown, umber, k) : mix(sand, brown, 0.6 - 0.6 * s + 0.4 * k)),
    },
    head: {
      size: [0.33, 0.28, 0.28], eye: [0.2, 0.15, 0.7, 0.185], dyes: [[0, umber], [0.5, brown], [1, sand]], spark: heat(1),
      gaze: (k) => mix(hex(0x2a0f22), hex(0x8a2f2a), smooth(0.55, 1, k)),
    },
    antennae: { stem: [[0.12, 0.3, 0.62, 0.055], [0.3, 0.56, 0.84, 0.045], [0.6, 0.68, 0.96, 0.034], [0.92, 0.6, 0.98, 0.014]], wide: 0.28, barbs: 6, dyes: [brown, cream] },
    legs: {
      dyes: [brown, umber],
      lines: [
        [[0.16, -0.26, 0.28, 0.09], [0.3, -0.42, 0.4, 0.07], [0.26, -0.72, 0.44, 0.012]],
        [[0.18, -0.28, -0.05, 0.09], [0.36, -0.46, -0.05, 0.07], [0.3, -0.76, 0, 0.012]],
      ],
    },
  })
}
