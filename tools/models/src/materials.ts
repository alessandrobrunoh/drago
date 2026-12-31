import { cracks, layers, noise } from './noise.ts'
import type { Look, Material, Place } from './sculpture.ts'

/** Colours laid as if with a brush: light from above, coloured shadows, bright edges. */

export type Rgb = readonly [number, number, number]

export const rgb = (hex: number): Rgb => [(hex >> 16) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255]
export const clamp = (x: number) => Math.max(0, Math.min(1, x))
export const step = (a: number, b: number, x: number) => {
  const t = clamp((x - a) / (b - a))
  return t * t * (3 - 2 * t)
}
export const blend = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
export const scale = (a: Rgb, by: number): Rgb => [a[0] * by, a[1] * by, a[2] * by]

/** Shadow, body and light of a colour. */
export type Tones = readonly [shadow: Rgb, body: Rgb, light: Rgb]
export const tones = (shadow: number, body: number, light: number): Tones => [rgb(shadow), rgb(body), rgb(light)]

const STEEL = tones(0x3f4470, 0x8791b0, 0xe6eef8)
const IRON = tones(0x2a2644, 0x544f70, 0xa6a4c0)
const GOLD = tones(0x9a4410, 0xe89a1c, 0xffe27a)
const STONE = tones(0x48446a, 0x928a96, 0xe2d8c4)
const LEATHER = tones(0x4a2432, 0x985838, 0xdc9c60)
const FUR = tones(0x5c3a40, 0xb48660, 0xf6deae)
/** Blue and red: the two sides of a battle. */
const TEAMS = [tones(0x1c2f9c, 0x2b74ec, 0x86ceff), tones(0x7c1038, 0xe0342e, 0xff9a66)]

export const SKIN = tones(0x9c4c44, 0xdc9870, 0xffd8ac)
export const WOOD = tones(0x4a2828, 0x8c5a36, 0xd09c60)
export const IVORY = tones(0x8a80b0, 0xe2d6c0, 0xfffbe8)
export const COAL = tones(0x241c3a, 0x4c4260, 0x8e84a4)
export const PLUM = tones(0x2a1850, 0x553a88, 0xa080d8)

/** The light of each rune. */
export const AMBER = tones(0xb82a02, 0xff6a08, 0xffb52e)
// Darker than it looks: the light makes pale what is too bright.
export const FIRE = tones(0x9c0800, 0xd82200, 0xffa01e)
export const HOLY = tones(0xc07a10, 0xffd25a, 0xfffbd8)
export const ARCANE = tones(0x5a10c8, 0xb04cff, 0xf0c8ff)

/** Three flat tones with a clear line between them, and bright edges: a drawing, without grain. */
export function paint([shadow, body, light]: Tones, { x, y, z, up, tall, edge, hidden }: Place, contrast = 1): Rgb {
  // The line between two tones waves a little, as if done by hand.
  const lit = 0.5 + up * 0.4 * contrast + noise(x * 7 + y * 3, y * 4, z * 7, 11) * 0.09
  let color = blend(blend(body, shadow, 0.72), body, step(0.24, 0.32, lit))
  color = blend(color, light, step(0.72, 0.8, lit) * 0.42)
  color = blend(color, light, step(0.3, 0.6, edge) * 0.85)
  color = blend(color, shadow, step(0.35, 0.7, hidden) * 0.8)
  // A little darker at the feet, so that the eye goes to the head.
  return scale(color, 0.84 + 0.2 * step(0, 1.1, tall))
}

/** Distance from a drawing made of lines, on the plane of a shape. */
export type Drawing = (x: number, y: number, z: number) => number

/** Lines through pairs of points `[ax, ay, bx, by]`. */
function lines(strokes: readonly (readonly [number, number, number, number])[]): (u: number, v: number) => number {
  return (u, v) => {
    let best = 9
    for (const [ax, ay, bx, by] of strokes) {
      const [dx, dy] = [bx - ax, by - ay]
      const t = clamp(((u - ax) * dx + (v - ay) * dy) / (dx * dx + dy * dy))
      best = Math.min(best, Math.hypot(u - ax - dx * t, v - ay - dy * t))
    }
    return best
  }
}

/** The sign of the stone rune: a mountain in a square, one unit tall. */
export const MOUNTAIN = lines([
  [-0.5, 0, 0, 0.5], [0, 0.5, 0.5, 0], [0.5, 0, 0, -0.5], [0, -0.5, -0.5, 0],
  [-0.24, -0.1, 0, 0.18], [0, 0.18, 0.24, -0.1],
])

/** The sign of the fire rune: a flame with another inside. */
export const FLAME = lines([
  [0.04, 0.5, 0.17, 0.2], [0.17, 0.2, 0.33, -0.06], [0.33, -0.06, 0.27, -0.36], [0.27, -0.36, 0, -0.5],
  [0, -0.5, -0.27, -0.36], [-0.27, -0.36, -0.33, -0.06], [-0.33, -0.06, -0.2, 0.14], [-0.2, 0.14, -0.1, 0.02], [-0.1, 0.02, 0.04, 0.5],
  [0.02, 0.0, 0.12, -0.2], [0.12, -0.2, 0, -0.34], [0, -0.34, -0.12, -0.2], [-0.12, -0.2, 0.02, 0.0],
])

const rays = lines(Array.from({ length: 8 }, (_, i) => {
  const [x, y] = [Math.sin((i * Math.PI) / 4), Math.cos((i * Math.PI) / 4)]
  const far = i % 2 ? 0.42 : 0.5
  return [x * 0.31, y * 0.31, x * far, y * far] as const
}))
/** The sign of the holy rune: a sun. */
export const SUN = (u: number, v: number) => Math.min(Math.abs(Math.hypot(u, v) - 0.19), rays(u, v))

const lids = lines([
  [-0.5, 0, -0.2, 0.2], [-0.2, 0.2, 0.2, 0.2], [0.2, 0.2, 0.5, 0], [0.5, 0, 0.2, -0.2], [0.2, -0.2, -0.2, -0.2], [-0.2, -0.2, -0.5, 0],
  [0, 0.32, 0, 0.5], [0, -0.32, 0, -0.5],
])
/** The sign of the arcane rune: an eye that never closes. */
export const EYE = (u: number, v: number) => Math.min(lids(u, v), Math.max(0, Math.hypot(u, v) - 0.05))

export interface Carving {
  drawing: Drawing
  /** Half the width of the line, in metres. */
  wide: number
  /** The light in the line: that of the stone rune, if nothing is said. */
  light?: Tones
}

/** A carved line full of light. */
export function shine(color: Rgb, distance: number, wide: number, tones: Tones = AMBER): Pick<Look, 'color' | 'glow'> {
  const core = 1 - step(wide * 0.7, wide, distance)
  const heart = 1 - step(0, wide * 0.7, distance)
  const halo = (1 - step(wide, wide * 5, distance)) ** 2
  const light = blend(tones[1], tones[2], heart)
  return {
    color: blend(blend(color, tones[0], halo * 0.55), light, core),
    glow: blend(scale(tones[0], halo * 0.22), light, core),
  }
}
const groove = (distance: number, wide: number, deep: number) => -deep * (1 - step(wide * 0.7, wide * 1.5, distance))

function metal(colors: Tones, shiny: number, rough: number, carving?: Carving): Material {
  return {
    relief: carving && ((x, y, z) => groove(carving.drawing(x, y, z), carving.wide, 0.004)),
    paint(place) {
      const color = paint(colors, place, 1.15)
      const look: Look = { color, rough: rough - place.edge * 0.12 + place.hidden * 0.2, metal: shiny * (1 - place.hidden) }
      return carving ? { ...look, ...shine(color, carving.drawing(place.x, place.y, place.z), carving.wide, carving.light) } : look
    },
  }
}
export const steel = metal(STEEL, 0.32, 0.46)
export const iron = metal(IRON, 0.28, 0.52)
export const gold = metal(GOLD, 0.38, 0.4)
export const carvedGold = (carving: Carving) => metal(GOLD, 0.38, 0.4, carving)
export const carvedIron = (carving: Carving) => metal(IRON, 0.28, 0.52, carving)

export function stone(carving?: Carving): Material {
  const split = (x: number, y: number, z: number) => {
    return cracks(x * 3.4, y * 3.4, z * 3.4, 41)
  }
  return {
    relief(x, y, z) {
      const high = -0.0055 * (1 - step(0.012, 0.055, split(x, y, z)))
      return carving ? high + groove(carving.drawing(x, y, z), carving.wide, 0.006) : high
    },
    paint(place) {
      const { x, y, z, up, edge } = place
      let color = paint(STONE, place, 1.2)
      // Moss in patches, where the water stays.
      const moss = step(0.2, 0.23, noise(x * 9, y * 9, z * 9, 71)) * step(0.1, 0.3, up) * (1 - edge)
      color = blend(color, rgb(0x7aa84a), moss * 0.8)
      color = blend(color, STONE[0], (1 - step(0.02, 0.04, split(x, y, z))) * 0.75)
      const look: Look = { color, rough: 0.86, metal: 0 }
      return carving ? { ...look, ...shine(color, carving.drawing(x, y, z), carving.wide, carving.light) } : look
    },
  }
}

/** Something soft of one colour. */
const plain = (colors: Tones, rough: number): Material => ({
  paint: (place) => ({ color: paint(colors, place), rough, metal: 0 }),
})
export const leather = plain(LEATHER, 0.7)
export const darkLeather = plain(COAL, 0.62)
export const skin: Material = { paint: (place) => ({ color: paint(SKIN, place, 0.85), rough: 0.62, metal: 0 }) }

/** Wood, with veins along y. */
export const wood: Material = {
  paint(place) {
    const vein = step(0.25, 0.35, noise(place.x * 26, place.y * 3, place.z * 26, 131))
    return { color: blend(paint(WOOD, place, 1.1), WOOD[0], vein * 0.35), rough: 0.75, metal: 0 }
  },
}

export interface ClothOptions {
  /** Another colour, in place of the one of the side. */
  colors?: Tones
  /** Metres from the border, inwards. The border is trimmed with gold. */
  border?: Drawing
  trim?: number
  emblem?: Carving
}

/** Cloth, of the colour of the side if nothing else is said. */
export function cloth({ colors, border, trim = 0.028, emblem }: ClothOptions = {}): Material {
  const sewn = (x: number, y: number, z: number) => {
    const d = border ? border(x, y, z) : 1
    const hem = 1 - step(trim, trim + 0.003, d)
    return Math.max(hem, emblem ? 1 - step(emblem.wide, emblem.wide + 0.003, emblem.drawing(x, y, z)) : 0)
  }
  return {
    relief: (x, y, z) => 0.0035 * sewn(x, y, z),
    paint(place) {
      const { x, y, z, team } = place
      const on = sewn(x, y, z)
      const color = blend(paint(colors ?? TEAMS[team]!, place, 1.1),paint(GOLD, place, 1), on)
      return { color, rough: 0.85 - on * 0.35, metal: on * 0.3 }
    },
  }
}

const hairy = (colors: Tones, deep: number): Material => ({
  relief: (x, y, z) => deep * lock(x, y, z),
  paint(place) {
    const { x, y, z } = place
    const high = lock(x, y, z)
    const color = blend(paint(colors, place, 0.9), colors[2], step(0.28, 0.36, high) * 0.55)
    return { color: blend(color, colors[0], step(-0.3, -0.38, high) * 0.55), rough: 0.95, metal: 0 }
  },
})
export const fur = hairy(FUR, 0.015)
export const beard = hairy(IVORY, 0.009)
/** Locks as big as a hand. */
function lock(x: number, y: number, z: number): number {
  const wave = noise(x * 9, y * 9, z * 9, 100) * 0.04
  return noise((x + wave) * 24, y * 8, (z + wave) * 24, 101)
}

/** Black, for what is behind a visor. */
export const shadow: Material = { paint: () => ({ color: [0.03, 0.02, 0.05], rough: 1, metal: 0 }) }

/** Light and nothing else. */
export const ember = (light: Tones): Material => ({
  paint: ({ edge }) => ({ color: blend(light[1], light[2], 0.5 + edge / 2), rough: 0.5, metal: 0, glow: blend(light[1], light[2], 0.35) }),
})

/** A stone full of light: dark below, white on the edges. */
export const crystal = (light: Tones): Material => ({
  paint(place) {
    const { x, y, z, up, edge } = place
    const cloud = 0.5 + layers(x * 16, y * 16, z * 16, 2, 151) * 0.5
    const inside = blend(light[0], light[1], clamp(0.35 + up * 0.35 + cloud * 0.4))
    const color = blend(inside, light[2], clamp(edge * 0.95 + step(0.62, 0.8, cloud) * 0.4))
    return { color, rough: 0.22, metal: 0, glow: scale(color, 0.55 + edge * 0.35) }
  },
})

/** A blade: bright on the edges, dark in the middle, with signs that burn. */
export function blade(carving: Carving, half: Drawing): Material {
  return {
    relief: (x, y, z) => groove(carving.drawing(x, y, z), carving.wide, 0.004),
    paint(place) {
      const { x, y, z } = place
      const color = blend(paint(STEEL, place, 0.5), STEEL[2], 1 - step(0.004, 0.02, half(x, y, z)))
      return { rough: 0.36, metal: 0.4, ...shine(color, carving.drawing(x, y, z), carving.wide, carving.light) }
    },
  }
}

/** For who paints other things with the same brushes. */
export { GOLD, IRON, LEATHER, lock, plain, STONE }
