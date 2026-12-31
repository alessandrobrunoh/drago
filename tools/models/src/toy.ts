import {
  BufferAttribute, BufferGeometry, Color, ConeGeometry, Euler, ExtrudeGeometry, IcosahedronGeometry, Matrix4, OctahedronGeometry, Quaternion,
  Shape, SphereGeometry, SplineCurve, TorusGeometry, Vector2, Vector3,
} from 'three'
import { mergeVertices, toCreasedNormals } from 'three/addons/utils/BufferGeometryUtils.js'
import type { Rig } from './rig.ts'

/**
 * Models made of shapes put together, one colour for each, and painted here as a
 * miniature is: worn edges are lighter, corners where shapes meet are darker. The
 * colour of a vertex also says, with its alpha, what it is made of: the shader
 * `paint.wesl` reads it, and gives it the light and the strokes that go with it.
 */
export const KIND = { plain: 1, skin: 0.95, stone: 0.9, metal: 0.8, wood: 0.7, team: 0.6, glow: 0.5 } as const

export interface Dye {
  color: Color
  kind: keyof typeof KIND
}

const dye = (kind: keyof typeof KIND) => (hex: number): Dye => ({ color: new Color(hex), kind })

/** A colour, as it is written: 0xrrggbb. Cloth, leather, leaves, scales. */
export const flat = dye('plain')
/** Skin of people: it has blood under it. */
export const skin = dye('skin')
/** Stone, bone, dry earth: grain and cracks. */
export const stone = dye('stone')
/** Iron, bronze, steel: scratches, and it shines. */
export const metal = dye('metal')
/** Planks, bark, handles: long fibres, along the y of the model. */
export const wood = dye('wood')
/** Cloth of the colour of the side, lighter or darker. */
export const team = (light = 1): Dye => ({ color: new Color().setRGB(light, light, light), kind: 'team' })
/** It has its own light, also in the shade. */
export const glow = (hex: number): Dye => ({ color: new Color(hex), kind: 'glow' })

export type Point = readonly [x: number, y: number, z: number]
/** A point with how thick the shape is there. */
export type Knot = readonly [x: number, y: number, z: number, r: number]

const v = (x: number, y: number, z: number) => new Vector3(x, y, z)

/** Moves, then turns (degrees, around x, y and z) and makes larger. */
export function put(at: Point = [0, 0, 0], turn: Point = [0, 0, 0], size: number | Point = 1): Matrix4 {
  const k = Math.PI / 180
  const by = typeof size === 'number' ? v(size, size, size) : v(...size)
  return new Matrix4().compose(v(...at), new Quaternion().setFromEuler(new Euler(turn[0] * k, turn[1] * k, turn[2] * k, 'YXZ')), by)
}

/** The same shape on the other side of the body. */
export const MIRROR = new Matrix4().makeScale(-1, 1, 1)

// ---- Shapes -------------------------------------------------------------------

function mesh(points: readonly Vector3[], faces: readonly number[]): BufferGeometry {
  const geometry = new BufferGeometry()
  geometry.setAttribute('position', new BufferAttribute(Float32Array.from(points.flatMap((p) => p.toArray())), 3))
  geometry.setIndex([...faces])
  geometry.computeVertexNormals()
  return geometry
}

/** Edges sharper than `degrees` are seen, the others are smooth. */
export const crease = (geometry: BufferGeometry, degrees = 40): BufferGeometry =>
  toCreasedNormals(geometry, (degrees * Math.PI) / 180)

/** Every triangle is flat: stones, crystals. */
export const facets = (geometry: BufferGeometry): BufferGeometry => crease(geometry, 1)

export function ball(x: number, y = x, z = x, detail = 10): BufferGeometry {
  const geometry = new SphereGeometry(1, detail, Math.max(4, Math.round(detail * 0.7)))
  geometry.scale(x, y, z)
  geometry.deleteAttribute('uv')
  return smooth(geometry)
}

/** Joins the points that are in the same place, and makes all of it round. */
export function smooth(geometry: BufferGeometry): BufferGeometry {
  geometry.deleteAttribute('normal')
  geometry.deleteAttribute('uv')
  const one = mergeVertices(geometry, 1e-4)
  one.computeVertexNormals()
  return one
}

/** A box with its edges cut away. */
export function block(x: number, y: number, z: number, cut = Math.min(x, y, z) * 0.18): BufferGeometry {
  const points: Vector3[] = []
  // Three points for each corner: one on each of its faces.
  for (const sx of [-1, 1]) for (const sy of [-1, 1]) for (const sz of [-1, 1]) {
    const [a, b, c] = [x / 2, y / 2, z / 2]
    points.push(v(sx * a, sy * (b - cut), sz * (c - cut)), v(sx * (a - cut), sy * b, sz * (c - cut)), v(sx * (a - cut), sy * (b - cut), sz * c))
  }
  return worn(hull(points), cut * 1.5)
}

/** Says which faces are edges cut away, by how narrow they are: they will be lighter. */
export function worn(geometry: BufferGeometry, narrow: number): BufferGeometry {
  geometry.userData.narrow = narrow
  return geometry
}

/** The smallest convex shape around some points. For few points: it tries all the planes. */
export function hull(points: readonly Vector3[]): BufferGeometry {
  const triangles: Vector3[] = []
  const done = new Set<string>()
  for (let i = 0; i < points.length; i++) for (let j = i + 1; j < points.length; j++) for (let k = j + 1; k < points.length; k++) {
    const [a, b, c] = [points[i]!, points[j]!, points[k]!]
    const normal = b.clone().sub(a).cross(c.clone().sub(a))
    if (normal.length() < 1e-9) continue
    normal.normalize()
    const sides = points.map((p) => normal.dot(p.clone().sub(a)))
    const [high, low] = [Math.max(...sides), Math.min(...sides)]
    if (high > 1e-5 && low < -1e-5) continue
    if (high > 1e-5) normal.negate()
    const key = [normal.x, normal.y, normal.z, normal.dot(a)].map((n) => (Math.round(n * 1e3) || 0)).join()
    if (done.has(key)) continue
    done.add(key)
    // All the points of this face, in a round.
    const face = points.filter((p) => Math.abs(normal.dot(p.clone().sub(a))) < 1e-5)
    const middle = face.reduce((sum, p) => sum.add(p), v(0, 0, 0)).divideScalar(face.length)
    const right = face[0]!.clone().sub(middle).normalize()
    const up = normal.clone().cross(right)
    const angle = (p: Vector3) => Math.atan2(p.clone().sub(middle).dot(up), p.clone().sub(middle).dot(right))
    face.sort((p, q) => angle(p) - angle(q))
    for (let n = 2; n < face.length; n++) triangles.push(face[0]!, face[n - 1]!, face[n]!)
  }
  return facets(mesh(triangles, triangles.map((_, i) => i)))
}

/** Goes around the y axis through `[radius, y]`, from the bottom to the top. `deep` makes it thinner along z. */
export function lathe(profile: readonly (readonly [r: number, y: number])[], { sides = 12, deep = 1, edge = 42 } = {}): BufferGeometry {
  const points: Vector3[] = []
  const faces: number[] = []
  for (const [r, y] of profile) {
    for (let i = 0; i < sides; i++) {
      const angle = ((i + 0.5) / sides) * Math.PI * 2
      points.push(v(Math.sin(angle) * r, y, Math.cos(angle) * r * deep))
    }
  }
  for (let row = 0; row + 1 < profile.length; row++) {
    for (let i = 0; i < sides; i++) {
      const [a, b] = [row * sides + i, row * sides + ((i + 1) % sides)]
      faces.push(a, b, b + sides, a, b + sides, a + sides)
    }
  }
  cap(points, faces, 0, sides, false)
  cap(points, faces, (profile.length - 1) * sides, sides, true)
  return crease(mesh(points, faces), edge)
}

function cap(points: Vector3[], faces: number[], first: number, sides: number, isTop: boolean): void {
  const ring = points.slice(first, first + sides)
  const middle = ring.reduce((sum, p) => sum.add(p), v(0, 0, 0)).divideScalar(sides)
  if (ring[0]!.distanceTo(middle) < 1e-4) return
  const at = points.push(middle) - 1
  for (let i = 0; i < sides; i++) {
    const [a, b] = [first + i, first + ((i + 1) % sides)]
    faces.push(...(isTop ? [a, b, at] : [b, a, at]))
  }
}

/** A thread that goes through some points: arms, horns, tails, roots. `flat` makes it a ribbon. */
export function trail(knots: readonly Knot[], { sides = 8, steps = 1, wide = 1, edge = 60, up = [0, 0, 1] as Point } = {}): BufferGeometry {
  const at = (i: number) => knots[Math.max(0, Math.min(knots.length - 1, i))]!
  const line: Knot[] = []
  for (let i = 0; i + 1 < knots.length; i++) {
    for (let s = 0; s < steps; s++) {
      const t = s / steps
      line.push([0, 1, 2, 3].map((n) => {
        const [p, q, r, u] = [at(i - 1)[n]!, at(i)[n]!, at(i + 1)[n]!, at(i + 2)[n]!]
        return 0.5 * (2 * q + (r - p) * t + (2 * p - 5 * q + 4 * r - u) * t * t + (3 * q - p - 3 * r + u) * t ** 3)
      }) as unknown as Knot)
    }
  }
  line.push(knots.at(-1)!)
  const points: Vector3[] = []
  const faces: number[] = []
  let across = v(...up)
  line.forEach(([x, y, z, r], i) => {
    const [before, after] = [line[Math.max(0, i - 1)]!, line[Math.min(line.length - 1, i + 1)]!]
    const way = v(after[0] - before[0], after[1] - before[1], after[2] - before[2]).normalize()
    across = across.clone().addScaledVector(way, -across.dot(way))
    if (across.lengthSq() < 1e-6) across = Math.abs(way.y) < 0.9 ? v(0, 1, 0) : v(1, 0, 0)
    across.addScaledVector(way, -across.dot(way)).normalize()
    const side = way.clone().cross(across)
    for (let n = 0; n < sides; n++) {
      const angle = ((n + 0.5) / sides) * Math.PI * 2
      points.push(v(x, y, z).addScaledVector(side, Math.cos(angle) * Math.max(r, 1e-3) * wide).addScaledVector(across, Math.sin(angle) * Math.max(r, 1e-3)))
    }
  })
  for (let row = 0; row + 1 < line.length; row++) {
    for (let i = 0; i < sides; i++) {
      const [a, b] = [row * sides + i, row * sides + ((i + 1) % sides)]
      faces.push(a, b, b + sides, a, b + sides, a + sides)
    }
  }
  cap(points, faces, 0, sides, false)
  cap(points, faces, (line.length - 1) * sides, sides, true)
  return crease(mesh(points, faces), edge)
}

/** A drawing cut out of a board, in the plane of x and y. The points can be joined by curves. */
export function plate(points: readonly (readonly [x: number, y: number])[], thick: number, { cut = thick * 0.35, isRound = false, edge = 30 } = {}): BufferGeometry {
  const corners = points.map(([x, y]) => new Vector2(x, y))
  const line = isRound ? new SplineCurve([...corners, corners[0]!]).getPoints(corners.length * 3).slice(0, -1) : corners
  const geometry = new ExtrudeGeometry(new Shape(line), {
    depth: Math.max(1e-4, thick - cut * 2), bevelEnabled: cut > 0, bevelThickness: cut, bevelSize: cut, bevelOffset: -cut, bevelSegments: 1, curveSegments: 1,
  })
  geometry.translate(0, 0, cut - thick / 2)
  geometry.deleteAttribute('uv')
  const made = crease(geometry, edge)
  made.userData.isPlate = true
  return worn(made, cut * 1.5)
}

/** Cloth, leaves, wings: `at(u, v)` gives its points, with `u` from -1 to 1 and `v` from 0 to 1. */
export function sheet(at: (u: number, v: number) => Point, columns: number, rows: number, thick = 0.012): BufferGeometry {
  const grid: Vector3[] = []
  for (let row = 0; row <= rows; row++) for (let column = 0; column <= columns; column++) grid.push(v(...at((column / columns) * 2 - 1, row / rows)))
  const wide = columns + 1
  const faces: number[] = []
  for (let row = 0; row < rows; row++) for (let column = 0; column < columns; column++) {
    const a = row * wide + column
    faces.push(a, a + 1, a + wide + 1, a, a + wide + 1, a + wide)
  }
  const front = mesh(grid, faces)
  const normal = front.getAttribute('normal')
  const back = grid.map((p, i) => p.clone().addScaledVector(v(normal.getX(i), normal.getY(i), normal.getZ(i)), -thick))
  const count = grid.length
  const all = [...faces]
  for (let i = 0; i < faces.length; i += 3) all.push(faces[i]! + count, faces[i + 2]! + count, faces[i + 1]! + count)
  const border = [
    ...Array.from({ length: columns }, (_, i) => i), ...Array.from({ length: rows }, (_, i) => i * wide + columns),
    ...Array.from({ length: columns }, (_, i) => rows * wide + columns - i), ...Array.from({ length: rows }, (_, i) => (rows - i) * wide),
  ]
  border.forEach((a, i) => {
    const b = border[(i + 1) % border.length]!
    all.push(b, a, a + count, b, a + count, b + count)
  })
  return crease(mesh([...grid, ...back], all), 50)
}

export const ring = (r: number, thick: number, sides = 16, around = 6): BufferGeometry => smooth(new TorusGeometry(r, thick, around, sides))
export const spike = (r: number, tall: number, sides = 6): BufferGeometry => crease(new ConeGeometry(r, tall, sides).translate(0, tall / 2, 0), 50)

export function gem(wide: number, tall: number, deep = wide): BufferGeometry {
  return facets(new OctahedronGeometry(1).scale(wide, tall, deep))
}

/** A stone with a few large faces. */
export function rock(x: number, y: number, z: number, seed = 1, rough = 0.22, detail = 1): BufferGeometry {
  const geometry = smooth(new IcosahedronGeometry(1, detail))
  const at = geometry.getAttribute('position')
  for (let i = 0; i < at.count; i++) {
    const k = 1 - rough * random(seed * 131 + i * 17)
    at.setXYZ(i, at.getX(i) * x * k, at.getY(i) * y * k, at.getZ(i) * z * k)
  }
  return facets(geometry)
}

/**
 * All the shapes are closed: if the volume inside is less than nothing, their faces
 * look inwards, and they are turned. Points of a worn edge get an `edge` of one.
 */
function outwards(shape: BufferGeometry): BufferGeometry {
  const geometry = shape.getIndex() ? shape.toNonIndexed() : shape.clone()
  const [points, normals] = [geometry.getAttribute('position'), geometry.getAttribute('normal')]
  geometry.setAttribute('edge', new BufferAttribute(edges(points, shape.userData), 1))
  const [a, b, c] = [v(0, 0, 0), v(0, 0, 0), v(0, 0, 0)]
  let volume = 0
  for (let i = 0; i < points.count; i += 3) {
    a.fromBufferAttribute(points, i)
    volume += a.dot(b.fromBufferAttribute(points, i + 1).cross(c.fromBufferAttribute(points, i + 2)))
  }
  if (volume < 0) {
    for (let i = 0; i < points.count; i += 3) {
      for (const list of [points, normals]) {
        b.fromBufferAttribute(list, i + 1)
        c.fromBufferAttribute(list, i + 2)
        list.setXYZ(i + 1, c.x, c.y, c.z)
        list.setXYZ(i + 2, b.x, b.y, b.z)
      }
    }
    for (let i = 0; i < normals.count; i++) normals.setXYZ(i, -normals.getX(i), -normals.getY(i), -normals.getZ(i))
  }
  geometry.deleteAttribute('uv')
  return mergeVertices(geometry, 1e-4)
}

type Points = ReturnType<BufferGeometry['getAttribute']>

/** One for the points of the triangles that are narrower than an edge: see `worn`. */
function edges(points: Points, { narrow = 0, isPlate = false }: { narrow?: number; isPlate?: boolean }): Float32Array {
  const found = new Float32Array(points.count)
  if (narrow <= 0) return found
  const [a, b, c] = [v(0, 0, 0), v(0, 0, 0), v(0, 0, 0)]
  for (let i = 0; i < points.count; i += 3) {
    a.fromBufferAttribute(points, i)
    b.fromBufferAttribute(points, i + 1)
    c.fromBufferAttribute(points, i + 2)
    const long = Math.max(a.distanceTo(b), b.distanceTo(c), c.distanceTo(a))
    const normal = b.sub(a).cross(c.sub(a))
    const twice = normal.length()
    const tilt = Math.abs(normal.z / twice)
    // The front of a plate can have thin triangles too, and they are no edges.
    if (twice / long <= narrow && (!isPlate || (tilt > 0.3 && tilt < 0.95))) found.fill(1, i, i + 3)
  }
  return found
}

/** Always the same number from 0 to 1 for a seed. */
export function random(seed: number): number {
  const x = Math.sin(seed * 12.9898 + 4.1) * 43758.5453
  return x - Math.floor(x)
}

// ---- The toy ------------------------------------------------------------------

export interface Place {
  /** Where the shape goes. More than one: the last is done first. */
  at?: Matrix4 | readonly Matrix4[]
  /** The bones it follows. With many, each point follows the nearest ones. */
  on?: string | readonly string[]
  /** How much lighter its worn edges are, from 0 to 1. It depends on what it is made of. */
  wear?: number
  /** Light of each point, over the one of the whole toy. */
  shade?: (at: Vector3) => number
}

export interface Built {
  position: Float32Array
  normal: Float32Array
  color: Float32Array
  index: number[]
  joints?: Uint16Array
  weights?: Float32Array
}

export interface Look {
  /** Light of a point: a body is usually darker at its feet. */
  shade?: (at: Vector3) => number
  rig?: Rig
  /** How dark the corners where shapes meet are, from 0 to 1. */
  dirt?: number
}

/** How much lighter the worn edges are, and the warm light they go towards. */
const WEAR = { plain: 0.14, skin: 0, stone: 0.3, metal: 0.42, wood: 0.32, team: 0.14, glow: 0 } as const
const WORN = new Color(0xffe2b8)
/** What is left of the light in the darkest corner. */
const CORNER = new Color(0.3, 0.22, 0.34)

/**
 * The shadow in the corners: each point asks how much of what it could see is
 * covered by the surfaces near it. It is written in the colours, and costs nothing
 * in the game.
 */
function darken({ position, normal, color, index }: Pick<Toy, 'position' | 'normal' | 'color' | 'index'>, dirt: number): void {
  const [low, high] = [v(Infinity, Infinity, Infinity), v(-Infinity, -Infinity, -Infinity)]
  const at = v(0, 0, 0)
  for (let i = 0; i < position.length; i += 3) {
    at.fromArray(position, i)
    low.min(at)
    high.max(at)
  }
  const reach = Math.max(0.1, Math.min(0.9, high.distanceTo(low) * 0.11))
  const cells = new Map<string, number[]>()
  const cell = (x: number, y: number, z: number) => `${Math.floor(x / reach)},${Math.floor(y / reach)},${Math.floor(z / reach)}`
  // Points spread on the surfaces: place, normal, and the area of each.
  const [a, b, c] = [v(0, 0, 0), v(0, 0, 0), v(0, 0, 0)]
  const piece = reach * reach * 0.05
  for (let i = 0; i < index.length; i += 3) {
    a.fromArray(position, index[i]! * 3)
    b.fromArray(position, index[i + 1]! * 3).sub(a)
    c.fromArray(position, index[i + 2]! * 3).sub(a)
    const face = b.clone().cross(c)
    const area = face.length() / 2
    if (area < 1e-9) continue
    face.normalize()
    const count = Math.min(400, Math.ceil(area / piece))
    for (let n = 0; n < count; n++) {
      let [s, t] = [(0.5 + n * 0.7549) % 1, (0.5 + n * 0.5698) % 1]
      if (count === 1) [s, t] = [1 / 3, 1 / 3]
      else if (s + t > 1) [s, t] = [1 - s, 1 - t]
      const [x, y, z] = [a.x + b.x * s + c.x * t, a.y + b.y * s + c.y * t, a.z + b.z * s + c.z * t]
      const key = cell(x, y, z)
      const list = cells.get(key)
      if (list) list.push(x, y, z, face.x, face.y, face.z, area / count)
      else cells.set(key, [x, y, z, face.x, face.y, face.z, area / count])
    }
  }
  for (let i = 0; i < position.length; i += 3) {
    if (color[(i / 3) * 4 + 3] === KIND.glow) continue
    const [nx, ny, nz] = [normal[i]!, normal[i + 1]!, normal[i + 2]!]
    // A little out of its own surface.
    const [x, y, z] = [position[i]! + nx * reach * 0.03, position[i + 1]! + ny * reach * 0.03, position[i + 2]! + nz * reach * 0.03]
    let covered = 0
    for (let dx = -1; dx <= 1; dx++) for (let dy = -1; dy <= 1; dy++) for (let dz = -1; dz <= 1; dz++) {
      const list = cells.get(cell(x + dx * reach, y + dy * reach, z + dz * reach))
      for (let n = 0; list && n < list.length; n += 7) {
        const [px, py, pz] = [list[n]! - x, list[n + 1]! - y, list[n + 2]! - z]
        const far = Math.sqrt(px * px + py * py + pz * pz)
        const up = (px * nx + py * ny + pz * nz) / far
        if (far > reach || up < 0.08) continue
        const facing = Math.abs(px * list[n + 3]! + py * list[n + 4]! + pz * list[n + 5]!) / far
        covered += (list[n + 6]! * up * facing * (1 - far / reach)) / (Math.PI * far * far + list[n + 6]!)
      }
    }
    const dark = Math.min(1, covered * 1.5) * dirt
    const k = (i / 3) * 4
    color[k] = color[k]! * (1 - dark * (1 - CORNER.r))
    color[k + 1] = color[k + 1]! * (1 - dark * (1 - CORNER.g))
    color[k + 2] = color[k + 2]! * (1 - dark * (1 - CORNER.b))
  }
}

export class Toy {
  readonly position: number[] = []
  readonly normal: number[] = []
  readonly color: number[] = []
  readonly index: number[] = []
  private readonly joints: number[] = []
  private readonly weights: number[] = []
  private readonly look: Look

  constructor(look: Look = {}) {
    this.look = look
  }

  put(shape: BufferGeometry, dye: Dye, { at = [], on, wear = WEAR[dye.kind], shade }: Place = {}): this {
    const geometry = outwards(shape)
    const matrix = (Array.isArray(at) ? at as readonly Matrix4[] : [at as Matrix4]).reduce((all, one) => all.multiply(one), new Matrix4())
    geometry.applyMatrix4(matrix)
    // A mirror turns the triangles inside out.
    const isFlipped = matrix.determinant() < 0
    const { rig } = this.look
    const bones = typeof on === 'string' ? [on] : on ?? (rig ? [rig.names[0]!] : [])
    // What has its own light keeps it, unless it says something of itself.
    const light = (p: Vector3) => (dye.kind === 'glow' ? 1 : this.look.shade?.(p) ?? 1) * (shade?.(p) ?? 1)
    const paint = (p: Vector3, edge: number) => dye.color.clone().lerp(WORN, edge * wear).multiplyScalar(light(p))
    this.add(geometry, isFlipped, bones, paint, KIND[dye.kind])
    return this
  }

  /** The same on both sides: `on` can end with `.L`, and becomes `.R`. */
  pair(shape: BufferGeometry, dye: Dye, place: Place = {}): this {
    const { at = [], on } = place
    const flip = (name: string) => name.replace(/\.L$/, '.R')
    const list = Array.isArray(at) ? at as readonly Matrix4[] : [at as Matrix4]
    return this.put(shape, dye, place).put(shape, dye, { ...place, at: [MIRROR, ...list], on: typeof on === 'string' ? flip(on) : on?.map(flip) })
  }

  private add(geometry: BufferGeometry, isFlipped: boolean, bones: readonly string[], paint: (at: Vector3, edge: number) => Color, kind: number): void {
    const first = this.position.length / 3
    const [points, normals, edge] = [geometry.getAttribute('position'), geometry.getAttribute('normal'), geometry.getAttribute('edge')]
    const at = v(0, 0, 0)
    for (let i = 0; i < points.count; i++) {
      at.fromBufferAttribute(points, i)
      this.position.push(at.x, at.y, at.z)
      this.normal.push(normals.getX(i), normals.getY(i), normals.getZ(i))
      const { r, g, b } = paint(at, edge.getX(i))
      this.color.push(r, g, b, kind)
      this.follow(at, bones)
    }
    const order = geometry.getIndex() ? Array.from(geometry.getIndex()!.array) : Array.from({ length: points.count }, (_, i) => i)
    for (let i = 0; i < order.length; i += 3) {
      const [a, b, c] = [order[i]! + first, order[i + 1]! + first, order[i + 2]! + first]
      this.index.push(...(isFlipped ? [a, c, b] : [a, b, c]))
    }
  }

  private follow(at: Vector3, bones: readonly string[]): void {
    const { rig } = this.look
    if (!rig) return
    const pulls = bones.map((name) => {
      const bone = rig.names.indexOf(name)
      if (bone < 0) throw new Error(`No bone is called ${name}`)
      if (bones.length === 1) return { bone, pull: 1 }
      const [a, b] = rig.segment(name)
      const line = b.clone().sub(a)
      const t = Math.max(0, Math.min(1, at.clone().sub(a).dot(line) / line.lengthSq()))
      return { bone, pull: 1 / (a.addScaledVector(line, t).distanceTo(at) + 0.012) ** 5 }
    }).sort((a, b) => b.pull - a.pull).slice(0, 4)
    const sum = pulls.reduce((all, { pull }) => all + pull, 0)
    for (let i = 0; i < 4; i++) {
      this.joints.push(pulls[i]?.bone ?? 0)
      this.weights.push((pulls[i]?.pull ?? 0) / sum)
    }
  }

  get rig(): Rig | undefined {
    return this.look.rig
  }

  build(): Built {
    const { rig, dirt = 1 } = this.look
    if (dirt > 0) darken(this, dirt)
    return {
      position: Float32Array.from(this.position), normal: Float32Array.from(this.normal), color: Float32Array.from(this.color), index: this.index,
      ...(rig ? { joints: Uint16Array.from(this.joints), weights: Float32Array.from(this.weights) } : {}),
    }
  }
}
