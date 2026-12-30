import { cracks, layers, noise } from './noise.ts'
import type { Look, Material, Place } from './sculpture.ts'

/** Colours laid as if with a brush: light from above, coloured shadows, bright edges. */

type Rgb = readonly [number, number, number]

const rgb = (hex: number): Rgb => [(hex >> 16) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255]
const clamp = (x: number) => Math.max(0, Math.min(1, x))
const step = (a: number, b: number, x: number) => {
  const t = clamp((x - a) / (b - a))
  return t * t * (3 - 2 * t)
}
const blend = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
const scale = (a: Rgb, by: number): Rgb => [a[0] * by, a[1] * by, a[2] * by]

/** Shadow, body and light of a colour. */
type Tones = readonly [shadow: Rgb, body: Rgb, light: Rgb]
const tones = (shadow: number, body: number, light: number): Tones => [rgb(shadow), rgb(body), rgb(light)]

const STEEL = tones(0x262334, 0x666874, 0xdfe3e6)
const IRON = tones(0x17131f, 0x3b3843, 0x94929c)
const GOLD = tones(0x6e2408, 0xd97f12, 0xffd75e)
const STONE = tones(0x34304a, 0x80777c, 0xdacdb4)
const LEATHER = tones(0x2b1420, 0x784229, 0xcb8a52)
const FUR = tones(0x36222c, 0x91694a, 0xf0d6a2)
/** Blue and red: the two sides of a battle. */
const TEAMS = [tones(0x141f6e, 0x2463d6, 0x74c0ff), tones(0x5c0b2a, 0xcf2a26, 0xff8a55)]
const AMBER = tones(0xb82a02, 0xff6a08, 0xffb52e)

/** The strokes: wide, along the shape, never like dust. */
function paint([shadow, body, light]: Tones, { x, y, z, up, tall, edge, hidden }: Place, contrast = 1): Rgb {
  const stroke = layers(x * 13 + y * 5, y * 6, z * 13, 2, 11) * 0.2 + noise(x * 40, y * 15, z * 40, 14) * 0.07
  // Three steps with soft borders: more a drawing than a photograph.
  const lit = 0.47 + up * 0.36 * contrast + stroke
  let color = blend(shadow, body, step(0.08, 0.46, lit))
  color = blend(color, light, step(0.62, 1.02, lit) * 0.62)
  color = blend(color, light, edge * 0.92)
  color = blend(color, scale(shadow, 0.62), hidden * 0.85)
  // Darker at the feet, so that the eye goes to the head.
  return scale(color, 0.66 + 0.4 * step(0, 1.25, tall))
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

export interface Carving {
  drawing: Drawing
  /** Half the width of the line, in metres. */
  wide: number
}

/** A carved line full of embers. */
function shine(color: Rgb, distance: number, wide: number): Pick<Look, 'color' | 'glow'> {
  const core = 1 - step(wide * 0.7, wide, distance)
  const heart = 1 - step(0, wide * 0.7, distance)
  const halo = (1 - step(wide, wide * 5, distance)) ** 2
  const light = blend(AMBER[1], AMBER[2], heart)
  return {
    color: blend(blend(color, AMBER[0], halo * 0.55), light, core),
    glow: blend(scale(AMBER[0], halo * 0.22), light, core),
  }
}
const groove = (distance: number, wide: number, deep: number) => -deep * (1 - step(wide * 0.7, wide * 1.5, distance))

function metal(colors: Tones, shiny: number, rough: number): Material {
  return {
    relief: (x, y, z) => 0.0016 * noise(x * 17, y * 17, z * 17, 3),
    paint: (place) => ({
      color: paint(colors, place, 1.15),
      rough: rough - place.edge * 0.12 + place.hidden * 0.2,
      metal: shiny * (1 - place.hidden),
    }),
  }
}
export const steel = metal(STEEL, 0.32, 0.46)
export const iron = metal(IRON, 0.28, 0.52)
export const gold = metal(GOLD, 0.38, 0.4)

export function stone(carving?: Carving): Material {
  const split = (x: number, y: number, z: number) => {
    const shift = noise(x * 11, y * 11, z * 11, 5) * 0.22
    return cracks(x * 5.2 + shift, y * 5.2 + shift, z * 5.2, 41)
  }
  return {
    relief(x, y, z) {
      const high = 0.0035 * layers(x * 15, y * 15, z * 15, 2, 30) - 0.0055 * (1 - step(0.012, 0.055, split(x, y, z)))
      return carving ? high + groove(carving.drawing(x, y, z), carving.wide, 0.006) : high
    },
    paint(place) {
      const { x, y, z, up, edge } = place
      let color = paint(STONE, place, 1.2)
      // Moss in patches, where the water stays.
      const moss = step(0.16, 0.24, layers(x * 12, y * 12, z * 12, 2, 71)) * step(0.1, 0.5, up) * (1 - edge)
      color = blend(color, blend(rgb(0x2f5340), rgb(0x86a24a), clamp(up)), moss * 0.6)
      color = blend(color, scale(STONE[0], 0.7), (1 - step(0.012, 0.05, split(x, y, z))) * 0.75)
      const look: Look = { color, rough: 0.86, metal: 0 }
      return carving ? { ...look, ...shine(color, carving.drawing(x, y, z), carving.wide) } : look
    },
  }
}

export const leather: Material = {
  relief: (x, y, z) => 0.0014 * layers(x * 22, y * 22, z * 22, 2, 61),
  paint: (place) => ({ color: paint(LEATHER, place), rough: 0.7, metal: 0 }),
}

export interface ClothOptions {
  /** Metres from the border, inwards. The border is trimmed with gold. */
  border?: Drawing
  trim?: number
  emblem?: Carving
}

/** Cloth of the colour of the side. */
export function cloth({ border, trim = 0.028, emblem }: ClothOptions = {}): Material {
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
      const color = blend(paint(TEAMS[team]!, place, 1.1), paint(GOLD, place, 1), on)
      return { color, rough: 0.85 - on * 0.35, metal: on * 0.3 }
    },
  }
}

export const fur: Material = {
  relief: (x, y, z) => 0.015 * lock(x, y, z),
  paint(place) {
    const { x, y, z } = place
    const high = lock(x, y, z)
    const color = blend(paint(FUR, place, 0.9), FUR[2], step(0.25, 0.7, high) * 0.7)
    return { color: blend(color, FUR[0], step(-0.05, -0.55, high) * 0.8), rough: 0.95, metal: 0 }
  },
}
/** Locks as big as a finger. */
function lock(x: number, y: number, z: number): number {
  const wave = noise(x * 14, y * 14, z * 14, 100) * 0.03
  return noise((x + wave) * 46, y * 15, (z + wave) * 46, 101) * 0.8 + noise((x + wave) * 110, y * 30, (z + wave) * 110, 104) * 0.25
}

/** Black, for what is behind a visor. */
export const shadow: Material = { paint: () => ({ color: [0.03, 0.02, 0.05], rough: 1, metal: 0 }) }

export const ember: Material = {
  paint: ({ edge }) => ({ color: blend(AMBER[1], AMBER[2], 0.5 + edge / 2), rough: 0.5, metal: 0, glow: blend(AMBER[1], AMBER[2], 0.35) }),
}

/** A blade: bright on the edges, dark in the middle, with signs that burn. */
export function blade(carving: Carving, half: Drawing): Material {
  return {
    relief: (x, y, z) => groove(carving.drawing(x, y, z), carving.wide, 0.004),
    paint(place) {
      const { x, y, z } = place
      const color = blend(paint(STEEL, place, 0.5), STEEL[2], 1 - step(0.004, 0.02, half(x, y, z)))
      return { rough: 0.36, metal: 0.4, ...shine(color, carving.drawing(x, y, z), carving.wide) }
    },
  }
}
