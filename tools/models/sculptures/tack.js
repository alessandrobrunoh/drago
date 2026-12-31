/** What the mounts wear to be ridden: worked leather, bronze, and a cloth in the colour of the side. */
import { add, clamp, cross, hex, melt, mix, mul, noise, onto, outside, place, slope, smooth, sub, uniform, unit } from '../sculpt.js'
import { Flesh, coat, strap } from './flesh.js'

export const LEATHER = coat(hex(0x6b3c25), hex(0x3d211a), hex(0x9a5f38), [14, 14, 14])
export const DARK = coat(hex(0x3c2622), hex(0x241719), hex(0x5e3c2e), [14, 14, 14])
export const BRONZE = coat(hex(0xb47a3a), hex(0x744320), hex(0xe9b567), [18, 18, 18])
export const IRON = coat(hex(0x434656), hex(0x282a36), hex(0x6a6f84), [14, 14, 14])
const LINEN = hex(0xe4e0e6)
const LINEN_DARK = hex(0x9d98ad)

/** Under both: where two fields are, with a round edge. */
const both = (a, b, k) => -melt(-a, -b, k)

/**
 * The cloth under the saddle. `body` is what it lies on, `under` what it must not be pierced by.
 * `hem(z)` is the height of its lower edge, that is cut in tongues `tongue` metres long.
 */
export function cloth(carving, { body, under = body, from, to, hem, tongue = 0.17, deep = 0.05, step = 0.0165, reach, triangles = 850, trim = 460 }) {
  const statue = carving.piece(triangles)
  const fold = (y, z) => Math.sin(z * 27 + Math.sin(y * 5) * 1.3) * 0.012
  const lower = (z) => hem(z) - deep * (Math.abs(Math.sin(((z - from) / tongue) * Math.PI)) ** 0.7 - 0.5)
  // The edges in front and behind, `side` metres from the middle of the back.
  const first = (side) => to - 0.05 * smooth(0.2, 0, side)
  const last = (side) => from + deep * (0.5 - Math.abs(Math.sin((side / (tongue * 0.92)) * Math.PI + Math.PI / 2)) ** 0.7)
  const region = (x, y, z) => {
    const side = Math.abs(x)
    return Math.max(z - first(side), last(side) - z, lower(clamp(z, from, to)) - y)
  }
  const lies = (x, y, z) => {
    const low = smooth(0.42, 0, y - hem(z))
    return melt(body(x, y, z), under(x, y, z) + 0.012, 0.05) - fold(y, z) * low - 0.012 * low
  }
  const sheet = (off) => (x, y, z) => {
    const r = region(x, y, z)
    if (r > 0.07) return r
    const b = body(x, y, z)
    if (b > 0.14 || b < -0.1) return Math.abs(b) - 0.05
    return Math.max(both(r, lies(x, y, z) - off, 0.012), -b - 0.02)
  }
  const grid = uniform([-reach[0], reach[1], from - 0.06], [reach[0], reach[2], to + 0.05], step)
  statue.sculpt('team', sheet(0.024), grid, (p) => {
    const [x, y, z] = p
    const r = region(x, y, z)
    const v = noise(x * 13, y * 6, z * 13)
    let c = mix(LINEN, LINEN_DARK, 0.55 * smooth(0.45, 0.85, v) + 0.3 * smooth(0.004, -0.008, fold(y, z)))
    // A darker border, and all of it is dustier towards the ground.
    c = mul(c, (1 - 0.3 * smooth(-0.11, -0.09, r)) * (0.8 + 0.28 * smooth(0.0, 0.4, y - hem(z))))
    return c
  })
  border(carving.piece(trim), (x, y, z) => lies(x, y, z) - 0.024, { first, last, lower, from, to, top: reach[2] })
  return { region, lies: (x, y, z) => lies(x, y, z) - 0.024 }
}

/** A cord of gold along the edge of the cloth, sewn on `skin`: down in front, along the hem, up behind. */
function border(statue, skin, { first, last, lower, from, to, top }) {
  /** Where a line that comes from outside meets the cloth. */
  const meets = (start, way) => {
    let [a, b] = [0, 0.05]
    while (skin(...add(start, way, b)) > 0 && b < 0.9) [a, b] = [b, b + 0.04]
    for (let i = 0; i < 9; i++) skin(...add(start, way, (a + b) / 2)) > 0 ? (a = (a + b) / 2) : (b = (a + b) / 2)
    return add(start, way, b)
  }
  const points = []
  /** Around the body along an edge, from the middle of the back to the hem. */
  const around = (edge) => {
    const found = []
    for (let i = 0; i <= 11; i++) {
      const turn = (i / 11) * 1.9
      let p = [0, 0, edge(0)]
      for (let n = 0; n < 3; n++) p = meets([Math.sin(turn) * 0.75, top - 0.45 + Math.cos(turn) * 0.75, edge(Math.abs(p[0]))], [-Math.sin(turn), -Math.cos(turn), 0])
      if (p[1] < lower(clamp(p[2], from, to)) + 0.03) break
      found.push(p)
    }
    return found
  }
  points.push(...around(first))
  const [start, end] = [first(0.4), last(0.4)]
  const steps = Math.round((start - end) / 0.034)
  for (let i = 0; i <= steps; i++) {
    const z = start + ((end - start) * i) / steps
    points.push(meets([0.8, lower(clamp(z, from, to)), z], [-1, 0, 0]))
  }
  points.push(...around(last).reverse())
  for (const side of [1, -1]) {
    const line = points.map(([x, y, z]) => [x * side, y, z])
    statue.loft('plain', line.map((p, i) => {
      const out = slope(skin, p, 0.01)
      const along = sub(line[Math.min(i + 1, line.length - 1)], line[Math.max(i - 1, 0)])
      const wide = unit(cross(out, along))
      return [[-0.019, -0.012], [0, 0.02], [0.019, -0.012]].map(([a, b]) => add(add(p, wide, a), out, b))
    }), (u, v, p) => mix(BRONZE(p), hex(0xd9a04c), 0.5))
  }
}

/**
 * A war saddle. `seat` is where who rides sits, on `body`: a pad between a high front and a
 * high back, flaps on the sides `long` metres in front and behind, a girth.
 */
export function saddle(carving, { body, seat: [sy, sz], wide = 0.2, long = 0.155, flap = 0.95, girth = true, belly = body }) {
  const statue = carving.piece(900, ['spine'])
  const flesh = new Flesh(0.03)
  const s = sy - 0.02
  // The pad, narrow in front.
  flesh.limb([[0, s - 0.015, sz - 0.24, 0.085], [0, s - 0.06, sz - 0.06, 0.1], [0, s - 0.055, sz + 0.12, 0.085], [0, s, sz + 0.2, 0.065]], { k: 0.05 })
  flesh.limb([[0.1, s - 0.055, sz - 0.2, 0.085], [0.1, s - 0.085, sz - 0.02, 0.08], [0.07, s - 0.08, sz + 0.14, 0.065]], { k: 0.05 })
  // The back of the seat, a shield that holds the hips, with a thick rim; and the front one.
  const shield = (z, tall, half, lean, k) => {
    const arch = [[0, s + tall, z], [half * 0.55, s + tall * 0.8, z], [half, s + tall * 0.1, z - lean * tall], [half * 1.08, s - 0.12, z - lean * (tall + 0.12)]]
    flesh.limb(arch.map((p, i) => [...p, [0.034, 0.034, 0.032, 0.026][i]]), { k, tag: 'bow' })
    for (const x of [0, 0.34, 0.68]) flesh.lock([[half * x, s - 0.08, z - lean * (tall + 0.08), 0.07], [half * x * 0.9, s + tall * (0.86 - 0.25 * x), z, 0.055]], [0, 0.2, 1], { k: 0.03, flat: 0.42 })
  }
  shield(sz - 0.3, 0.13, wide * 0.95, -0.45, 0.012)
  shield(sz + 0.25, 0.12, wide * 0.66, 0.3, 0.012)
  const flaps = (x, y, z) => {
    // A tongue, round at its lower end.
    const round = long * 0.8
    const [a, b] = [Math.max(0, Math.abs(z - sz) - long + round), Math.max(0, flap + round - y)]
    const r = Math.sqrt(a * a + b * b) - round
    if (r > 0.07) return r
    const rim = 0.007 * smooth(-0.028, -0.02, r) - 0.006 * smooth(0.006, 0, Math.abs(r + 0.036))
    return both(r, body(x, y, z) - 0.05 - rim, 0.014)
  }
  const pads = flesh.field
  const whole = (x, y, z) => Math.max(melt(flaps(x, y, z), pads(x, y, z), 0.03), -body(x, y, z) - 0.03)
  statue.sculpt('leather', whole, uniform([-wide - 0.3, flap - 0.05, sz - 0.42], [wide + 0.3, sy + 0.2, sz + 0.34], 0.015), (p, n) => {
    const isBow = flesh.owner(p).tag === 'bow' && pads(...p) < flaps(...p) + 0.004
    return isBow ? DARK(p, n) : LEATHER(p, n)
  })
  const metal = (p, n) => BRONZE(p, n)
  // Studs on the back of the seat, a cap on the front.
  const outer = (x, y, z) => pads(x, y, z)
  for (const side of [-1, 1]) for (const [x, y] of [[0.05, 0.085], [0.125, 0.045], [0.18, -0.03]]) {
    statue.dome('metal', onto(outer, [x * side * wide / 0.2, s + y + 0.03, sz - 0.42], [0, 1, 0]), 0.017, 0.012, (r) => metal([x, y, r]), { sides: 7, rows: 2 })
  }
  statue.dome('metal', place([0, s + 0.15, sz + 0.262], [0, 1, 0.5]), 0.042, 0.032, (r, a) => metal([r, a, 0]), { sides: 9, rows: 3 })
  if (girth) {
    // It comes out from under the flaps and goes around the belly.
    const low = carving.piece(60)
    const points = [[-0.4, flap + 0.08, sz + 0.06], [-0.36, flap - 0.18, sz + 0.08], [-0.17, 0.62, sz + 0.09], [0, 0.55, sz + 0.09], [0.17, 0.62, sz + 0.09], [0.36, flap - 0.18, sz + 0.08], [0.4, flap + 0.08, sz + 0.06]]
    strap(low, 'leather', belly, points, 0.042, 0.016, DARK, { rows: 16, off: 0.006 })
  }
  return whole
}

/** A blanket rolled behind who rides, tied with two straps, low: long cloaks fall over it. */
export function bedroll(carving, body, [y, z], half, r) {
  const statue = carving.piece(420, ['hips', 'spine'])
  const flesh = new Flesh(0.02)
  flesh.limb([[0, y, z, r], [half * 0.6, y - 0.025, z, r], [half, y - 0.07, z, r * 0.94]])
  const [c, w] = [[half, y - 0.07, z], r]
  const roll = (x, py, pz) => {
    const side = Math.abs(x)
    const [a, b] = [py - (y - 0.07 * smooth(0, half, side)), pz - z]
    const turn = Math.atan2(a, b)
    // The end shows how it was rolled, and the straps sink in it.
    const end = side - half - 0.02
    const wound = 0.012 * smooth(-0.05, 0, end) * Math.cos(Math.sqrt(a * a + b * b) * 160 + turn)
    const tight = 0.016 * smooth(0.045, 0.01, Math.abs(side - half * 0.58))
    const crease = 0.006 * Math.sin(turn * 5 + side * 9)
    return both(flesh.far(x, py, pz) + tight - crease, end + wound, 0.025)
  }
  statue.sculpt('plain', roll, uniform([-c[0] - 0.08, y - 0.07 - w * 1.4, z - w * 1.4], [c[0] + 0.08, y + w * 1.25, z + w * 1.25], 0.0125),
    coat(hex(0x8d7a62), hex(0x5b4a44), hex(0xc0a883), [9, 20, 20]))
  for (const side of [-1, 1]) {
    const at = place([side * half * 0.58, y - 0.03, z], [side, 0, 0])
    const rings = Array.from({ length: 11 }, (_, i) => {
      const a = -0.6 + (i / 10) * 4.4
      return [[-1, -0.5], [-0.8, 1], [0.8, 1], [1, -0.5]].map(([u, v]) => outside(at, [Math.cos(a) * (r + v * 0.012 - 0.006), Math.sin(a) * (r + v * 0.012 - 0.006), u * 0.024]))
    })
    statue.loft('leather', rings, (u, v, p) => DARK(p))
  }
}

/** Little domes of bronze where they are put on a field. */
export function studs(statue, field, points, r = 0.017) {
  for (const p of points) statue.dome('metal', onto(field, p, [0, 1, 0], 0.012), r, r * 0.75, (a, b) => BRONZE([p[0] + a * 0.1, p[1], b]), { sides: 7, rows: 2 })
}
