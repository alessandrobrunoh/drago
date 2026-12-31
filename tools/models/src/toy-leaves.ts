import { BufferAttribute, BufferGeometry, Vector3 } from 'three'
import { crease, type Point } from './toy.ts'

/** Shapes of what grows, over the ones of `toy.ts`: large leaves and skirts of them. */

function closed(points: readonly Point[], faces: readonly (readonly [number, number, number])[], edge: number): BufferGeometry {
  // Where a leaf ends, some points are the same: those triangles have no surface.
  const isSame = (a: number, b: number) => points[a]!.every((n, i) => Math.abs(n - points[b]![i]!) < 1e-6)
  const seen = faces.filter(([a, b, c]) => !isSame(a, b) && !isSame(b, c) && !isSame(a, c))
  const geometry = new BufferGeometry()
  geometry.setAttribute('position', new BufferAttribute(Float32Array.from(points.flat()), 3))
  geometry.setIndex(seen.flat())
  geometry.computeVertexNormals()
  return crease(geometry, edge)
}

export interface Leaf {
  long: number
  /** The widest it is, from side to side. */
  wide: number
  /** Degrees over the ground where it starts and where it ends: it bends between them. */
  bend: readonly [from: number, to: number]
  /** Width along it, from its foot to its tip, as shares of `wide`. */
  form?: readonly number[]
  /** How high its middle is over its sides: the light divides the two halves. */
  fold?: number
}

export const POINTED = [0.25, 0.85, 1, 0.62, 0] as const
export const FAN = [0.16, 0.74, 1, 0.5] as const
export const BLADE = [0.8, 1, 0] as const

/** A thick leaf that starts at zero and goes towards the positive z. */
export function leaf({ long, wide, bend: [from, to], form = POINTED, fold = 0.2 }: Leaf): BufferGeometry {
  const points: Point[] = []
  const faces: [number, number, number][] = []
  const step = long / (form.length - 1)
  let [y, z] = [0, 0]
  form.forEach((share, row) => {
    const angle = ((from + ((to - from) * row) / (form.length - 1)) * Math.PI) / 180
    if (row) {
      y += Math.sin(angle) * step
      z += Math.cos(angle) * step
    }
    const half = (share * wide) / 2
    // The middle comes out of the leaf, whichever way it looks.
    const high = half * 2 * fold
    points.push([-half, y, z], [0, y + Math.cos(angle) * high, z - Math.sin(angle) * high], [half, y, z])
  })
  for (let row = 0; row + 1 < form.length; row++) {
    const [a, b] = [row * 3, row * 3 + 3]
    for (const [p, q] of [[0, 1], [1, 2], [2, 0]] as const) faces.push([a + p, b + p, b + q], [a + p, b + q, a + q])
  }
  const last = points.length - 3
  faces.push([0, 1, 2], [last, last + 2, last + 1])
  return closed(points, faces, 38)
}

export interface Skirt {
  lobes: number
  r: number
  tall: number
  /** How far the cuts between the points go in, as a share of `r`. */
  notch?: number
  /** How much its middle comes out: more is rounder. */
  belly?: number
  /** Points of different length, always the same for a seed. */
  seed?: number
}

/** A pointed roof of leaves joined together, with its tip at `tall` and its points at zero. */
export function skirt({ lobes, r, tall, notch = 0.68, belly = 0.52, seed = 1 }: Skirt): BufferGeometry {
  const points: Point[] = [[0, tall, 0], [0, tall * 0.3, 0]]
  const faces: [number, number, number][] = []
  const columns = lobes * 2
  for (let i = 0; i < columns; i++) {
    const angle = (i / columns) * Math.PI * 2
    const isTip = i % 2 === 0
    const reach = isTip ? r * (0.9 + 0.1 * Math.sin(i * 2.4 + seed * 1.7)) : r * notch
    const middle = r * belly * (isTip ? 1.08 : 0.9)
    points.push([Math.sin(angle) * middle, tall * 0.42, Math.cos(angle) * middle])
    points.push([Math.sin(angle) * reach, isTip ? 0 : tall * 0.16, Math.cos(angle) * reach])
  }
  for (let i = 0; i < columns; i++) {
    const [a, b] = [2 + i * 2, 2 + ((i + 1) % columns) * 2]
    faces.push([0, a, b], [a, a + 1, b + 1], [a, b + 1, b], [1, b + 1, a + 1])
  }
  return closed(points, faces, 24)
}

/** Lighter at the top and darker at the foot, gently. */
export const upTo = (tall: number, low = 0.78, high = 1.08) => ({ y }: Vector3): number =>
  low + (high - low) * Math.max(0, Math.min(1, y / tall))
