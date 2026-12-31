import { blend, clamp, FIRE, paint, scale, step, tones, type Tones } from './materials.ts'
import { cracks, noise } from './noise.ts'
import type { Material, Place } from './sculpture.ts'

/** What covers the creatures: scales, horns, wings, hair. Painted like the clothes of the characters. */

export const RED = tones(0x801440, 0xdc3020, 0xff9c4c)
export const CRIMSON = tones(0x5c1248, 0xa81e3c, 0xf45c3c)
export const BELLY = tones(0xc06428, 0xf8b43c, 0xfff0b0)
export const HORN = tones(0x8c6070, 0xe0caa0, 0xfff8dc)
const MEMBRANE = tones(0x50185c, 0xa02c60, 0xf47050)

export const mixed = (a: Tones, b: Tones, t: number): Tones => [blend(a[0], b[0], t), blend(a[1], b[1], t), blend(a[2], b[2], t)]

type Colors = Tones | ((place: Place) => Tones)
const of = (colors: Colors, place: Place) => (typeof colors === 'function' ? colors(place) : colors)

/** Smooth skin of clean colour. */
export const hide = (colors: Colors, rough = 0.7): Material => ({
  paint: (place) => ({ color: paint(of(colors, place), place, 1), rough, metal: 0 }),
})

/** Scales `size` metres wide: a few large ones, in patches, on a smooth skin. */
export function scales(colors: Colors, size = 0.1, deep = 0.005): Material {
  const gap = (x: number, y: number, z: number) => cracks(x / size, y / size, z / size, 227)
  const drawn = (x: number, y: number, z: number) => step(0.08, 0.3, noise(x * 3.4, y * 3.4, z * 3.4, 229))
  return {
    relief: (x, y, z) => {
      const much = drawn(x, y, z)
      return much && deep * much * (step(0, 0.3, gap(x, y, z)) - 1)
    },
    paint(place) {
      const own = of(colors, place)
      const { x, y, z, edge, hidden } = place
      const color = paint(own, { ...place, edge: edge * 0.7, hidden: hidden * 0.6 }, 1.25)
      const much = drawn(x, y, z)
      return { color: much ? blend(color, own[0], (1 - step(0.05, 0.16, gap(x, y, z))) * much * 0.45) : color, rough: 0.7, metal: 0 }
    },
  }
}

/** Horns, claws and teeth: smooth, and thick. */
export const horn = (colors: Colors = HORN): Material => ({
  paint: (place) => ({ color: paint(of(colors, place), place, 1.1), rough: 0.6, metal: 0 }),
})

/** The skin of a wing. `far` goes from 0 at the wrist to 1 at the border, `ray` is an angle around the wrist. */
export function membrane(far: (x: number, z: number) => number, ray: (x: number, z: number) => number, colors = MEMBRANE): Material {
  return {
    paint(place) {
      const { x, z } = place
      const out = clamp(far(x, z))
      let color = paint(colors, place, 0.8)
      color = blend(color, colors[0], (1 - step(0.3, 0.36, out)) * 0.55)
      // Light passes where the skin is thin.
      color = blend(color, colors[2], step(0.76, 0.8, out + Math.sin(ray(x, z) * 14) * 0.05) * 0.55)
      return { color, rough: 0.68, metal: 0 }
    },
  }
}

/** Something that burns inside: embers, brighter in the middle of `heat`, from 0 to 1. */
export const furnace = (heat: (place: Place) => number, light: Tones = FIRE): Material => ({
  paint(place) {
    const { x, y, z } = place
    const hot = clamp(heat(place) + noise(x * 7, y * 7, z * 7, 257) * 0.3)
    const color = blend(blend(light[0], light[1], step(0.1, 0.5, hot)), light[2], step(0.5, 1, hot))
    // Almost black under its own light: with the one of the sun too, it would turn pink.
    return { color: scale(color, 0.25), rough: 0.8, metal: 0, glow: scale(color, 0.35 + hot * 0.65) }
  },
})
