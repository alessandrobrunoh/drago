import { AMBER, blend, clamp, gold, iron, paint, rgb, scale, shine, step, tones, type Carving, type Rgb, type Tones } from './materials.ts'
import { cracks, layers, noise } from './noise.ts'
import type { Material, Place } from './sculpture.ts'

/** What buildings and furniture are made of, with the same brush as the characters. */

export const OAK = tones(0x3a1b1a, 0x8f5a30, 0xe6ac66)
export const BEAM = tones(0x1f1016, 0x5b3627, 0xb57e4c)
export const LOG = tones(0x38201c, 0x9a6b41, 0xf0c281)
export const SEA_WOOD = tones(0x211c26, 0x625347, 0xb4a088)
export const PLASTER = tones(0x8b6766, 0xdcbd8c, 0xfff1cd)
export const STRAW = tones(0x6f3a14, 0xcf9331, 0xffe487)
export const RED_TILE = tones(0x4f1020, 0xb83a2a, 0xff9058)
export const BLUE_TILE = tones(0x17225c, 0x2f63ae, 0x86c8f2)
export const GREY = tones(0x35324a, 0x85808a, 0xe0d7c6)
export const DARK_STONE = tones(0x221f33, 0x575568, 0xa8a6b4)
export const WET = tones(0x141c38, 0x3d5273, 0x9dbdd0)
export const BRONZE = tones(0x3f1c18, 0x9c5a2c, 0xf2b566)
export const FLESH = tones(0x3d0d24, 0x96343c, 0xf0876c)
export const MEAT = tones(0x2a0820, 0x6d1f34, 0xc85a56)
export const PALE = tones(0x5a2236, 0xb5606a, 0xffb9a4)
export const BONE = tones(0x6a4a44, 0xcfb58c, 0xfff3cf)
export const SILK = tones(0x5f5268, 0xb8a796, 0xfff4dc)
export const MARBLE = tones(0x6d6796, 0xd6cfdc, 0xffffff)
export const WINE = tones(0x2d0622, 0x8a1734, 0xe8545a)
export const DAMASK = tones(0x1d0a2a, 0x4a1d45, 0x99456f)
export const LINEN = tones(0x8f84a8, 0xe6ddd6, 0xffffff)
export const WAX = tones(0xa88468, 0xf0dcae, 0xfffbe6)
export const LEAF = tones(0x17402f, 0x4a8a36, 0xbfe063)
export const ROPE = tones(0x4a2c1c, 0xb58850, 0xf6d79a)
export const SACK = tones(0x4a2f24, 0xa87c4c, 0xecca8c)
export const GLASS = tones(0x0c4a5c, 0x2ba3a6, 0xc6fff0)
export const NIGHT = tones(0x05040d, 0x141226, 0x343058)
export const BLUE = tones(0x0a35b0, 0x2b8dff, 0xd4f4ff)
export const VIOLET = tones(0x24104f, 0x5e34a8, 0xb98cf0)
export const GREEN = tones(0x0c3a30, 0x1f7a5a, 0x7fe0a4)
/** What burns: brighter than the ember of the characters, seen from afar. */
export const HOT = tones(0xc23205, 0xff7a10, 0xffd667)

/** Their feet are as light as the rest: the ground makes its own shade. */
const raised = (place: Place): Place => ({ ...place, tall: 0.55 + place.tall * 1.3 })
export const lift = ({ relief, paint }: Material): Material => ({ relief, paint: (place) => paint(raised(place)) })
export const brass = lift(gold)
export const black = lift(iron)

interface Recipe {
  colors: Tones
  rough?: number
  metal?: number
  contrast?: number
  relief?: Material['relief']
  /** Something over the plain colour. */
  over?: (color: Rgb, place: Place) => Rgb
}
export const made = ({ colors, rough = 0.8, metal = 0, contrast = 1.1, relief, over }: Recipe): Material => ({
  relief,
  paint(at) {
    const place = raised(at)
    const color = paint(colors, place, contrast)
    return { color: over ? over(color, place) : color, rough, metal }
  },
})

/** Wood with large veins along y. */
export const timber = (colors: Tones, seed = 1): Material => {
  const vein = (x: number, y: number, z: number) => {
    const bent = noise(x * 5, y * 3, z * 5, seed) * 0.6
    return noise(x * 34 + bent, y * 3.2, z * 34 + bent, seed + 1) * 0.75 + noise(x * 80, y * 6, z * 80, seed + 2) * 0.3
  }
  return made({
    colors,
    rough: 0.78,
    relief: (x, y, z) => 0.0042 * vein(x, y, z),
    over(color, { x, y, z }) {
      const v = vein(x, y, z)
      return blend(blend(color, colors[0], step(-0.12, -0.55, v) * 0.6), colors[2], step(0.25, 0.7, v) * 0.35)
    },
  })
}

/** Boards side by side along x, `wide` each. The veins go along y. */
export function boards(colors: Tones, wide: number, seed = 1): Material {
  const base = timber(colors, seed)
  const gap = (x: number) => (0.5 - Math.abs(x / wide - Math.floor(x / wide) - 0.5)) * wide
  return {
    relief: (x, y, z) => base.relief!(x, y, z) - 0.0055 * (1 - step(0.002, 0.008, gap(x))) + 0.002 * noise(Math.floor(x / wide), seed, 0, 7),
    paint(place) {
      const look = base.paint({ ...place, y: place.y + 3 * noise(Math.floor(place.x / wide), 4, seed, 9) })
      const shade = 1 + 0.2 * noise(Math.floor(place.x / wide), seed, 0, 8)
      const line = 1 - step(0.002, 0.007, gap(place.x))
      return { ...look, color: blend(scale(look.color, shade), scale(colors[0], 0.6), line * 0.85) }
    },
  }
}

export const plaster = made({
  colors: PLASTER,
  rough: 0.92,
  contrast: 0.7,
  relief: (x, y, z) => 0.0035 * layers(x * 9, y * 9, z * 9, 2, 201),
  over(color, { x, y, z }) {
    const old = step(0.12, 0.42, layers(x * 4.2, y * 5, z * 4.2, 2, 205))
    const damp = step(0.34, 0.12, y + 0.08 * noise(x * 11, 0, z * 11, 207))
    return blend(blend(color, rgb(0xc08a5c), old * 0.42), rgb(0x8a5a4a), damp * 0.5)
  },
})

export interface Course {
  /** Metres from the nearest joint. */
  far: number
  /** From -1 to 1, one for each stone. */
  id: number
}
/** Which stone of a wall in courses, `w` wide and `h` tall. */
export function course(u: number, v: number, w: number, h: number, seed = 0): Course {
  const row = Math.floor(v / h)
  const along = u / w + (row & 1) * 0.5 + 0.16 * noise(row, 5, 0, seed)
  const column = Math.floor(along)
  const [a, b] = [along - column, v / h - row]
  return { far: Math.min(Math.min(a, 1 - a) * w, Math.min(b, 1 - b) * h), id: noise(column, row, 3, seed) }
}

interface Wall {
  colors: Tones
  w: number
  h: number
  seed?: number
  moss?: number
  rough?: number
  /** Radius of a round wall. A flat one goes on around its corners. */
  round?: number
}
/** Big stones in courses, each with its own tone. */
export function masonry({ colors, w, h, seed = 11, moss = 0, rough = 0.85, round }: Wall): Material {
  const at = (x: number, y: number, z: number) => {
    const wave = 0.012 * noise(x * 9, y * 9, z * 9, seed)
    return course((round ? Math.atan2(x, z) * round : x + z) + wave, y + wave * 0.7, w, h, seed)
  }
  return made({
    colors,
    rough,
    contrast: 0.95,
    relief(x, y, z) {
      const { far, id } = at(x, y, z)
      return 0.0065 * step(0.001, 0.013, far) - 0.0045 + 0.0022 * id + 0.0022 * layers(x * 18, y * 18, z * 18, 2, seed + 1)
    },
    over(color, { x, y, z, up, edge }) {
      const { far, id } = at(x, y, z)
      let seen = scale(color, 1 + 0.2 * id)
      seen = blend(seen, colors[2], step(0.022, 0.01, far) * step(0.002, 0.008, far) * 0.3)
      seen = blend(seen, scale(colors[0], 0.7), step(0.008, 0.002, far) * 0.85)
      if (!moss) return seen
      const grows = step(0.05, 0.3, layers(x * 8, y * 8, z * 8, 2, seed + 3) + 0.3 * up - y * 0.5) * (1 - edge * 0.6)
      return blend(seen, blend(rgb(0x2c5a44), rgb(0x8fae48), clamp(0.5 + up * 0.5)), grows * moss)
    },
  })
}

/** A single cut stone, with a few cracks and maybe signs full of light. */
export function rocky(colors: Tones, carving?: Carving, rough = 0.86): Material {
  const split = (x: number, y: number, z: number) => {
    const shift = noise(x * 9, y * 9, z * 9, 5) * 0.25
    return cracks(x * 4.2 + shift, y * 4.2 + shift, z * 4.2, 43)
  }
  const plain = made({
    colors,
    rough,
    contrast: 1.15,
    relief: (x, y, z) => 0.0035 * layers(x * 13, y * 13, z * 13, 2, 33) - 0.005 * step(0.05, 0.012, split(x, y, z)),
    over: (color, { x, y, z }) => blend(
      scale(color, 1 + 0.12 * layers(x * 5, y * 5, z * 5, 2, 35)), scale(colors[0], 0.75), step(0.05, 0.012, split(x, y, z)) * 0.7,
    ),
  })
  if (!carving) return plain
  return {
    relief: (x, y, z) => plain.relief!(x, y, z) - 0.006 * step(carving.wide * 1.5, carving.wide * 0.7, carving.drawing(x, y, z)),
    paint(place) {
      const look = plain.paint(place)
      return { ...look, ...shine(look.color, carving.drawing(place.x, place.y, place.z), carving.wide, carving.light ?? AMBER) }
    },
  }
}

export interface Rows {
  wide: number
  tall: number
  seed: number
}
/** The tile of a roof on a point of its slope: y goes up, x along the ridge. */
export function tileAt(x: number, row: number, { wide, seed }: Rows): number {
  return Math.floor(x / wide + (row & 1) * 0.5 + 0.12 * noise(row, 2, 0, seed))
}
export const tiled = (colors: Tones, rows: Rows): Material => made({
  colors,
  rough: 0.66,
  contrast: 0.8,
  relief: (x, y, z) => 0.003 * noise(x * 26, y * 7, z * 7, rows.seed),
  over(color, { x, y }) {
    const row = Math.floor(y / rows.tall + 0.1)
    const id = noise(tileAt(x, row, rows), row, 1, rows.seed)
    const part = y / rows.tall + 0.1 - row
    const seen = blend(scale(color, 1 + 0.22 * id), colors[2], step(0.45, 1, id) * 0.3)
    // Dark where the next row hides it, bright on the edge that sticks out.
    return blend(blend(seen, colors[0], step(0.45, 1, part) * 0.5), colors[2], step(0.2, 0.04, part) * 0.35)
  },
})

/** Straw along y, in thick bundles. */
export const straw = made({
  colors: STRAW,
  rough: 0.95,
  contrast: 0.95,
  relief: (x, y, z) => 0.006 * noise(x * 42, y * 4, z * 6, 221) + 0.0035 * noise(x * 95, y * 7, z * 9, 222),
  over(color, { x, y, z }) {
    const stem = noise(x * 42, y * 4, z * 6, 221) + 0.5 * noise(x * 95, y * 7, z * 9, 222)
    return blend(blend(color, STRAW[0], step(-0.15, -0.85, stem) * 0.75), STRAW[2], step(0.25, 0.9, stem) * 0.55)
  },
})

/** Rope along y: its strands turn around it. */
export const rope = (colors: Tones = ROPE): Material => {
  const strand = (x: number, y: number, z: number) => Math.sin(y * 150 + Math.atan2(x, z) * 2)
  return made({
    colors,
    rough: 0.9,
    relief: (x, y, z) => 0.0035 * strand(x, y, z),
    over: (color, { x, y, z }) => blend(color, scale(colors[0], 0.8), step(-0.2, -0.9, strand(x, y, z)) * 0.8),
  })
}

/** Something soft and dull of one colour. */
export const soft = (colors: Tones, rough = 0.9): Material => made({
  colors,
  rough,
  relief: (x, y, z) => 0.0028 * layers(x * 14, y * 14, z * 14, 2, 61),
  over: (color, { x, y, z }) => scale(color, 1 + 0.14 * layers(x * 9, y * 9, z * 9, 2, 63)),
})

export interface Veins {
  /** How many of the veins still burn, from 0 to 1. */
  burn?: number
}
/** Wet muscle with veins on it. */
export function flesh(colors: Tones, { burn = 0 }: Veins = {}): Material {
  const fibre = (x: number, y: number, z: number) => noise(x * 20 + 2 * noise(x * 4, y * 4, z * 4, 81), y * 5, z * 20, 82)
  const vein = (x: number, y: number, z: number) => {
    const shift = 0.35 * noise(x * 7, y * 7, z * 7, 83)
    return cracks(x * 3.4 + shift, y * 2.6 + shift, z * 3.4 - shift, 84)
  }
  return {
    relief: (x, y, z) => 0.004 * fibre(x, y, z) + 0.004 * step(0.09, 0.02, vein(x, y, z)),
    paint(at) {
      const place = raised(at)
      const { x, y, z } = place
      const [f, v] = [fibre(x, y, z), vein(x, y, z)]
      let color = paint(colors, place, 1.15)
      color = blend(blend(color, colors[0], step(-0.1, -0.7, f) * 0.5), colors[2], step(0.3, 0.8, f) * 0.25)
      const isHot = burn > 0 ? step(1 - burn * 2, 1.25 - burn * 2, noise(x * 3, y * 3, z * 3, 87) + 0.1) : 0
      color = blend(color, rgb(0x4a1440), step(0.08, 0.025, v) * 0.55 * (1 - isHot))
      const look = { color, rough: 0.42, metal: 0 }
      if (!isHot) return look
      const lit = shine(color, v * 0.3, 0.012, HOT)
      return { ...look, color: blend(color, lit.color, isHot), glow: scale(lit.glow!, isHot) }
    },
  }
}

/** Old bone along y, yellow where it comes out of the flesh. */
export const bone = made({
  colors: BONE,
  rough: 0.6,
  relief: (x, y, z) => 0.003 * noise(x * 26, y * 5, z * 26, 91) + 0.0015 * noise(x * 60, y * 9, z * 60, 92),
  over(color, { x, y, z }) {
    const line = noise(x * 26, y * 5, z * 26, 91)
    return blend(color, rgb(0x8a5a48), step(-0.2, -0.75, line) * 0.55)
  },
})

/** White stone with veins, polished. */
export const marble = (colors: Tones = MARBLE): Material => {
  const vein = (x: number, y: number, z: number) => Math.abs(layers(x * 5 + y * 2, y * 4, z * 5 - y, 2, 95))
  return made({
    colors,
    rough: 0.34,
    contrast: 1,
    over: (color, { x, y, z }) => blend(color, blend(colors[0], colors[1], 0.35), step(0.07, 0.005, vein(x, y, z)) * 0.6),
  })
}

/** Cloth with a flower every `tall` metres, tone on tone. */
export const damask = (colors: Tones, tall: number): Material => {
  const flower = (x: number, y: number, z: number) => {
    const [u, v] = [(x + z) / tall * 1.5, y / tall]
    const row = Math.floor(v)
    const [a, b] = [u + (row & 1) * 0.5, v - row - 0.5]
    const c = a - Math.floor(a) - 0.5
    const far = Math.hypot(c * 1.2, b)
    return far - 0.27 - 0.11 * Math.cos(Math.atan2(c, b) * 4)
  }
  return made({
    colors,
    rough: 0.8,
    relief: (x, y, z) => 0.002 * step(0.03, -0.03, flower(x, y, z)),
    over: (color, { x, y, z }) => blend(color, colors[2], step(0.04, -0.03, flower(x, y, z)) * 0.34),
  })
}

/** Stripes of two colours, from a number that grows across them. */
export const striped = (a: Tones, b: Tones, across: (x: number, y: number, z: number) => number, rough = 0.85): Material => ({
  relief: (x, y, z) => 0.0015 * layers(x * 14, y * 14, z * 14, 2, 65),
  paint(at) {
    const place = raised(at)
    const t = across(place.x, place.y, place.z)
    const part = t - Math.floor(t)
    const isB = step(0.47, 0.5, part) * step(1, 0.97, part)
    return { color: blend(paint(a, place), paint(b, place), isB), rough, metal: 0 }
  },
})

/** Smooth and wet: glass, water, glaze. */
export const glossy = (colors: Tones, rough = 0.15): Material => made({
  colors,
  rough,
  contrast: 1.2,
  over: (color, { x, y, z }) => blend(color, colors[2], step(0.3, 0.55, layers(x * 5 + y * 9, y * 3, z * 5, 2, 141)) * 0.3),
})

export const bronze = made({
  colors: BRONZE,
  rough: 0.42,
  metal: 0.35,
  contrast: 1.2,
  relief: (x, y, z) => 0.002 * noise(x * 17, y * 17, z * 17, 3),
  // Green where the water stays.
  over: (color, { x, y, z, hidden }) => blend(color, rgb(0x3f8f7a), clamp(step(0.15, 0.5, layers(x * 9, y * 9, z * 9, 2, 145)) * 0.6 + hidden * 0.3)),
})

/** A light behind something: dull on the border, white in the middle. */
export const lit = (light: Tones, strength = 0.55): Material => ({
  paint({ x, y, z, edge }) {
    const t = clamp(0.5 + 0.55 * layers(x * 11, y * 11, z * 11, 2, 151) + edge * 0.3)
    const color = blend(light[1], light[2], t)
    return { color, rough: 0.6, metal: 0, glow: scale(color, strength) }
  },
})

/** Coals: black crusts, and the fire in the cracks between them. */
export const coals: Material = {
  relief: (x, y, z) => 0.005 * step(0.02, 0.12, cracks(x * 19, y * 19, z * 19, 161)),
  paint(place) {
    const far = cracks(place.x * 19, place.y * 19, place.z * 19, 161)
    const heat = step(0.3, 0.05, far)
    const color = blend(paint(NIGHT, raised(place), 1), blend(HOT[1], HOT[2], step(0.12, 0, far)), heat)
    return { color, rough: 0.9, metal: 0, glow: scale(blend(HOT[0], HOT[1], heat), heat) }
  },
}

/** Darker the deeper: what goes down where the ground cannot be cut. */
export const sunken = (material: Material, top: number, bottom: number): Material => ({
  relief: material.relief,
  paint(place) {
    const look = material.paint(place)
    const deep = step(top, bottom, place.tall)
    return { ...look, color: blend(look.color, [0.02, 0.015, 0.05], deep * 0.93), rough: look.rough + (1 - look.rough) * deep }
  },
})

/**
 * For the pieces of a wall: no bright edge where one is cut to meet the next, at
 * `end` along an axis of its frame.
 */
export const joined = (material: Material, end: number, axis: 'x' | 'y' = 'x'): Material => ({
  relief: material.relief,
  paint: (place) => material.paint({ ...place, edge: place.edge * step(end - 0.004, end - 0.02, Math.abs(place[axis])) }),
})
