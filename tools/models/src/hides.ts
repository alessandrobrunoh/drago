import { blend, clamp, FIRE, paint, scale, step, tones, type Tones } from './materials.ts'
import { cracks, layers, noise } from './noise.ts'
import type { Material, Place } from './sculpture.ts'

/** What covers the creatures: scales, horns, wings, hair. Painted like the clothes of the characters. */

export const RED = tones(0x420626, 0xba2614, 0xff8c3a)
export const CRIMSON = tones(0x2c0826, 0x86142a, 0xe2482a)
export const BELLY = tones(0x8c3410, 0xeea032, 0xffeeac)
export const HORN = tones(0x4c2c36, 0xcbb08a, 0xfff4d2)
const MEMBRANE = tones(0x260a36, 0x7c1840, 0xe0503a)

export const mixed = (a: Tones, b: Tones, t: number): Tones => [blend(a[0], b[0], t), blend(a[1], b[1], t), blend(a[2], b[2], t)]

type Colors = Tones | ((place: Place) => Tones)
const of = (colors: Colors, place: Place) => (typeof colors === 'function' ? colors(place) : colors)

/** Smooth skin, with strokes and little else. */
export const hide = (colors: Colors, rough = 0.6, deep = 0.0012): Material => ({
  relief: (x, y, z) => deep * layers(x * 20, y * 20, z * 20, 2, 211),
  paint: (place) => ({ color: paint(of(colors, place), place, 1), rough, metal: 0 }),
})

/** Scales `size` metres wide, each a small shield with a bright border above. */
export function scales(colors: Colors, size = 0.05, deep = 0.006): Material {
  const gap = (x: number, y: number, z: number) => {
    const shift = noise(x * 7, y * 7, z * 7, 223) * 0.35
    return cracks(x / size + shift, y / size + shift, z / size, 227)
  }
  /** They are drawn only here and there, as a painter does: the eye adds the others. */
  const drawn = (x: number, y: number, z: number) => 0.18 + 0.82 * step(-0.12, 0.3, layers(x * 4.5, y * 4.5, z * 4.5, 2, 229))
  return {
    relief: (x, y, z) => deep * drawn(x, y, z) * (step(0, 0.34, gap(x, y, z)) - 1),
    paint(place) {
      const own = of(colors, place)
      const { x, y, z, edge, hidden } = place
      const much = drawn(x, y, z)
      const at = gap(x, y, z)
      let color = paint(own, { ...place, edge: edge * 0.55, hidden: hidden * 0.6 }, 1.25)
      color = blend(color, own[2], step(0.3, 0.75, at) * much * 0.16)
      color = blend(color, own[0], (1 - step(0.02, 0.17, at)) * much * 0.42)
      return { color, rough: 0.55, metal: 0 }
    },
  }
}

/** Horns, claws and teeth: rings along `y`, and a dark or a light point. */
export function horn(colors: Colors = HORN, rings = 60): Material {
  return {
    relief: (x, y, z) => (rings ? 0.0022 * Math.sin((y + noise(x * 9, y * 9, z * 9, 233) * 0.03) * rings * 2) : 0),
    paint(place) {
      const own = of(colors, place)
      const { x, y, z } = place
      const vein = step(0.1, 0.6, noise(x * 40, y * 9, z * 40, 239))
      return { color: blend(paint(own, place, 1.1), own[0], vein * 0.28), rough: 0.42, metal: 0 }
    },
  }
}

/** The skin of a wing. `far` goes from 0 at the wrist to 1 at the border, `ray` is an angle around the wrist. */
export function membrane(far: (x: number, z: number) => number, ray: (x: number, z: number) => number, colors = MEMBRANE): Material {
  const vein = (x: number, z: number) => {
    const at = ray(x, z) * 9 + noise(x * 7, 0, z * 7, 241) * 0.7
    return Math.abs(at - Math.round(at))
  }
  return {
    relief: (x, _, z) => 0.0028 * (1 - step(0.02, 0.09, vein(x, z))),
    paint(place) {
      const { x, z } = place
      const out = clamp(far(x, z))
      let color = paint(colors, place, 0.8)
      color = blend(color, colors[0], (1 - step(0.05, 0.6, out)) * 0.7)
      // Light passes where the skin is thin.
      color = blend(color, colors[2], step(0.5, 1.05, out + noise(x * 9, 1, z * 9, 251) * 0.14) * 0.62)
      color = blend(color, colors[0], (1 - step(0.02, 0.12, vein(x, z))) * 0.45)
      return { color, rough: 0.68, metal: 0 }
    },
  }
}

/** Something that burns inside: embers, brighter in the middle of `heat`, from 0 to 1. */
export const furnace = (heat: (place: Place) => number, light: Tones = FIRE): Material => ({
  paint(place) {
    const { x, y, z } = place
    const hot = clamp(heat(place) + layers(x * 14, y * 14, z * 14, 2, 257) * 0.3)
    const color = blend(blend(light[0], light[1], step(0.1, 0.5, hot)), light[2], step(0.5, 1, hot))
    // Almost black under its own light: with the one of the sun too, it would turn pink.
    return { color: scale(color, 0.25), rough: 0.8, metal: 0, glow: scale(color, 0.35 + hot * 0.65) }
  },
})
