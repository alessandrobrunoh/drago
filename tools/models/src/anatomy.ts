import { Matrix4, Vector3 } from 'three'
import type { Side } from './parts.ts'
import type { Material, Piece } from './sculpture.ts'
import { egg, hypot, limb, Solid, trail } from './solid.ts'

/** Pieces that more than one creature has. */

/** A trail, but in many parts: `flesh` measures only the ones that are near. */
export const links = (points: readonly (readonly [number, number, number, number])[]): Solid[] =>
  points.slice(1).map((b, i) => limb(points[i]!, b, points[i]![3], b[3]))

/** Many shapes melted into one body. The far ones are not measured. */
export function flesh(parts: readonly Solid[], k: number): Solid {
  const body = melted(parts, k)
  body.near = (x, y, z, reach) => {
    const few = parts.filter((part) => hypot(x - part.cx, y - part.cy, z - part.cz) - part.r < reach + k && part.d(x, y, z) * 0.6 < reach + k)
    return few.length && few.length < parts.length ? melted(few, k) : body
  }
  return body
}

function melted(parts: readonly Solid[], k: number): Solid {
  const low = new Vector3(9, 9, 9)
  const high = low.clone().negate()
  for (const { cx, cy, cz, r } of parts) {
    low.min(new Vector3(cx - r, cy - r, cz - r))
    high.max(new Vector3(cx + r, cy + r, cz + r))
  }
  const middle = low.clone().add(high).multiplyScalar(0.5)
  const r = Math.max(...parts.map((part) => middle.distanceTo(new Vector3(part.cx, part.cy, part.cz)) + part.r)) + k
  const all = new Solid((x, y, z) => {
    let best = 1e3
    for (const part of parts) {
      const [a, b, c] = [x - part.cx, y - part.cy, z - part.cz]
      const out = best + k + part.r
      if (out <= 0 || a * a + b * b + c * c > out * out) continue
      const d = part.d(x, y, z)
      const h = Math.max(k - Math.abs(best - d), 0) / k
      best = Math.min(best, d) - h * h * k * 0.25
    }
    return best
  }, r, middle.x, middle.y, middle.z)
  all.half = high.sub(low).multiplyScalar(0.5).addScalar(k / 2).toArray()
  return all
}

/** What is made for the left becomes the right one. */
export const mirrored = (side: Side, frame = new Matrix4()): Matrix4 =>
  side === 1 ? frame.clone() : new Matrix4().makeScale(-1, 1, 1).multiply(frame)

export interface Claws {
  hide: Material
  claw: Material
  /** Half the width of the paw, in metres. */
  size: number
  toes?: number
  /** How long the claws are, as a share of the size. */
  sharp?: number
}

/** A paw on the ground, that looks along +z: its toes are bent, with a claw each. */
export function paw(body: Piece, bones: string | readonly string[], frame: Matrix4, { hide, claw, size: s, toes = 3, sharp = 0.75 }: Claws): void {
  const parts = [egg(s * 0.92, s * 0.62, s).at(0, s * 0.56, 0)]
  for (let i = 0; i < toes; i++) {
    const t = toes === 1 ? 0 : (i / (toes - 1)) * 2 - 1
    const angle = t * 0.52
    const at = (far: number, y: number): [number, number, number] => [Math.sin(angle) * far + t * s * 0.38, y, Math.cos(angle) * far]
    parts.push(trail([[...at(s * 0.45, s * 0.62), s * 0.36], [...at(s * 1.05, s * 0.6), s * 0.33], [...at(s * 1.42, s * 0.3), s * 0.27]], s * 0.1))
    if (sharp > 0) {
      const from = s * 1.5
      const nail = trail([
        [...at(from, s * 0.34), s * 0.26], [...at(from + sharp * s * 0.5, s * 0.3), s * 0.19], [...at(from + sharp * s, s * 0.09), s * 0.06],
      ], s * 0.06)
      body.put(nail, claw, bones, frame)
    }
  }
  body.put(flesh(parts, s * 0.22).cut(new Solid((_, y) => y, 9).at(0, 0, 0), s * 0.05), hide, bones, frame)
}

/** Shapes set along a line, each with y out of the line: spines, plates. */
export function alongLine(points: readonly (readonly [number, number])[], count: number, put: (frame: Matrix4, share: number, i: number) => void): void {
  const long = points.slice(1).map(([y, z], i) => Math.hypot(y - points[i]![0], z - points[i]![1]))
  const whole = long.reduce((a, b) => a + b, 0)
  for (let i = 0; i < count; i++) {
    const share = count === 1 ? 0.5 : i / (count - 1)
    let left = share * whole
    let part = 0
    while (part < long.length - 1 && left > long[part]!) left -= long[part++]!
    const [a, b] = [points[part]!, points[part + 1]!]
    const t = left / long[part]!
    const [y, z] = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    // z goes back along the line, y out of it.
    const back = new Vector3(0, b[0] - a[0], b[1] - a[1]).normalize()
    const out = new Vector3(0, -back.z, back.y)
    put(new Matrix4().makeBasis(out.clone().cross(back), out, back).setPosition(0, y, z), share, i)
  }
}

export type Triple = readonly [number, number, number]

/** What is put here becomes `k` times larger, and what was in `from` goes in `to`: for heads. */
export function larger(body: Piece, k: number, from: Triple, to: Triple): Pick<Piece, 'put'> {
  return {
    put(solid, material, bones, frame = new Matrix4()) {
      const at = new Vector3().setFromMatrixPosition(frame).sub(new Vector3(...from)).multiplyScalar(k).add(new Vector3(...to))
      return body.put(solid.size(k), material, bones, frame.clone().setPosition(at))
    },
  }
}

/**
 * The frame of something stuck on a surface: from a point outside it goes
 * towards `to` until it touches. z looks out of the surface, and y goes as much
 * as it can along `up`.
 */
export function stuck(solid: Solid, from: Triple, to: Triple, up: Triple = [0, 1, 0]): Matrix4 {
  const at = new Vector3(...from)
  const way = new Vector3(...to).sub(at)
  const long = way.length()
  way.normalize()
  for (let far = 0, turn = 0; turn < 80 && far < long; turn++) {
    const d = solid.d(at.x, at.y, at.z) * 0.8
    if (d < 0.0005) break
    at.addScaledVector(way, d)
    far += d
  }
  const e = 0.004
  const z = new Vector3(
    solid.d(at.x + e, at.y, at.z) - solid.d(at.x - e, at.y, at.z),
    solid.d(at.x, at.y + e, at.z) - solid.d(at.x, at.y - e, at.z),
    solid.d(at.x, at.y, at.z + e) - solid.d(at.x, at.y, at.z - e),
  ).normalize()
  const y = new Vector3(...up).addScaledVector(z, -new Vector3(...up).dot(z)).normalize()
  return new Matrix4().makeBasis(y.clone().cross(z), y, z).setPosition(at)
}

export interface Tiles {
  /** The middle of the first and of the last row, inside the body. */
  top: Triple
  low: Triple
  /** Where the roots look, and how many there are in each row. */
  up: Triple
  rows: readonly number[]
  /** Metres between two of the same row, along z. */
  gap: number
}

/** Rows of scales or of locks on the left side of a body, like the tiles of a roof. `t` goes from 0 above to 1 below. */
export function tiles(skin: Solid, { top, low, up, rows, gap }: Tiles, put: (frame: Matrix4, t: number) => void): void {
  rows.forEach((count, i) => {
    const t = rows.length === 1 ? 0 : i / (rows.length - 1)
    const [x, y, z] = top.map((a, k) => a + (low[k]! - a) * t) as [number, number, number]
    for (let j = 0; j < count; j++) {
      const at = z + (j - (count - 1) / 2) * gap
      put(stuck(skin, [x + 0.9, y + 0.12, at], [x, y, at], up), t)
    }
  })
}

/** One large scale, round above and pointed below, thicker along the middle. It hangs from zero down to `-long`. */
export function scute(wide: number, long: number, thick: number): Solid {
  return new Solid((x, y, z) => {
    const t = Math.max(0, Math.min(1, -y / long))
    const half = wide * Math.min(1, Math.sqrt(t * 5 + 0.05)) * (1 - t ** 2.4)
    const deep = thick * (1.15 - 0.6 * Math.min(1, Math.abs(x) / wide))
    // The point is lifted from the body.
    const lift = z - t * t * thick * 1.1 + x * x * 2.2
    return Math.max((Math.abs(x) - half) * 0.7, (Math.abs(lift) - deep) * 0.8, y, -y - long)
  }, long * 0.55 + wide, 0, -long / 2, 0)
}

/** A tooth or a nail, from a point to another. */
export const fang = (from: readonly [number, number, number], to: readonly [number, number, number], r: number): Solid =>
  limb(from, to, r, r * 0.12)
