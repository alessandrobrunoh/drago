/** Numbers that look random and are always the same for the same seed. */
export function createRandom(seed: number): () => number {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let mixed = Math.imul(state ^ (state >>> 15), state | 1)
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61)
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296
  }
}

const corner = (x: number, y: number) => {
  const mixed = Math.imul(x, 374761393) + Math.imul(y, 668265263)
  const hashed = Math.imul(mixed ^ (mixed >>> 13), 1274126177)
  return ((hashed ^ (hashed >>> 16)) >>> 0) / 4294967296
}

/** Smooth from 0 to 1, with spots about one unit wide. */
export function noise(x: number, y: number): number {
  const [left, top] = [Math.floor(x), Math.floor(y)]
  const u = smooth(x - left)
  const v = smooth(y - top)
  const above = corner(left, top) * (1 - u) + corner(left + 1, top) * u
  const below = corner(left, top + 1) * (1 - u) + corner(left + 1, top + 1) * u
  return above * (1 - v) + below * v
}

const smooth = (share: number) => share * share * (3 - 2 * share)

/** From 0 to 1 while `value` goes from `from` to `to`. */
export const ramp = (from: number, to: number, value: number) =>
  smooth(Math.min(1, Math.max(0, (value - from) / (to - from))))
