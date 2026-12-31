/** Stones: balls cut by a few planes, with edges worn by the rain. */
import { clamp, dot, melt, mix, hex, noise, unit } from './sculpt.js'

const [DARK, MIDDLE, LIGHT] = [hex(0x3a2c38), hex(0x85706c), hex(0xc9ad98)]

/** Sculpts a stone of radius `r` that rests at `x`, `z`, sunk a little in the ground. */
export function stone(statue, random, x, z, r) {
  const cuts = Array.from({ length: 9 }, () => unit([random(-1, 1), random(-0.5, 1), random(-1, 1)]))
  const field = (px, py, pz) => {
    const at = [px - x, py - r * 0.45, pz - z]
    let d = Math.hypot(...at) - r * 1.12
    for (const cut of cuts) d = -melt(-d, r * 0.82 - dot(at, cut), r * 0.09)
    return d
  }
  const [by, step] = [r * 1.2, r * 0.095]
  statue.sculpt('rocks', field, [[x - by, step, x + by], [-r * 0.2, step, r * 1.7], [z - by, step, z + by]], ([a, b, c], n) => {
    const light = clamp(0.45 + 0.35 * n[1] + 0.5 * (noise((a * 2.5) / r, (b * 2.5) / r, (c * 2.5) / r) - 0.5))
    return light < 0.5 ? mix(DARK, MIDDLE, light * 2) : mix(MIDDLE, LIGHT, light * 2 - 1)
  })
}
