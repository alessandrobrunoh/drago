import { Euler, Matrix4, Quaternion, Vector3 } from 'three'
import { dice } from './noise.ts'

/** Signed distance from the surface, in metres: negative inside. */
export type Distance = (x: number, y: number, z: number) => number

const { abs, cos, max, min, sin, sqrt } = Math
/** Much faster than the one of `Math`, that is careful with numbers as large as stars. */
export const hypot = (x: number, y: number, z = 0): number => sqrt(x * x + y * y + z * z)
const clamp = (x: number, a: number, b: number) => max(a, min(b, x))

/** The two surfaces melt one into the other within `k` metres. */
function melt(a: number, b: number, k: number): number {
  if (k <= 0) return min(a, b)
  const h = max(k - abs(a - b), 0) / k
  return min(a, b) - h * h * k * 0.25
}

/** A shape to sculpt with, inside the sphere of centre `(cx, cy, cz)`. */
export class Solid {
  readonly d: Distance
  readonly cx: number
  readonly cy: number
  readonly cz: number
  readonly r: number
  /** The same shape with only what is within `reach` of a point, when it is made of many parts. */
  near?: (x: number, y: number, z: number, reach: number) => Solid
  /** Half the sides of a box that holds it, when it is much smaller than the sphere. */
  half?: readonly [number, number, number]

  constructor(d: Distance, r: number, cx = 0, cy = 0, cz = 0) {
    this.d = d
    this.r = r
    this.cx = cx
    this.cy = cy
    this.cz = cz
  }

  private with(d: Distance, r = this.r): Solid {
    return new Solid(d, r, this.cx, this.cy, this.cz)
  }

  /** What is made from this shape can be made from its near parts too: `more` metres of them are needed. */
  private also(made: Solid, make: (few: Solid) => Solid, more = 0): Solid {
    const { near } = this
    if (near) {
      made.near = (x, y, z, reach) => {
        const few = near(x, y, z, reach + more)
        return few === this ? made : make(few)
      }
    }
    return made
  }

  at(x: number, y: number, z: number): Solid {
    const { d } = this
    return new Solid((a, b, c) => d(a - x, b - y, c - z), this.r, this.cx + x, this.cy + y, this.cz + z)
  }

  /** Turned around the axes, in degrees. */
  turn(x: number, y: number, z: number): Solid {
    const k = Math.PI / 180
    return this.place(new Matrix4().makeRotationFromEuler(new Euler(x * k, y * k, z * k)))
  }

  /** From the space in which it was made to the one of `matrix`, without scale. */
  place(matrix: Matrix4): Solid {
    const { d } = this
    const m = matrix.clone().invert().elements
    const [a, b, c, e, f, g, i, j, k, t, u, v] = [
      m[0]!, m[4]!, m[8]!, m[1]!, m[5]!, m[9]!, m[2]!, m[6]!, m[10]!, m[12]!, m[13]!, m[14]!,
    ]
    const to = new Vector3(this.cx, this.cy, this.cz).applyMatrix4(matrix)
    return new Solid(
      (x, y, z) => d(a * x + b * y + c * z + t, e * x + f * y + g * z + u, i * x + j * y + k * z + v),
      this.r, to.x, to.y, to.z,
    )
  }

  /** `k` times larger. */
  size(k: number): Solid {
    const { d } = this
    return new Solid((x, y, z) => d(x / k, y / k, z / k) * k, this.r * k, this.cx * k, this.cy * k, this.cz * k)
  }

  mirror(): Solid {
    const { d } = this
    return new Solid((x, y, z) => d(-x, y, z), this.r, -this.cx, this.cy, this.cz)
  }

  add(other: Solid, k = 0): Solid {
    const [a, b] = [this.d, other.d]
    const gap = hypot(this.cx - other.cx, this.cy - other.cy, this.cz - other.cz)
    const r = max(this.r, gap + other.r) + k
    return this.with((x, y, z) => melt(a(x, y, z), b(x, y, z), k), r)
  }

  cut(other: Solid, k = 0): Solid {
    const [a, b] = [this.d, other.d]
    return this.also(this.with((x, y, z) => -melt(-a(x, y, z), b(x, y, z), k)), (few) => few.cut(other, k), k)
  }

  /** Keeps only what is inside `other` too. */
  keep(other: Solid, k = 0): Solid {
    const [a, b] = [this.d, other.d]
    return this.also(this.with((x, y, z) => -melt(-a(x, y, z), -b(x, y, z), k)), (few) => few.keep(other, k), k)
  }

  /** Keeps what is between two heights. */
  between(low: number, high: number, k = 0): Solid {
    const { d } = this
    const [middle, half] = [(low + high) / 2, (high - low) / 2]
    return this.with((x, y, z) => -melt(-d(x, y, z), -(abs(y - middle) - half), k))
  }

  grow(by: number): Solid {
    const { d } = this
    return this.also(this.with((x, y, z) => d(x, y, z) - by, this.r + max(0, by)), (few) => few.grow(by), abs(by))
  }

  /** Only the skin, `thick` metres deep, inwards. */
  hollow(thick: number): Solid {
    const { d } = this
    return this.also(this.with((x, y, z) => {
      const a = d(x, y, z)
      return max(a, -a - thick)
    }), (few) => few.hollow(thick), thick)
  }

  /** Moves the points before measuring. `slope` corrects the distance. */
  bend(move: (x: number, y: number, z: number) => [number, number, number], slope = 0.8, more = 0): Solid {
    const { d } = this
    return this.with((x, y, z) => {
      const [a, b, c] = move(x, y, z)
      return d(a, b, c) * slope
    }, this.r + more)
  }
}

export const ball = (r: number) => new Solid((x, y, z) => sqrt(x * x + y * y + z * z) - r, r)

export function egg(a: number, b: number, c: number): Solid {
  return new Solid((x, y, z) => {
    const near = hypot(x / a, y / b, z / c)
    const far = hypot(x / (a * a), y / (b * b), z / (c * c))
    return far < 1e-9 ? -min(a, b, c) : (near * (near - 1)) / far
  }, max(a, b, c))
}

export function box(a: number, b: number, c: number, round = 0): Solid {
  return new Solid((x, y, z) => {
    const [i, j, k] = [abs(x) - a + round, abs(y) - b + round, abs(z) - c + round]
    return hypot(max(i, 0), max(j, 0), max(k, 0)) + min(max(i, j, k), 0) - round
  }, hypot(a, b, c))
}

/** A limb from a point to another, with a radius at each end. */
export function limb(from: readonly number[], to: readonly number[], ra: number, rb: number): Solid {
  const [ax, ay, az] = from as [number, number, number]
  const [bx, by, bz] = [to[0]! - ax, to[1]! - ay, to[2]! - az]
  const long = bx * bx + by * by + bz * bz
  return new Solid((x, y, z) => {
    const [px, py, pz] = [x - ax, y - ay, z - az]
    const t = clamp((px * bx + py * by + pz * bz) / long, 0, 1)
    return hypot(px - bx * t, py - by * t, pz - bz * t) - (ra + (rb - ra) * t)
  }, sqrt(long) / 2 + max(ra, rb), ax + bx / 2, ay + by / 2, az + bz / 2)
}

/** A cone along y with an oval section: `a`, `c` half widths at the two ends. */
export function cone(low: number, high: number, a0: number, a1: number, c0 = a0, c1 = a1): Solid {
  const middle = (low + high) / 2
  const slant = 1 / hypot(1, max(abs(a1 - a0), abs(c1 - c0)) / (high - low))
  return new Solid((x, y, z) => {
    const t = clamp((y - low) / (high - low), 0, 1)
    const [a, c] = [a0 + (a1 - a0) * t, c0 + (c1 - c0) * t]
    const near = hypot(x / a, z / c)
    const far = hypot(x / (a * a), z / (c * c))
    const side = (far < 1e-9 ? -min(a, c) : (near * (near - 1)) / far) * slant
    return max(side, abs(y - middle) - (high - low) / 2)
  }, hypot((high - low) / 2, max(a0, a1, c0, c1)), 0, middle, 0)
}

/** A ring around y. */
export const ring = (big: number, small: number) =>
  new Solid((x, y, z) => hypot(hypot(x, z) - big, y) - small, big + small)

/** A stone cut with a chisel: an egg flattened by `cuts` blows, with `soft` corners. */
export function rock(a: number, b: number, c: number, seed: number, cuts = 18, depth = 0.16, soft = 0.014): Solid {
  const next = dice(seed)
  const faces: number[] = []
  for (let i = 0; i < cuts; i++) {
    // Evenly around the egg, then moved a little.
    const up = 1 - (2 * (i + 0.5)) / cuts + (next() - 0.5) * 0.12
    const flat = sqrt(max(0, 1 - up * up))
    const angle = i * 2.39996 + (next() - 0.5) * 0.7
    const n = new Vector3((cos(angle) * flat) / a, up / b, (sin(angle) * flat) / c)
    const reach = 1 / n.length()
    n.normalize()
    // How far the egg goes in that direction.
    const far = hypot(n.x * a, n.y * b, n.z * c)
    faces.push(n.x, n.y, n.z, min(far, reach + far) * (1 - depth * next()))
  }
  return new Solid((x, y, z) => {
    let d = -9
    for (let i = 0; i < faces.length; i += 4) {
      d = -melt(-d, -(x * faces[i]! + y * faces[i + 1]! + z * faces[i + 2]! - faces[i + 3]!), soft)
    }
    return d
  }, max(a, b, c) * 1.35)
}

/** A horn or a tail: limbs one after the other through the points `[x, y, z, r]`. */
export function trail(points: readonly (readonly [number, number, number, number])[], k = 0.01): Solid {
  let all: Solid | undefined
  for (let i = 0; i + 1 < points.length; i++) {
    const [a, b] = [points[i]!, points[i + 1]!]
    const piece = limb(a, b, a[3], b[3])
    all = all ? all.add(piece, k) : piece
  }
  return all!
}

/** The frame of a limb: y goes from `from` to `to`, z stays as forward as it can. */
export function along(from: Vector3, to: Vector3): Matrix4 {
  const up = to.clone().sub(from).normalize()
  const side = up.clone().cross(new Vector3(0, 0, 1)).normalize()
  const front = side.clone().cross(up)
  return new Matrix4().makeBasis(side, up, front).setPosition(from)
}

export const turned = (matrix: Matrix4) => new Quaternion().setFromRotationMatrix(matrix)
