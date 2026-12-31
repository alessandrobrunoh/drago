import { BufferAttribute, BufferGeometry, Vector3 } from 'three'
import { ball, flat, hull, plate, put, smooth, Toy, type Point } from './toy.ts'

/**
 * What the three dungeons share. In metres: a tile goes from -0.5 to 0.5, and
 * who plays looks from +x and +z, so what has a face is turned with `FRONT`.
 */
export const FRONT = put([0, 0, 0], [0, 45, 0])

/** Inside things, behind eyes. */
export const DARK = flat(0x24163c)

const LINE = 0.015
/** Thinner on what lies on the ground: people fight over it. */
const THIN = 0.009

/** Darker at the foot, up to its true colour near the top. */
const lit = (tall: number, foot: number) => ({ y }: Vector3): number => foot + (1.05 - foot) * Math.max(0, Math.min(1, y / tall))

export const standing = (tall: number, foot = 0.74): Toy => new Toy({ line: LINE, shade: lit(tall, foot) })
export const lying = (): Toy => new Toy({ line: THIN })

/** Lays a drawing made in x and y on the ground: its top looks up, `turn` is around y. */
export const laid = (x: number, y: number, z: number, turn = 0) => [put([x, y, z], [0, turn, 0]), put([0, 0, 0], [-90, 0, 0])]

/** A round, uneven spot. */
export function spot(r: number, thick: number, seed: number, wobble = 0.16): BufferGeometry {
  const points = Array.from({ length: 8 }, (_, i) => {
    const a = (i / 8) * Math.PI * 2
    const far = r * (1 + wobble * Math.sin(a * 3 + seed) + wobble * 0.5 * Math.sin(a * 2 + seed * 2.3))
    return [Math.cos(a) * far, Math.sin(a) * far] as const
  })
  return plate(points, thick, { isRound: true, cut: thick * 0.45 })
}

/**
 * A piece of wall that goes on in the next tile: `corners` are its section, as
 * `[y, z]`. It has to be the same on both sides, because the next one is turned.
 * Its end becomes slowly smaller inside the next one: with a steep end, its dark
 * line would be seen between them.
 */
export function run(corners: readonly (readonly [y: number, z: number])[], from = 0): BufferGeometry {
  const middle = corners.reduce((sum, [y]) => sum + y, 0) / corners.length
  return hull(corners.flatMap(([y, z]) => [
    new Vector3(from, y, z), new Vector3(0.502, y, z), new Vector3(0.64, y - Math.sign(y - middle) * 0.03, z - Math.sign(z) * 0.03),
  ]))
}

/** The section of a beam from `low` to `high`, with its upper edges cut. */
export const beam = (low: number, high: number, half: number, cut = 0.03): [number, number][] =>
  [1, -1].flatMap((s): [number, number][] => [[low, s * half], [high - cut, s * half], [high, s * (half - cut)]])

/** Swollen in the middle, with four corners that come out. */
export function pillow(half: number, thick: number): BufferGeometry {
  // Eight sides: one point falls on each corner.
  const geometry = ball(1, 1, 1, 8)
  const at = geometry.getAttribute('position') as BufferAttribute
  for (let i = 0; i < at.count; i++) {
    const [x, y, z] = [at.getX(i), at.getY(i), at.getZ(i)]
    const long = Math.hypot(x, z)
    const square = long < 1e-4 ? 1 : (long / Math.max(Math.abs(x), Math.abs(z))) ** 1.15
    const out = half * long ** 0.6 / Math.max(long, 1e-4) * square
    at.setXYZ(i, x * out, y * thick, z * out)
  }
  return smooth(geometry)
}

/** Points on a circle, with the angle in degrees from +z towards +x. */
export const around = (count: number, r: number, y = 0, from = 0): { at: Point; turn: number }[] =>
  Array.from({ length: count }, (_, i) => {
    const turn = from + (i * 360) / count
    const a = (turn * Math.PI) / 180
    return { at: [Math.sin(a) * r, y, Math.cos(a) * r], turn }
  })
