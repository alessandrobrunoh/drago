import { Matrix4 } from 'three'
import { hypot, type Solid } from './solid.ts'

/** What a point of the surface looks like. Colours are sRGB, from 0 to 1. */
export interface Look {
  color: readonly [number, number, number]
  rough: number
  metal: number
  /** Light of its own. */
  glow?: readonly [number, number, number]
}

export interface Place {
  /** In the frame of the shape. */
  x: number
  y: number
  z: number
  /** From 0 to 1: how much it sticks out, and how much it is hidden. */
  edge: number
  hidden: number
  /** How much it looks at the sky, from -1 to 1. */
  up: number
  /** Metres from the ground. */
  tall: number
  /** 0 the blue side, 1 the red one. */
  team: number
}

export interface Material {
  /** Metres added over the surface, in the frame of the shape. */
  relief?: (x: number, y: number, z: number) => number
  paint: (place: Place) => Look
}

export interface Shape {
  solid: Solid
  material: Material
  /** The bones that move it: only one keeps it stiff. */
  bones: readonly string[]
  /** From the model to the frame of the shape. */
  toFrame: Float64Array
}

/** Shapes that become one skin. Two pieces never melt, even if they touch. */
export class Piece {
  readonly shapes: Shape[] = []
  /** Size of the squares of the first mesh, in metres. */
  readonly grain: number

  /** The pictures are cut where a shape ends: for large bodies in one piece. */
  readonly isCut: boolean

  constructor(grain = 0.007, isCut = false) {
    this.grain = grain
    this.isCut = isCut
  }

  /** `frame` is where the solid was made: the limb, for what is on a limb. */
  put(solid: Solid, material: Material, bones: string | readonly string[], frame?: Matrix4): this {
    this.shapes.push({
      solid: frame ? solid.place(frame) : solid,
      material,
      bones: typeof bones === 'string' ? [bones] : bones,
      toFrame: Float64Array.from((frame ? frame.clone().invert() : new Matrix4()).elements),
    })
    return this
  }
}

export class Field {
  readonly shapes: readonly Shape[]
  /** The shape of the last distance measured. */
  nearest: Shape

  constructor(shapes: readonly Shape[]) {
    this.shapes = shapes
    this.nearest = shapes[0]!
  }

  /** Distance from the plain surface. */
  plain(x: number, y: number, z: number): number {
    let best = 1e9
    for (const shape of this.shapes) {
      const { cx, cy, cz, r, d } = shape.solid
      const [a, b, c] = [x - cx, y - cy, z - cz]
      if (Math.sqrt(a * a + b * b + c * c) - r > best) continue
      const far = d(x, y, z)
      if (far < best) {
        best = far
        this.nearest = shape
      }
    }
    return best
  }

  /** Distance from the surface with its relief. */
  carved(x: number, y: number, z: number): number {
    let best = 1e9
    for (const shape of this.shapes) {
      let far = shape.solid.d(x, y, z)
      if (far > best + 0.01) continue
      const { relief } = shape.material
      if (relief && far < 0.03) {
        const m = shape.toFrame
        far -= relief(
          m[0]! * x + m[4]! * y + m[8]! * z + m[12]!,
          m[1]! * x + m[5]! * y + m[9]! * z + m[13]!,
          m[2]! * x + m[6]! * y + m[10]! * z + m[14]!,
        )
      }
      if (far < best) {
        best = far
        this.nearest = shape
      }
    }
    return best
  }

  /** Only the shapes within `reach` of a point: much faster near it. */
  near(x: number, y: number, z: number, reach: number): Field {
    const shapes = this.shapes.filter(({ solid }) => {
      if (hypot(x - solid.cx, y - solid.cy, z - solid.cz) - solid.r > reach) return false
      return solid.d(x, y, z) * 0.6 < reach
    }).map((shape) => (shape.solid.near ? { ...shape, solid: shape.solid.near(x, y, z, reach) } : shape))
    return new Field(shapes.length ? shapes : this.shapes)
  }
}

/** The field cut in cubes, each with only the shapes within `reach`. */
export class Cells {
  private readonly field: Field
  private readonly side: number
  private readonly reach: number
  private readonly made = new Map<number, Field>()

  constructor(field: Field, side: number, reach: number) {
    this.field = field
    this.side = side
    this.reach = reach + side * 0.87
  }

  at(x: number, y: number, z: number): Field {
    const [i, j, k] = [Math.floor(x / this.side), Math.floor(y / this.side), Math.floor(z / this.side)]
    const key = (i + 512) + 1024 * ((j + 512) + 1024 * (k + 512))
    let cell = this.made.get(key)
    if (!cell) {
      cell = this.field.near((i + 0.5) * this.side, (j + 0.5) * this.side, (k + 0.5) * this.side, this.reach)
      this.made.set(key, cell)
    }
    return cell
  }
}

export function gradient(d: (x: number, y: number, z: number) => number, x: number, y: number, z: number, e: number, out: Float64Array): void {
  const a = d(x + e, y - e, z - e)
  const b = d(x - e, y - e, z + e)
  const c = d(x - e, y + e, z - e)
  const f = d(x + e, y + e, z + e)
  const [i, j, k] = [a - b - c + f, -a - b + c + f, -a + b - c + f]
  const long = hypot(i, j, k) || 1
  out[0] = i / long
  out[1] = j / long
  out[2] = k / long
}
