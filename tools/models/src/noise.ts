/** Repeatable noises: the same model comes out every time. */

function hash(x: number, y: number, z: number, seed: number): number {
  let h = Math.imul(x, 0x27d4eb2d) ^ Math.imul(y, 0x165667b1) ^ Math.imul(z, 0x9e3779b1) ^ Math.imul(seed, 0x85ebca6b)
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d)
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39)
  return ((h ^ (h >>> 15)) >>> 0) / 4294967296
}

const ease = (t: number) => t * t * (3 - 2 * t)
const mix = (a: number, b: number, t: number) => a + (b - a) * t

/** From -1 to 1. One wave for each unit. */
export function noise(x: number, y: number, z: number, seed = 0): number {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  const [u, v, w] = [ease(x - i), ease(y - j), ease(z - k)]
  const row = (b: number, c: number) => mix(hash(i, j + b, k + c, seed), hash(i + 1, j + b, k + c, seed), u)
  return mix(mix(row(0, 0), row(1, 0), v), mix(row(0, 1), row(1, 1), v), w) * 2 - 1
}

/** Noises one over the other, each twice as thin. About from -1 to 1. */
export function layers(x: number, y: number, z: number, count: number, seed = 0): number {
  let [sum, size, total] = [0, 1, 0]
  for (let i = 0; i < count; i++) {
    sum += noise(x, y, z, seed + i) * size
    total += size
    size *= 0.5
    x *= 2.03
    y *= 2.03
    z *= 2.03
  }
  return sum / total
}

/** Distance from the borders of cells thrown at random: 0 on the crack. */
export function cracks(x: number, y: number, z: number, seed = 0): number {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  let [first, second] = [9, 9]
  for (let a = i - 1; a <= i + 1; a++) {
    for (let b = j - 1; b <= j + 1; b++) {
      for (let c = k - 1; c <= k + 1; c++) {
        const dx = a + hash(a, b, c, seed) - x
        const dy = b + hash(a, b, c, seed + 1) - y
        const dz = c + hash(a, b, c, seed + 2) - z
        const d = Math.sqrt(dx * dx + dy * dy + dz * dz)
        if (d < first) {
          second = first
          first = d
        } else if (d < second) second = d
      }
    }
  }
  return second - first
}

/** Numbers from 0 to 1, always the same for a seed. */
export function dice(seed: number): () => number {
  let n = 0
  return () => hash(n++, 17, 31, seed)
}
