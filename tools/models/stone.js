/** Stones: balls cut by planes, with edges worn by the rain, chips and a few deep cracks. */
import { add, dot, melt, mul, noise, smooth, sub, unit } from './sculpt.js'
import { coat, stops } from './sculptures/growth.js'

/** From the violet of the shade to the sand that the sun leaves on their tops. */
export const ROCK = stops([0, 0x211a2a], [0.28, 0x54475a], [0.52, 0x8d7d80], [0.78, 0xc2b0a2], [1, 0xf2e0c8])

/**
 * A stone of half sizes `r` around `at`. `cuts` planes shape it, more of them make it rounder;
 * `round` is how much their edges are worn, in metres; `cracks` how many run through it.
 */
export function rocky(random, { at, r, cuts = 12, round = 0.018, cracks = 0, rough = Math.min(...r) * 0.03, lean = [0, 0] }) {
  const spin = random(0, 6)
  // A large stone has large dents.
  const grain = 2.6 / Math.min(...r)
  const planes = Array.from({ length: cuts }, (_, i) => {
    // Spread evenly on a ball, then moved a little.
    const y = 1 - (2 * (i + 0.5)) / cuts
    const angle = spin + i * 2.39996 + random(-0.35, 0.35)
    const flat = Math.sqrt(1 - y * y)
    const n = unit([Math.cos(angle) * flat, y + random(-0.2, 0.2), Math.sin(angle) * flat])
    const world = n.map((v, axis) => v / r[axis])
    const long = Math.hypot(...world)
    return [...mul(world, 1 / long), random(0.68, 0.92) / long]
  })
  const splits = Array.from({ length: cracks }, () => {
    const n = unit([random(-1, 1), random(-0.35, 0.35), random(-1, 1)])
    return { n, far: random(-0.35, 0.35) * Math.min(...r), wave: random(0, 9) }
  })
  const deep = Math.min(...r) * 0.16
  const wide = deep * 0.42
  return (x, y, z) => {
    let p = sub([x, y, z], at)
    p = [p[0] - lean[0] * p[1], p[1], p[2] - lean[1] * p[1]]
    let d = -9
    for (const [a, b, c, far] of planes) {
      const one = a * p[0] + b * p[1] + c * p[2] - far
      if (one > d - round) d = d === -9 ? one : -melt(-d, -one, round)
    }
    if (d > 0.15) return d
    d += rough * 2 * (noise(x * grain + spin, y * grain, z * grain) - 0.5)
    for (const { n, far, wave } of splits) {
      const off = Math.abs(dot(p, n) - far - 0.05 * (noise(p[0] * 5 + wave, p[1] * 5, p[2] * 5) - 0.5))
      // Open here, closed there, and narrower the deeper it goes.
      const open = smooth(0.3, 0.6, noise(p[0] * 2.4 + wave, p[1] * 2.4 + 5, p[2] * 2.4))
      const groove = off - wide * open * (1 + d / deep)
      if (open > 0.05 && d > -deep) d = -melt(-d, groove, round * 0.5)
    }
    return d
  }
}

/** Sculpts a stone of radius `r` that rests at `x`, `z`, sunk a little in the ground. */
export function stone(statue, random, x, z, r) {
  const field = rocky(random, { at: [x, r * 0.45, z], r: [r * 1.15, r * random(0.95, 1.15), r * 1.1], cuts: 12, round: r * 0.09 })
  const [by, step] = [r * 1.25, r * 0.095]
  const paint = coat(field, ROCK, { base: 0.48, up: 0.28, worn: 0.4, wide: r * 0.1, brush: [3 / r, 2 / r, 3 / r], foot: 0 })
  statue.sculpt('rocks', field, [[x - by, step, x + by], [-r * 0.2, step, r * 1.7], [z - by, step, z + by]], paint)
}

/** Many fields as one shape: only what is near is melted. */
export const together = (fields, soft = 0.02) => (x, y, z) => {
  let d = 9
  for (const field of fields) {
    const one = field(x, y, z)
    if (one < d + soft) d = d === 9 ? one : melt(d, one, soft)
  }
  return d
}

/** A place inside a box: `at` in the middle, `half` sizes. For the grids of `Statue.sculpt`. */
export const frame = (at, half, step, ground = -0.05) => {
  const [low, high] = [sub(at, half), add(at, half)]
  return [0, 1, 2].map((axis) => [axis === 1 ? Math.max(low[1], ground) : low[axis], step, high[axis]])
}
