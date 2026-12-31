import { Matrix4 } from 'three'
import { PALM, type Human } from './human.ts'
import type { Drawing } from './materials.ts'
import type { Material, Piece } from './sculpture.ts'
import { ball, box, egg, limb, Solid, trail } from './solid.ts'

/** Pieces that more than one character wears. */

export type Side = 1 | -1
export const endOf = (side: Side) => (side === 1 ? 'L' : 'R')

/** A sign, `tall` metres high, on the side of a shape that looks along +z. */
export const sign = (draw: (u: number, v: number) => number, tall: number, x = 0, y = 0): Drawing =>
  (a, b, c) => (c > 0 ? draw((a - x) / tall, (b - y) / tall) * tall : 1)

export const move = (x: number, y: number, z: number) => new Matrix4().makeTranslation(x, y, z)
export const spin = (x: number, y: number, z: number) => {
  const k = Math.PI / 180
  return new Matrix4().makeRotationY(y * k).multiply(new Matrix4().makeRotationX(x * k)).multiply(new Matrix4().makeRotationZ(z * k))
}

/** A big nail with a round head, that looks along +z. */
export const nail = (r: number) => egg(r, r, r * 0.75)

/** A plate that ends with a point, curved around the body. */
export function shield(w: number, h: number, thick: number): Solid {
  return box(w, h, thick, Math.min(thick * 0.9, 0.012))
    .cut(box(w * 2, h, 0.2).turn(0, 0, 32).at(w * 1.05, -h * 1.75, 0))
    .cut(box(w * 2, h, 0.2).turn(0, 0, -32).at(-w * 1.05, -h * 1.75, 0))
    .bend((x, y, z) => [x, y, z + x * x * 2.2], 0.85, 0.05)
}

/** A cone open at both ends: a sleeve, a collar, a robe. The half widths are those outside. */
export function tube(low: number, high: number, a0: number, a1: number, thick: number, c0 = a0, c1 = a1): Solid {
  const [middle, half] = [(low + high) / 2, (high - low) / 2]
  const slant = 1 / Math.hypot(1, Math.max(Math.abs(a1 - a0), Math.abs(c1 - c0)) / (high - low))
  return new Solid((x, y, z) => {
    const t = Math.max(0, Math.min(1, (y - low) / (high - low)))
    const [a, c] = [a0 + (a1 - a0) * t, c0 + (c1 - c0) * t]
    const near = Math.hypot(x / a, z / c)
    const far = Math.hypot(x / (a * a), z / (c * c))
    const side = (far < 1e-9 ? -Math.min(a, c) : (near * (near - 1)) / far) * slant
    return Math.max(Math.abs(side + thick / 2) - thick / 2, Math.abs(y - middle) - half)
  }, Math.hypot(half, Math.max(a0, a1, c0, c1)), 0, middle, 0)
}

/** Folds that open towards the ground, `deep` as a share of the width. */
export const folds = (solid: Solid, low: number, high: number, count: number, deep: number): Solid =>
  solid.bend((x, y, z) => {
    const open = Math.max(0, Math.min(1, (high - y) / (high - low)))
    const wave = 1 - deep * open * Math.sin(Math.atan2(x, z) * count)
    return [x * wave, y, z * wave]
  }, 0.8, 0.03)

/** A sheet that hangs: `at` gives its depth and `half` its half width at each height. */
export function sheet(low: number, high: number, thick: number, at: (x: number, y: number) => number, half: (y: number) => number, hem: (x: number) => number, depth: number): Solid {
  return new Solid((x, y, z) => {
    const side = (Math.abs(x) - half(y)) * 0.9
    const end = Math.max(y - high, low + hem(x) - y) * 0.85
    return Math.hypot((z - at(x, y)) * 0.68, Math.max(side + thick, end + thick, 0)) - thick
  }, Math.hypot((high - low) / 2, 0.55, 0.3), 0, (low + high) / 2, depth)
}

/** A crystal with eight faces, `b` half tall. */
export function gem(a: number, b: number, c = a): Solid {
  const slope = 1 / Math.hypot(1 / a, 1 / b, 1 / c)
  return new Solid((x, y, z) => (Math.abs(x) / a + Math.abs(y) / b + Math.abs(z) / c - 1) * slope - 0.002, Math.max(a, b, c) + 0.002)
}

/** A flat point that goes up along y from zero. */
export const spike = (wide: number, long: number, thick: number) =>
  new Solid((x, y, z) => Math.max((Math.abs(x) + Math.max(0, y) * (wide / long) - wide) * 0.9, (Math.abs(z) - thick + Math.abs(x) * 0.25) * 0.9, -y), long * 0.6 + wide, 0, long / 2, 0)

/** A feather along y from zero: narrow, then large, then round, with a rib in the middle. */
export function feather(wide: number, long: number, thick: number): Solid {
  const half = (y: number) => {
    const t = Math.max(0, Math.min(1, y / long))
    return wide * (0.45 + 0.55 * Math.min(1, t / 0.45)) * Math.sqrt(Math.max(0, 1 - Math.max(0, (t - 0.62) / 0.38) ** 2))
  }
  return new Solid((x, y, z) => {
    const depth = thick * (1.25 - 0.7 * Math.min(1, Math.abs(x) / wide)) + 0.004 * Math.max(0, 1 - Math.abs(x) / 0.008)
    // It bends inwards a little, like a real one.
    const middle = -1.1 * (y / long) ** 2 * long * 0.12 - x * x * 1.5
    return Math.max((Math.abs(x) - half(y)) * 0.6, (Math.abs(z - middle) - depth) * 0.8, -y, y - long)
  }, long * 0.62 + wide, 0, long / 2, 0)
}

export interface Glove {
  skin: Material
  /** Plates on the back and on the fingers, and the knuckles. */
  plate?: Material
  knuckle?: Material
}

/** A big hand, closed on a stick that goes along z. */
export function fist(body: Piece, human: Human, side: Side, { skin, plate, knuckle }: Glove): void {
  const hand = `hand.${endOf(side)}`
  const h = human.frame(hand)
  const out = -side
  body.put(box(0.042, 0.05, 0.066, 0.026).at(out * 0.03, 0.058, 0).add(limb([0, -0.02, 0], [out * 0.012, 0.04, 0], 0.056, 0.05), 0.03), skin, hand, h)
  if (plate) body.put(box(0.017, 0.05, 0.066, 0.015).at(out * 0.072, 0.058, 0).bend((x, y, z) => [x + out * z * z * 4, y, z], 0.85, 0.03), plate, hand, h)
  for (let i = 0; i < 4; i++) {
    const z = 0.052 - i * 0.0345
    const r = 0.0185 - Math.abs(i - 1.3) * 0.0012
    const around = (angle: number, big: number): [number, number, number] => {
      const a = (angle * Math.PI) / 180
      return [out * Math.cos(a) * big, PALM + Math.sin(a) * big, z]
    }
    const [a, b, c, d] = [around(8, 0.05), around(80, 0.049), around(160, 0.046), around(228, 0.041)]
    body.put(trail([[...a, r], [...b, r], [...c, r], [...d, r * 0.9]], 0.006), skin, hand, h)
    if (plate) body.put(limb(around(8, 0.061), around(68, 0.06), 0.0178, 0.0168), plate, hand, h)
    if (knuckle) body.put(ball(0.0215).at(...around(6, 0.061)), knuckle, hand, h)
  }
  body.put(
    trail([[out * 0.014, 0.05, 0.056, 0.025], [-out * 0.034, 0.08, 0.072, 0.0215], [-out * 0.05, 0.125, 0.045, 0.0185]], 0.008), skin, hand, h,
  )
}
