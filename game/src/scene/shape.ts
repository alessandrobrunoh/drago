import {
  BufferGeometry,
  Color,
  Float32BufferAttribute,
  Matrix3,
  Matrix4,
  Uint16BufferAttribute,
  Uint32BufferAttribute,
  Vector3,
} from 'three'
import { colorAt, type Paint } from './paint'

const IDENTITY = new Matrix4()

/** Joins parts into one geometry, with the colours in the vertices. */
export class Shape {
  private readonly positions: number[] = []
  private readonly normals: number[] = []
  private readonly colors: number[] = []
  private readonly glows: number[] = []
  private readonly bones: number[] = []
  private readonly weights: number[] = []
  private readonly index: number[] = []

  /** A part that does not bend: it follows one bone, if any. */
  rigid(part: BufferGeometry, matrix: Matrix4, paint: Paint, bone = 0): this {
    const count = this.copy(part, matrix, paint)
    for (let i = 0; i < count; i++) {
      this.bones.push(bone, 0, 0, 0)
      this.weights.push(1, 0, 0, 0)
    }
    return this
  }

  /** A part with its own weights. `bones` gives the new index of each joint. */
  skinned(part: BufferGeometry, paint: Paint, bones: readonly number[]): this {
    const count = this.copy(part, IDENTITY, paint)
    const joints = part.getAttribute('skinIndex')
    const weights = part.getAttribute('skinWeight')
    for (let i = 0; i < count; i++) {
      for (let k = 0; k < 4; k++) {
        this.bones.push(bones[joints.getComponent(i, k)] ?? 0)
        this.weights.push(weights.getComponent(i, k))
      }
    }
    return this
  }

  build(isSkinned: boolean): BufferGeometry {
    const geometry = new BufferGeometry()
    geometry.setAttribute('position', new Float32BufferAttribute(this.positions, 3))
    geometry.setAttribute('normal', new Float32BufferAttribute(this.normals, 3))
    geometry.setAttribute('color', new Float32BufferAttribute(this.colors, 3))
    geometry.setAttribute('glow', new Float32BufferAttribute(this.glows, 1))
    if (isSkinned) {
      geometry.setAttribute('skinIndex', new Uint16BufferAttribute(this.bones, 4))
      geometry.setAttribute('skinWeight', new Float32BufferAttribute(this.weights, 4))
    }
    const isSmall = this.glows.length < 65536
    geometry.setIndex(isSmall ? new Uint16BufferAttribute(this.index, 1) : new Uint32BufferAttribute(this.index, 1))
    return geometry
  }

  private copy(part: BufferGeometry, matrix: Matrix4, paint: Paint): number {
    const start = this.glows.length
    const position = part.getAttribute('position')
    const normal = part.getAttribute('normal')
    const uv = part.getAttribute('uv')
    const turn = new Matrix3().getNormalMatrix(matrix)
    const point = new Vector3()
    const color = new Color()
    for (let i = 0; i < position.count; i++) {
      point.fromBufferAttribute(position, i).applyMatrix4(matrix)
      this.positions.push(point.x, point.y, point.z)
      point.fromBufferAttribute(normal, i).applyMatrix3(turn).normalize()
      this.normals.push(point.x, point.y, point.z)
      this.glows.push(uv ? colorAt(paint, uv.getX(i), uv.getY(i), color) : colorAt(paint, 0, 0, color))
      this.colors.push(color.r, color.g, color.b)
    }
    const { index } = part
    if (index) for (let i = 0; i < index.count; i++) this.index.push(start + index.getX(i))
    else for (let i = 0; i < position.count; i++) this.index.push(start + i)
    return position.count
  }
}
