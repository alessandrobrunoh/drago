import { BufferAttribute, BufferGeometry, Color, Matrix4, Vector3 } from 'three'
import { ball, flat, glow, hull, lathe, plate, put, Toy, type Dye, type Look, type Place, type Point } from './toy.ts'

/** What buildings and objects have in common: colours, beams, arches, and a toy that can be bent. */

export const CREAM = flat(0xf0d9a4)
export const WOOD = flat(0xb06a3c)
export const PALE_WOOD = flat(0xd99a58)
export const BEAM = flat(0x74423a)
export const STONE = flat(0x8d90ad)
export const PALE_STONE = flat(0xb4b7cc)
export const DARK_STONE = flat(0x636587)
export const IRON = flat(0x4d4b72)
export const GOLD = flat(0xf5b83d)
export const NIGHT = flat(0x2b2344)
export const LINEN = flat(0xf7ecd2)
export const LAMP = glow(0xffd36b)

/** Darker at the foot, brighter at `tall`. */
export const rising = (tall: number, low = 0.8, high = 1.06) => ({ y }: Vector3): number => {
  const t = Math.max(0, Math.min(1, y / tall))
  return low + (high - low) * t * (2 - t)
}

export const tint = (dye: Dye, by: number): Dye => ({ ...dye, color: dye.color.clone().multiplyScalar(by) })
export const mix = (a: Dye, b: Dye, t: number): Dye => ({ ...a, color: a.color.clone().lerp(b.color, t) })

export class Site extends Toy {
  private frame = new Matrix4()
  private readonly bend?: (at: Vector3) => void

  /** `bend` moves each point, after all the rest: nothing here is quite straight. */
  constructor(look: Look, bend?: (at: Vector3) => void) {
    super(look)
    this.bend = bend
  }

  /** All that `draw` puts is moved by `frame`. */
  from(frame: Matrix4, draw: () => void): this {
    const before = this.frame
    this.frame = before.clone().multiply(frame)
    draw()
    this.frame = before
    return this
  }

  override put(shape: BufferGeometry, dye: Dye, { at = [], ...place }: Place = {}): this {
    const geometry = shape.getIndex() ? shape.toNonIndexed() : shape.clone()
    const list = Array.isArray(at) ? at as readonly Matrix4[] : [at as Matrix4]
    const matrix = list.reduce((all, one) => all.multiply(one), this.frame.clone())
    geometry.applyMatrix4(matrix)
    // A mirror turns the triangles inside out, and their normals are already right.
    if (matrix.determinant() < 0) {
      for (const name of ['position', 'normal']) {
        const data = geometry.getAttribute(name)
        const [b, c] = [new Vector3(), new Vector3()]
        for (let i = 0; i < data.count; i += 3) {
          b.fromBufferAttribute(data, i + 1)
          c.fromBufferAttribute(data, i + 2)
          data.setXYZ(i + 1, c.x, c.y, c.z)
          data.setXYZ(i + 2, b.x, b.y, b.z)
        }
      }
    }
    if (this.bend) {
      const points = geometry.getAttribute('position')
      const p = new Vector3()
      for (let i = 0; i < points.count; i++) {
        this.bend(p.fromBufferAttribute(points, i))
        points.setXYZ(i, p.x, p.y, p.z)
      }
    }
    return super.put(geometry, dye, place)
  }

  /** A squared beam between two points. `wide` is across, `deep` towards `face`; `thin` is the size of its end. */
  beam(a: Point, b: Point, wide: number, deep: number, dye: Dye, { face = [0, 0, 1], thin = 1, isBare = false }: { face?: Point; thin?: number; isBare?: boolean } = {}): this {
    const [from, to] = [new Vector3(...a), new Vector3(...b)]
    const long = from.distanceTo(to)
    const y = to.clone().sub(from).normalize()
    const x = y.clone().cross(new Vector3(...face)).normalize()
    const basis = new Matrix4().makeBasis(x, y, x.clone().cross(y)).setPosition(from)
    return this.put(box(wide, long, deep, thin), dye, { at: basis, isBare })
  }
}

/** A box from zero up, without cut edges: 12 triangles. */
export function box(x: number, y: number, z: number, thin = 1): BufferGeometry {
  const points: Vector3[] = []
  for (const sx of [-0.5, 0.5]) for (const sz of [-0.5, 0.5]) points.push(new Vector3(sx * x, 0, sz * z), new Vector3(sx * x * thin, y, sz * z * thin))
  return hull(points)
}

/** The drawing of a door: straight sides and a round top, from zero up. */
export function archway(half: number, tall: number, count = 6): [number, number][] {
  const round = Array.from({ length: count + 1 }, (_, i): [number, number] => {
    const angle = (i / count) * Math.PI
    return [Math.cos(angle) * half, tall - half + Math.sin(angle) * half]
  })
  return [[half, 0], ...round, [-half, 0]]
}

export const disc = (r: number, thick: number, sides = 14): BufferGeometry =>
  lathe([[r * 0.93, -thick / 2], [r, 0], [r * 0.93, thick / 2]], { sides })
/** Turns what stands along y towards z. */
export const FLAT = put([0, 0, 0], [90, 0, 0])

/** Thick boards in a frame as large as a beam. It looks at z. */
export function door(site: Site, half: number, tall: number, leaf: Dye, frame: Dye): void {
  site.put(plate(archway(half + 0.14, tall + 0.14), 0.16, { cut: 0 }), frame)
  site.put(plate(archway(half, tall), 0.12, { cut: 0 }), leaf, { at: put([0, 0, 0.06]), isBare: true })
  site.put(box(0.035, tall * 0.96, 0.02), NIGHT, { at: put([-half * 0.33, 0, 0.12]), isBare: true })
  site.put(box(0.035, tall * 0.96, 0.02), NIGHT, { at: put([half * 0.33, 0, 0.12]), isBare: true })
  for (const y of [0.26, 0.66]) site.put(box(half * 1.6, 0.12, 0.05), IRON, { at: put([-half * 0.2, tall * y, 0.12]), isBare: true })
  site.put(ball(0.07, 0.07, 0.06, 6), GOLD, { at: put([half * 0.62, tall * 0.47, 0.16]), isBare: true })
}

/** A light behind thick bars. It looks at z, and zero is its middle. */
export function pane(site: Site, wide: number, tall: number, frame: Dye, shutter?: Dye): void {
  site.put(box(wide + 0.24, tall + 0.24, 0.14), frame, { at: put([0, -tall / 2 - 0.12, 0]) })
  site.put(box(wide, tall, 0.04), LAMP, { at: put([0, -tall / 2, 0.07]), isBare: true })
  site.put(box(0.07, tall, 0.05), frame, { at: put([0, -tall / 2, 0.09]), isBare: true })
  site.put(box(wide, 0.07, 0.05), frame, { at: put([0, -0.035, 0.09]), isBare: true })
  if (!shutter) return
  for (const side of [1, -1]) {
    site.put(box(wide * 0.52, tall + 0.18, 0.07), shutter, { at: put([side * (wide * 0.78 + 0.13), -tall / 2 - 0.09, 0.08], [0, -side * 14, side * 2]) })
  }
}

/** Six sides, a point, and a light of its own on each side: from zero up. */
export function shard(site: Site, wide: number, tall: number, light: number, at: Matrix4, neck = 0.66): void {
  const ring = (r: number, y: number) => Array.from({ length: 6 }, (_, i) => new Vector3(Math.sin((i * Math.PI) / 3) * r, y, Math.cos((i * Math.PI) / 3) * r))
  const [foot, belly, top] = [ring(wide * 0.62, 0), ring(wide, tall * neck * 0.55), ring(wide * 0.8, tall * neck)]
  const end = new Vector3(wide * 0.12, tall, 0)
  // The whole gives the dark line, its sides lie over it.
  site.put(hull([...foot, ...belly, ...top, end].map((p) => p.clone().multiplyScalar(0.985))), glow(light), { at })
  const base = new Color(light)
  for (let i = 0; i < 6; i++) {
    const n = (i + 1) % 6
    const axis = [new Vector3(0, 0.02, 0), new Vector3(0, tall * neck, 0)]
    const sides = [foot[i]!, foot[n]!, belly[i]!, belly[n]!, top[i]!, top[n]!]
    const color = base.clone()
    const k = [0.3, 0, -0.3, -0.42, -0.2, 0.55][i]!
    if (k > 0) color.lerp(new Color(0xffffff), k)
    else color.lerp(new Color(0x2436c8), -k)
    site.put(hull([...sides, ...axis, end]), { color, kind: 'glow' }, { at, isBare: true })
  }
}

// ---- What lies under the ground -------------------------------------------------

/** Metres along x, and along z, that the look of the camera of the game goes for each metre down. */
const LOOK = Math.SQRT1_2 / Math.tan((49 * Math.PI) / 180)

/**
 * Metres over the ground of the mouth. The bottom has to stay over it too, or the ground would hide it,
 * and no face can lean much, or the toy would take its back for its front.
 */
const TOP = 0.06

/**
 * Shapes under the ground. The ground of the game cannot be cut, but its camera
 * never turns: each point goes up along the look of the camera until it is just
 * over the ground, and what is out of the mouth of the pit is cut away.
 * `mouth` is convex and goes from +z to +x, as `[x, z]`; `deep` is the depth of the bottom.
 */
export class Pit {
  private readonly site: Site
  private readonly mouth: readonly (readonly [number, number])[]
  private readonly deep: number

  constructor(site: Site, mouth: readonly (readonly [number, number])[], deep: number) {
    this.site = site
    this.mouth = mouth
    this.deep = deep
  }

  face(corners: readonly Point[], dye: Dye): this {
    let shape = corners.map(([x, y, z]) => new Vector3(x - y * LOOK, TOP + (y / this.deep) * TOP * 0.4, z - y * LOOK))
    this.mouth.forEach(([ax, az], i) => {
      const [bx, bz] = this.mouth[(i + 1) % this.mouth.length]!
      const inside = (p: Vector3) => (p.x - ax) * (bz - az) - (p.z - az) * (bx - ax)
      shape = shape.flatMap((p, n) => {
        const q = shape[(n + 1) % shape.length]!
        const [a, b] = [inside(p), inside(q)]
        const cut = a * b < 0 ? [p.clone().lerp(q, a / (a - b))] : []
        return a >= 0 ? [p, ...cut] : cut
      })
    })
    if (shape.length < 3) return this
    const points: Vector3[] = []
    for (let n = 2; n < shape.length; n++) points.push(shape[0]!, shape[n - 1]!, shape[n]!)
    // Seen from behind: it is a side of the pit that nobody sees.
    const area = shape.reduce((sum, p, i) => {
      const q = shape[(i + 1) % shape.length]!
      return sum + p.z * q.x - p.x * q.z
    }, 0)
    if (area < 1e-5) return this
    const geometry = new BufferGeometry()
    geometry.setAttribute('position', new BufferAttribute(Float32Array.from(points.flatMap((p) => p.toArray())), 3))
    geometry.setAttribute('normal', new BufferAttribute(Float32Array.from(points.flatMap(() => [0, 1, 0])), 3))
    this.site.put(geometry, dye, { isBare: true })
    return this
  }
}
