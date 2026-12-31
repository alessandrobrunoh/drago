import { Vector3 } from 'three'
import { blend, clamp, gold, paint, rgb, scale, step, tones, type Rgb, type Tones } from './materials.ts'
import type { Model } from './models.ts'
import { cracks, dice, layers, noise } from './noise.ts'
import { Piece, type Material } from './sculpture.ts'
import { along, box, cone, ring, rock, Solid, trail } from './solid.ts'

/** Rocks, ores, crystals and what the ancients left. */

const GREY = tones(0x34325a, 0x8a889a, 0xe2dccf)
const DARK = tones(0x25223f, 0x65637c, 0xb9b6c2)
const SAND = tones(0x352e4c, 0x7f7672, 0xcdbd9c)
const MARBLE = tones(0x443e62, 0xa09a9c, 0xe9dec8)
const MOSS: readonly [Rgb, Rgb] = [rgb(0x254b34), rgb(0x86a53a)]

interface Surface {
  /** How large the cracks are: more means smaller stones. */
  cracks?: number
  moss?: number
  seed?: number
}

/** Rock with large cracks, and moss where the water stays. */
export function rocky(colors: Tones, { cracks: many = 3.4, moss = 0, seed = 0 }: Surface = {}): Material {
  const split = (x: number, y: number, z: number) => {
    const shift = noise(x * 8, y * 8, z * 8, seed + 5) * 0.25
    // Only some of the borders are cracks: the others would make it a wall.
    const isOpen = step(-0.15, 0.25, noise(x * 4.5, y * 4.5, z * 4.5, seed + 8))
    return cracks(x * many + shift, y * many * 0.8 + shift, z * many, seed + 41) + (1 - isOpen) * 0.3
  }
  const damp = (x: number, y: number, z: number, up: number) => layers(x * 8, y * 8, z * 8, 2, seed + 71) * 0.8 + up * 0.75 + moss - 1
  return {
    relief: (x, y, z) => 0.0032 * layers(x * 11, y * 11, z * 11, 2, seed + 30) - 0.006 * (1 - step(0.012, 0.06, split(x, y, z))),
    paint(place) {
      const { x, y, z, up, edge } = place
      let color = paint(colors, place, 1.25)
      // Wide patches, some warmer and some colder.
      const patch = layers(x * 5, y * 5, z * 5, 2, seed + 90)
      color = blend(color, [color[0] * 1.07, color[1] * 0.99, color[2] * 0.88], step(0.05, 0.4, patch) * 0.7)
      color = blend(color, [color[0] * 0.84, color[1] * 0.96, color[2] * 1.12], step(0.05, 0.4, -patch) * 0.8)
      color = blend(color, scale(colors[0], 0.65), (1 - step(0.012, 0.055, split(x, y, z))) * 0.85)
      if (moss) {
        const wet = damp(x, y, z, up)
        const tufts = noise(x * 34, y * 34, z * 34, 3) * 0.35 + noise(x * 70, y * 70, z * 70, 4) * 0.2
        // Dark on the border, as if it had a thickness.
        const green = blend(MOSS[0], MOSS[1], clamp(0.05 + up * 0.3 + step(0.02, 0.28, wet) * 0.45 + tufts + edge * 0.5))
        color = blend(color, scale(colors[0], 0.8), step(-0.05, 0.01, wet) * 0.6)
        color = blend(color, green, step(0, 0.03, wet + tufts * 0.08) * 0.95)
      }
      return { color, rough: 0.88, metal: 0 }
    },
  }
}

const SMALL = 1.5
const solidRock = (triangles: number, far: number, more: Partial<Model> = {}): Omit<Model, 'sculpt'> =>
  ({ triangles, far, size: 512, teams: 1, scale: SMALL, isGrounded: true, shell: 0.016, ...more })

/** Centre, half sizes and seed of a stone, as it is in the game, and how it leans. */
type Stone = readonly [x: number, y: number, z: number, a: number, b: number, c: number, seed: number, lean?: number, roll?: number]

/** Ledges, as where layers of stone came off. */
const ledges = (solid: Solid, seed: number): Solid =>
  new Solid((x, y, z) => {
    const d = solid.d(x, y, z)
    if (d > 0.08) return d - 0.03
    // Cut along planes that lean: straight blows, and only here and there.
    const high = (y * 3.1 + x * 1.1 - z * 0.7 + noise(x * 2.6, y * 2.6, z * 2.6, seed) * 1.5) * 1.15
    const level = Math.floor(high)
    const deep = noise(level * 3.3, x * 1.9, z * 1.9, seed + 3) * 0.5 + 0.5
    const next = noise((level + 1) * 3.3, x * 1.9, z * 1.9, seed + 3) * 0.5 + 0.5
    return (d + 0.062 * (deep + (next - deep) * step(0.8, 1, high - level))) * 0.75
  }, solid.r + 0.06, solid.cx, solid.cy, solid.cz)

/** Heaps are made a little narrower, so that they stay inside their tile. */
const FIT = 0.92

function heap(stones: readonly Stone[], cuts = 16, depth = 0.2): Solid[] {
  return stones.map(([x, y, z, a, b, c, seed, lean = 0, roll = 0]) => {
    const solid = rock((a * FIT) / SMALL, b / SMALL, (c * FIT) / SMALL, seed, cuts, depth, 0.006)
      .turn(lean, seed * 40, roll).at((x * FIT) / SMALL, y / SMALL, (z * FIT) / SMALL)
    return a > 0.25 ? ledges(solid, seed) : solid
  })
}

const boulder = (stones: readonly Stone[], colors: Tones, surface: Surface): Model => ({
  sculpt() {
    const piece = new Piece(0.0075)
    for (const solid of heap(stones)) piece.put(solid, rocky(colors, surface), 'rock')
    return [piece]
  },
  ...solidRock(1_800, 460),
})

interface Metal {
  colors: Tones
  metal: number
  /** Light of its own, as a share of its colour. */
  glow?: number
  /** Rust around the veins. */
  stain: Rgb
}
const COPPER: Metal = { colors: tones(0x6b1f0c, 0xd4672a, 0xffc07a), metal: 0.35, stain: rgb(0x3f8f7a) }
const IRON: Metal = { colors: tones(0x26202e, 0x7d7f8c, 0xf0f4f6), metal: 0.45, stain: rgb(0x8f3f22) }
const RARE: Metal = { colors: tones(0x04505c, 0x10b5a4, 0xb4ffe4), metal: 0.2, stain: rgb(0x1b6a78), glow: 0.5 }

/** Distance from a vein that goes around the rock, in metres. */
const veins = (seed: number) => (x: number, y: number, z: number) => {
  const wave = layers(x * 5, y * 5, z * 5, 2, seed) * 0.07
  const a = Math.abs(y * 0.8 + x * 0.55 + z * 0.12 - 0.27 + wave)
  const b = Math.abs(y * 0.5 - x * 0.75 + z * 0.42 - 0.2 + wave)
  return Math.min(a, b * 1.2)
}

function ore(stones: readonly Stone[], { colors, metal, glow = 0, stain }: Metal, seed: number): Model {
  const vein = veins(seed)
  const plain = rocky(DARK, { seed })
  const wide = (x: number, y: number, z: number) => 0.017 + 0.012 * noise(x * 9, y * 9, z * 9, seed + 2)
  const paintMetal: Material['paint'] = (place) => {
    const color = paint(colors, { ...place, edge: Math.max(place.edge, step(0.35, 0.7, noise(place.x * 30, place.y * 30, place.z * 30, seed)) * 0.6) }, 1.2)
    return { color, rough: 0.42, metal, ...(glow && { glow: scale(color, glow * (0.6 + place.edge)) }) }
  }
  const seamed: Material = {
    relief: (x, y, z) => plain.relief!(x, y, z) + 0.004 * (1 - step(-0.004, 0.004, vein(x, y, z) - wide(x, y, z))),
    paint(place) {
      const { x, y, z } = place
      const far = vein(x, y, z) - wide(x, y, z)
      if (far < 0) return paintMetal(place)
      const look = plain.paint(place)
      const near = 1 - step(0, 0.05, far)
      const color = blend(blend(look.color, stain, near * 0.55), scale(colors[0], 0.5), 1 - step(0.002, 0.008, far))
      return { ...look, color, ...(glow && { glow: scale(colors[1], near ** 2 * 0.12) }) }
    },
  }
  return {
    sculpt() {
      const piece = new Piece(0.0075)
      const body = heap(stones)
      for (const solid of body) piece.put(solid, seamed, 'rock')
      // Lumps of metal that come out of the veins, larger on top.
      const whole = body.reduce((all, solid) => all.add(solid))
      const next = dice(seed + 50)
      const found: Vector3[] = []
      for (let turn = 0; turn < 4_000 && found.length < 11; turn++) {
        const angle = next() * 2 * Math.PI
        const up = next() * 1.1 - 0.1
        const way = new Vector3(Math.cos(angle) * Math.sqrt(Math.max(0, 1 - up * up)), up, Math.sin(angle) * Math.sqrt(Math.max(0, 1 - up * up)))
        // From outside towards the middle, to the skin of the rock.
        const at = way.clone().multiplyScalar(0.9).add(new Vector3(0, 0.25, 0))
        for (let i = 0; i < 40; i++) at.addScaledVector(way, -Math.max(0.0005, whole.d(at.x, at.y, at.z) * 0.8))
        if (at.y < 0.06 || Math.abs(at.x) > 0.29 || Math.abs(at.z) > 0.29) continue
        if (vein(at.x, at.y, at.z) > 0.008 || found.some((other) => other.distanceTo(at) < 0.1)) continue
        found.push(at)
        const size = 0.036 + next() * 0.026
        const lump = rock(size, size * 0.9, size * 0.95, seed * 10 + found.length, 15, 0.16, 0.007)
        piece.put(lump.turn(next() * 90, next() * 90, 0).at(at.x, at.y, at.z), { paint: paintMetal }, 'rock')
        piece.put(rock(size * 0.62, size * 0.6, size * 0.62, seed * 10 + found.length + 40, 14, 0.16, 0.006)
          .at(at.x + (next() - 0.5) * 0.07, at.y + (next() - 0.3) * 0.05, at.z + (next() - 0.5) * 0.07), { paint: paintMetal }, 'rock')
      }
      return [piece]
    },
    ...solidRock(2_300, 580),
  }
}

/** A crystal along y from zero: six faces, and a point that is not in the middle. */
function shard(r: number, long: number, seed: number): Solid {
  const next = dice(seed)
  const sides = Array.from({ length: 6 }, (_, i) => {
    const angle = ((i + (next() - 0.5) * 0.35) / 6) * 2 * Math.PI
    return [Math.cos(angle), Math.sin(angle), r * (0.82 + next() * 0.2), long * (0.9 + next() * 0.16)] as const
  })
  return new Solid((x, y, z) => {
    let d = -y - long * 0.1
    for (const [a, c, far, top] of sides) {
      const out = x * a + z * c
      // Larger in the middle than at the foot.
      d = Math.max(d, (out - far * (0.72 + 0.34 * Math.min(1, Math.max(0, y / (long * 0.6))))) * 0.95, (out * 2.8 + y - top) * 0.33)
    }
    return d - 0.002
  }, long * 0.62 + r, 0, long * 0.5, 0)
}

const VIOLET = { deep: rgb(0x2a0a70), dark: rgb(0x5a1ec0), body: rgb(0x9a45ee), light: rgb(0xf2d2ff) }
/** Dark at the foot, white on the edges, and each face with its own tone. */
const violet = (long: number, seed: number): Material => ({
  paint({ x, y, z, edge, up }) {
    const face = Math.round((Math.atan2(z, x) / Math.PI) * 3)
    const tone = noise(face * 7.3, 3, seed, 8) * 0.22
    const t = clamp(y / long + tone + up * 0.12 + noise(x * 14, y * 5, z * 14, seed) * 0.12)
    let color = t < 0.45 ? blend(VIOLET.deep, VIOLET.dark, t / 0.45) : blend(VIOLET.dark, VIOLET.body, (t - 0.45) / 0.55)
    // Streaks of light inside.
    color = blend(color, VIOLET.light, step(0.42, 0.6, noise(x * 26 + y * 9, y * 5, z * 26, seed + 4)) * 0.35 * t)
    color = blend(color, VIOLET.light, clamp(edge * 0.9))
    return { color, rough: 0.2, metal: 0, glow: scale(color, 0.22 + 0.34 * t + edge * 0.3) }
  },
})

function crystal(): Piece[] {
  const piece = new Piece(0.0065)
  for (const solid of heap([[0.02, 0.04, 0, 0.42, 0.2, 0.4, 3], [-0.26, 0.05, 0.2, 0.18, 0.15, 0.17, 4], [0.24, 0.03, -0.23, 0.2, 0.13, 0.17, 5]])) {
    piece.put(solid, rocky(DARK, { seed: 4 }), 'rock')
  }
  for (const [x, z, leanX, leanZ, r, long, seed] of [
    [0, 0, 0.05, 0.03, 0.15, 1.62, 1], [0.15, 0.06, 0.32, 0.1, 0.115, 1.08, 2], [-0.15, 0.07, -0.34, 0.2, 0.11, 0.94, 3],
    [0.02, -0.16, 0.08, -0.42, 0.1, 0.84, 4], [0.05, 0.2, 0.14, 0.5, 0.085, 0.62, 5], [-0.18, -0.1, -0.5, -0.3, 0.075, 0.55, 6], [0.2, -0.1, 0.5, -0.3, 0.07, 0.5, 7],
  ] as const) {
    const from = new Vector3(x, 0.06, z).divideScalar(SMALL)
    piece.put(shard(r / SMALL, long / SMALL, seed), violet(long / SMALL, seed), 'rock', along(from, from.clone().add(new Vector3(leanX, 1, leanZ))))
  }
  return [piece]
}

/** A shaft with canals, around y. */
function shaft(low: number, high: number, r: number, canals = 12): Solid {
  const plain = cone(low, high, r * 1.04, r * 0.93)
  return new Solid((x, y, z) => {
    const d = plain.d(x, y, z)
    if (d > 0.04) return d
    // Only on the side: where the shaft broke it is full.
    const deep = 0.011 * Math.max(0, Math.cos(Math.atan2(x, z) * canals)) ** 1.5 * step(r * 0.7, r * 0.85, Math.hypot(x, z))
    return (d + deep) * 0.85
  }, plain.r, 0, plain.cy, 0)
}

/** Something that broke off: what is above a wavy plane that leans. */
const broken = (y: number, leanX: number, leanZ: number, seed: number) =>
  new Solid((a, b, c) => -(b - y - a * leanX - c * leanZ - 0.05 * noise(a * 9, 1, c * 9, seed) - 0.025 * noise(a * 22, 2, c * 22, seed)) * 0.7, 9)

const old = rocky(MARBLE, { cracks: 3, moss: 0.35, seed: 12 })
const inside = rocky(SAND, { cracks: 6, seed: 15 })

/** The plinth and the ring on which a column stands. */
function foot(piece: Piece): void {
  piece.put(box(0.3, 0.075, 0.3, 0.016).at(0, 0.055, 0).cut(rock(0.12, 0.12, 0.12, 6).at(0.31, 0.14, 0.29), 0.01), old, 'stone')
  piece.put(ring(0.218, 0.044).at(0, 0.165, 0), old, 'stone')
  piece.put(cone(0.13, 0.235, 0.232, 0.2, 0.232, 0.2).grow(0.004), old, 'stone')
}

function pillarOne(): Piece[] {
  const piece = new Piece(0.0072)
  foot(piece)
  const [k, r] = [1 / SMALL, 0.27 / SMALL]
  piece.put(shaft(0.2, 0.78, r).cut(rock(0.09, 0.1, 0.08, 9).at(0.16, 0.74, 0.12), 0.006), old, 'stone')
  piece.put(cone(0.7, 0.86, r * 0.9, r * 0.9).grow(-0.012), inside, 'stone')
  // The second drum slid a little, and broke.
  const drum = shaft(0.795, 1.6, r * 0.97).cut(broken(1.24, 0.85, -0.5, 4), 0.004)
  piece.put(drum.turn(0, 9, 1.5).at(0.012, 0, -0.01), old, 'stone')
  // What fell lies at the foot.
  for (const [x, y, z, size, seed] of [[0.36, 0.09, 0.34, 0.13, 3], [-0.38, 0.06, 0.38, 0.09, 4], [0.4, 0.05, -0.37, 0.08, 7]] as const) {
    piece.put(rock(size * k, size * 0.8 * k, size * k, seed, 12, 0.2, 0.008).turn(20, seed * 30, 12).at(x * k, y * k, z * k), old, 'stone')
  }
  return [piece]
}

function pillarTwo(): Piece[] {
  const piece = new Piece(0.0072)
  foot(piece)
  const r = 0.255 / SMALL
  const bite = rock(0.13, 0.2, 0.12, 21, 14, 0.2, 0.006).turn(10, 0, 20).at(0.18, 0.72, 0.1)
  piece.put(shaft(0.2, 1.24, r).cut(bite, 0.006), old, 'stone')
  piece.put(cone(0.3, 1.2, r * 0.8, r * 0.76), inside, 'stone')
  piece.put(ring(r * 0.99, 0.02).at(0, 1.175, 0), gold, 'stone')
  piece.put(ring(r * 1.05, 0.02).at(0, 0.29, 0), gold, 'stone')
  // The capital: a bowl, two rolls and a slab with a corner that is no more.
  const lost = rock(0.16, 0.16, 0.15, 8, 12, 0.2, 0.006).at(0.25, 1.45, 0.21)
  piece.put(cone(1.2, 1.33, r * 0.98, 0.235).cut(lost, 0.006), old, 'stone')
  for (const side of [1, -1]) {
    piece.put(cone(-0.21, 0.21, 0.052, 0.052).turn(90, 0, 0).at(side * 0.215, 1.315, 0).cut(lost, 0.006), old, 'stone')
  }
  piece.put(box(0.25, 0.042, 0.25, 0.012).at(0, 1.4, 0).cut(lost, 0.006), old, 'stone')
  return [piece]
}

/** Heights of the rows of stones of a wall, as sculpted. */
const ROWS = [0, 0.3, 0.565, 0.84, 1.09]
const mason = (seed: number) => rocky(SAND, { cracks: 3, moss: seed % 3 ? 0.3 : 0.12, seed })
/** A block between two corners. */
const block = (x0: number, x1: number, y0: number, y1: number, half: number, seed: number) =>
  box((x1 - x0) / 2, (y1 - y0) / 2, half, 0.02).at((x0 + x1) / 2, (y0 + y1) / 2, 0)
    .cut(rock(0.07, 0.07, 0.07, seed, 10, 0.2, 0.006).at(seed % 2 ? x0 : x1, y1 + 0.015, seed % 4 < 2 ? half : -half), 0.008)

function ruinPost(): Piece[] {
  const piece = new Piece(0.0075)
  const half = 0.298 / SMALL
  for (let row = 0; row < 4; row++) {
    // Each stone sits a little out of place, and every second one is narrower.
    const [y0, y1] = [ROWS[row]! + 0.004 - (row ? 0 : 0.04), ROWS[row + 1]! - 0.004]
    const size = half - (row % 2 ? 0.01 : 0)
    piece.put(block(-size, size, y0, y1, size, 31 + row).turn(0, [2, -3, 2, 4][row]!, 0), mason(row + 1), 'stone')
  }
  piece.put(box(half * 0.86, 0.5, half * 0.86).at(0, 0.54, 0), rocky(DARK), 'stone')
  // Half of the last stone, and what is left of the other half.
  const cap = box(half * 1.03, 0.07, half * 1.03, 0.018).at(0, 1.1, 0)
  piece.put(cap.cut(broken(1.12, 0.5, 0.25, 7), 0.006).turn(0, -4, 0), mason(6), 'stone')
  return [piece]
}

function ruinArm(): Piece[] {
  const piece = new Piece(0.0075)
  const [from, to, half] = [0.16 / SMALL, 0.5 / SMALL, 0.272 / SMALL]
  // The arm of the next tile is this one turned: at the border both have the same
  // section, flat, so that a stone goes on from one to the other.
  const inTile = box(1, 2, 1).at(to + 0.0015 - 1, 0.5, 0)
  for (let row = 0; row < 4; row++) {
    const [y0, y1] = [ROWS[row]! + 0.004 - (row ? 0 : 0.04), ROWS[row + 1]! - 0.004]
    const isLong = row % 2 === 0
    // The last row is lower: the posts stay taller than the wall.
    const top = row === 3 ? y1 - 0.045 : y1
    const stone = isLong
      ? box(0.4, (top - y0) / 2, half, 0.02).at(from + 0.4, (y0 + top) / 2, 0)
      : box((to - from) / 2, (top - y0) / 2, half * 0.97, 0.02).at((from + to) / 2 - 0.002, (y0 + top) / 2, 0)
    const solid = row === 3 ? stone.cut(rock(0.08, 0.05, 0.1, 5, 10, 0.2, 0.006).at(from + 0.09, top + 0.012, 0.08), 0.008) : stone
    piece.put(solid.keep(inTile), mason(row + 11), 'stone')
  }
  piece.put(box(0.4, 0.47, half * 0.86).at(from + 0.4, 0.53, 0).keep(inTile), rocky(DARK), 'stone')
  return [piece]
}

/** A stone with a canal, or a piece of it. */
const chips = (count: number, seed: number, reach: number, big: number): Stone[] => {
  const next = dice(seed)
  return Array.from({ length: count }, (_, i) => {
    const angle = (i / count) * 2 * Math.PI + next()
    const far = reach * Math.sqrt((i + 0.6) / count)
    const size = big * (1 - (0.62 * i) / count) * (0.8 + next() * 0.4)
    return [Math.cos(angle) * far, size * 0.42, Math.sin(angle) * far, size, size * (0.6 + next() * 0.25), size * (0.75 + next() * 0.3), seed + i, next() * 24 - 12, next() * 24 - 12]
  })
}

/** Small round stones: sculpted large and made small. */
function pebbles(): Piece[] {
  const piece = new Piece(0.008)
  const next = dice(4)
  for (const [x, z, r, k] of [[-0.12, 0.05, 0.3, 0], [0.32, 0.22, 0.21, 1], [0.24, -0.3, 0.17, 2], [-0.42, -0.22, 0.15, 0], [-0.28, 0.42, 0.12, 1], [0.05, 0.5, 0.08, 2], [0.52, -0.08, 0.09, 0]] as const) {
    const colors = [GREY, SAND, DARK][k]!
    piece.put(rock(r, r * 0.66, r * 0.85, Math.round(r * 100), 14, 0.12, 0.03).turn(next() * 14, next() * 180, 0).at(x, r * 0.32, z), rocky(colors, { cracks: 1.6, moss: k ? 0 : 0.3, seed: k }), 'rock')
  }
  return [piece]
}

const BONE = tones(0x6b5570, 0xd2bd98, 0xfff8df)
const bone: Material = {
  relief: (x, y, z) => 0.0016 * layers(x * 18, y * 18, z * 18, 2, 5),
  paint(place) {
    const { x, y, z } = place
    const dirt = step(0.05, 0.4, layers(x * 7, y * 7, z * 7, 2, 9) - place.tall * 1.2 + 0.2)
    return { color: blend(paint(BONE, place), rgb(0x6d5038), dirt * 0.5), rough: 0.72, metal: 0 }
  },
}

/** The skull of a beast with horns, ribs, and a thigh: twice as large as in the game. */
function bones(): Piece[] {
  const piece = new Piece(0.0075)
  const skull = rock(0.155, 0.13, 0.17, 3, 30, 0.05, 0.05).at(0, 0.15, 0)
    .add(box(0.075, 0.062, 0.15, 0.05).at(0, 0.09, 0.2), 0.06)
    .cut(rock(0.05, 0.045, 0.06, 2, 20, 0.05, 0.03).at(0.078, 0.155, 0.135), 0.02)
    .cut(rock(0.05, 0.045, 0.06, 2, 20, 0.05, 0.03).at(-0.078, 0.155, 0.135), 0.02)
    .cut(box(0.022, 0.03, 0.05, 0.015).at(0, 0.115, 0.35), 0.02)
  const turn = (solid: Solid) => solid.turn(-6, 48, 5).at(-0.2, -0.005, 0.12)
  piece.put(turn(skull), bone, 'bone')
  for (const side of [1, -1]) {
    piece.put(turn(trail([[side * 0.12, 0.22, -0.02, 0.045], [side * 0.24, 0.28, -0.04, 0.038], [side * 0.32, 0.38, 0.02, 0.025], [side * 0.31, 0.47, 0.09, 0.006]], 0.02)), bone, 'bone')
  }
  for (let i = 0; i < 4; i++) {
    const [x, z, size] = [0.12 + i * 0.13, -0.24 + i * 0.05, [0.9, 1, 0.92, 0.7][i]!]
    piece.put(trail([[x, 0.0, z - 0.2, 0.026], [x + 0.02, 0.24 * size, z - 0.17, 0.026], [x + 0.05, 0.38 * size, z - 0.02, 0.023], [x + 0.07, 0.36 * size, z + 0.13, 0.009]], 0.015), bone, 'bone')
  }
  piece.put(trail([[0.2, 0.05, 0.36, 0.05], [0.23, 0.045, 0.38, 0.03], [0.5, 0.045, 0.27, 0.03], [0.53, 0.05, 0.25, 0.052]], 0.03).add(rock(0.045, 0.04, 0.045, 5).at(0.18, 0.04, 0.31), 0.02), bone, 'bone')
  return [piece]
}

export const ROCKS: Record<string, Model> = {
  'boulder-1': boulder([[-0.05, 0.42, 0, 0.47, 0.74, 0.44, 11, 6, -8], [0.28, 0.2, 0.26, 0.24, 0.36, 0.23, 12], [-0.3, 0.1, 0.32, 0.17, 0.2, 0.16, 13]], GREY, { moss: 0.42, seed: 1 }),
  'boulder-2': boulder([[0.13, 0.38, -0.02, 0.34, 0.76, 0.36, 14, -5, -9], [-0.13, 0.3, 0.05, 0.31, 0.56, 0.36, 15, 0, 10], [0.12, 0.1, 0.33, 0.18, 0.2, 0.13, 16]], GREY, { moss: 0.12, seed: 2 }),
  'boulder-3': boulder([[0, 0.28, -0.02, 0.5, 0.48, 0.48, 17, 4, 5], [0.06, 0.8, -0.06, 0.38, 0.42, 0.36, 28, -8, 12], [-0.34, 0.12, 0.34, 0.15, 0.2, 0.15, 19]], GREY, { moss: 0.5, seed: 3 }),
  rubble: { sculpt: () => boulderPieces(chips(9, 60, 0.36, 0.21)), ...solidRock(1_500, 420) },
  'ore-1': ore([[-0.05, 0.42, 0, 0.47, 0.8, 0.46, 22, 5, 7], [0.27, 0.2, 0.24, 0.24, 0.36, 0.24, 23], [-0.3, 0.12, -0.3, 0.18, 0.24, 0.18, 24]], COPPER, 1),
  'ore-2': ore([[0.08, 0.38, -0.04, 0.4, 0.7, 0.42, 25, -6, -8], [-0.24, 0.24, 0.16, 0.27, 0.44, 0.29, 26, 0, 12], [0.32, 0.1, 0.32, 0.16, 0.2, 0.16, 27]], IRON, 2),
  'ore-3': ore([[0, 0.4, 0.02, 0.42, 0.72, 0.4, 28, 3, 9], [0.27, 0.18, -0.26, 0.23, 0.32, 0.22, 29], [-0.3, 0.16, 0.28, 0.2, 0.3, 0.2, 30]], RARE, 3),
  crystal: { sculpt: crystal, ...solidRock(2_000, 520) },
  'pillar-1': { sculpt: pillarOne, ...solidRock(2_300, 580) },
  'pillar-2': { sculpt: pillarTwo, ...solidRock(2_500, 600) },
  'ruin-post': { sculpt: ruinPost, ...solidRock(1_600, 420) },
  'ruin-arm': { sculpt: ruinArm, ...solidRock(1_300, 400) },
  pebbles: { sculpt: pebbles, triangles: 360, far: 0, size: 256, teams: 1, scale: 0.6, isGrounded: true, shell: 0.04 },
  bones: { sculpt: bones, triangles: 500, far: 0, size: 256, teams: 1, scale: 0.6, isGrounded: true, shell: 0.03 },
}

function boulderPieces(stones: readonly Stone[]): Piece[] {
  const piece = new Piece(0.0065)
  for (const solid of heap(stones, 12, 0.24)) piece.put(solid, rocky(GREY, { seed: 6 }), 'rock')
  return [piece]
}
