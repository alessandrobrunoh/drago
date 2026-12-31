import { MeshoptSimplifier } from 'meshoptimizer'
import * as watlas from 'watlas'
import { Cells, Field, gradient, type Piece } from './sculpture.ts'
import { hypot } from './solid.ts'

/** A skin of triangles, ready to be painted. */
export interface Skin {
  position: Float32Array
  normal: Float32Array
  uv: Float32Array
  index: Uint32Array
  /** From 0, all hidden, to 1, all open to the sky. */
  open: Float32Array
  /** The piece of each vertex. */
  piece: Uint16Array
}

interface Raw {
  position: Float32Array
  index: Uint32Array
}

/** How much a false distance may be longer than the true one. */
const LIE = 2.5
const BLOCK = 8

/** Distances measured once on the corners of many cubes. */
interface Grid {
  values: Float32Array
  low: [number, number, number]
  count: [number, number, number]
  grain: number
}

function measure(field: Field, grain: number): Grid {
  const low = [9, 9, 9]
  const high = [-9, -9, -9]
  for (const { solid } of field.shapes) {
    ;[solid.cx, solid.cy, solid.cz].forEach((c, i) => {
      const half = solid.half?.[i] ?? solid.r
      low[i] = Math.min(low[i]!, c - half - 3 * grain)
      high[i] = Math.max(high[i]!, c + half + 3 * grain)
    })
  }
  const [lx, ly, lz] = low as [number, number, number]
  const [nx, ny, nz] = low.map((l, i) => Math.ceil((high[i]! - l) / grain) + 1) as [number, number, number]
  const values = new Float32Array(nx * ny * nz)
  const wide = BLOCK * grain * 0.87
  const reach = wide * LIE
  for (let k0 = 0; k0 < nz; k0 += BLOCK) {
    for (let j0 = 0; j0 < ny; j0 += BLOCK) {
      for (let i0 = 0; i0 < nx; i0 += BLOCK) {
        const half = BLOCK / 2
        const [x, y, z] = [lx + (i0 + half) * grain, ly + (j0 + half) * grain, lz + (k0 + half) * grain]
        const middle = field.plain(x, y, z)
        const isFar = Math.abs(middle) > reach
        const near = isFar ? field : field.near(x, y, z, wide * 1.4)
        for (let k = k0; k < Math.min(nz, k0 + BLOCK); k++) {
          for (let j = j0; j < Math.min(ny, j0 + BLOCK); j++) {
            for (let i = i0; i < Math.min(nx, i0 + BLOCK); i++) {
              values[i + nx * (j + ny * k)] = isFar ? middle : near.plain(lx + i * grain, ly + j * grain, lz + k * grain)
            }
          }
        }
      }
    }
  }
  return { values, low: [lx, ly, lz], count: [nx, ny, nz], grain }
}

/** The distance between the corners, from what was measured. */
function read({ values, low, count: [nx, ny, nz], grain }: Grid, x: number, y: number, z: number): number {
  const [a, b, c] = [(x - low[0]) / grain, (y - low[1]) / grain, (z - low[2]) / grain]
  const [i, j, k] = [Math.floor(a), Math.floor(b), Math.floor(c)]
  if (i < 0 || j < 0 || k < 0 || i >= nx - 1 || j >= ny - 1 || k >= nz - 1) return 0.05
  const [u, v, w] = [a - i, b - j, c - k]
  const at = i + nx * (j + ny * k)
  const row = (from: number) => values[from]! * (1 - u) + values[from + 1]! * u
  const up = nx * ny
  return (row(at) * (1 - v) + row(at + nx) * v) * (1 - w) + (row(at + up) * (1 - v) + row(at + up + nx) * v) * w
}

/** Turns a field into small triangles: one point for each cube cut by the surface. */
function polygons(field: Field, side: number): Raw {
  const { values, low: [lx, ly, lz], count: [nx, ny, nz], grain } = measure(field, side)

  const steps = [1, nx, nx * ny]
  const corners = Array.from({ length: 8 }, (_, i) => (i & 1) + nx * (((i >> 1) & 1) + ny * (i >> 2)))
  /** The surface passes where not all the corners are on the same side. */
  const isCut = (cell: number) => {
    const isIn = values[cell]! < 0
    for (let i = 1; i < 8; i++) if (values[cell + corners[i]!]! < 0 !== isIn) return true
    return false
  }
  const points: number[] = []
  const at = new Int32Array(values.length).fill(-1)
  for (let k = 0; k < nz - 1; k++) {
    for (let j = 0; j < ny - 1; j++) {
      for (let i = 0; i < nx - 1; i++) {
        const cell = i + nx * (j + ny * k)
        if (!isCut(cell)) continue
        let [x, y, z, count] = [0, 0, 0, 0]
        for (let axis = 0; axis < 3; axis++) {
          const [p, q] = [(axis + 1) % 3, (axis + 2) % 3]
          for (let side = 0; side < 4; side++) {
            const corner = [0, 0, 0]
            corner[p] = side & 1
            corner[q] = side >> 1
            const from = cell + corner[0]! + nx * (corner[1]! + ny * corner[2]!)
            const [a, b] = [values[from]!, values[from + steps[axis]!]!]
            if (a < 0 === b < 0) continue
            corner[axis] = a / (a - b)
            x += corner[0]!
            y += corner[1]!
            z += corner[2]!
            count++
          }
        }
        at[cell] = points.length / 3
        points.push(lx + (i + x / count) * grain, ly + (j + y / count) * grain, lz + (k + z / count) * grain)
      }
    }
  }

  const index: number[] = []
  for (let k = 1; k < nz - 1; k++) {
    for (let j = 1; j < ny - 1; j++) {
      for (let i = 1; i < nx - 1; i++) {
        const cell = i + nx * (j + ny * k)
        for (let axis = 0; axis < 3; axis++) {
          const isIn = values[cell]! < 0
          if (isIn === values[cell + steps[axis]!]! < 0) continue
          const [p, q] = [steps[(axis + 1) % 3]!, steps[(axis + 2) % 3]!]
          const [a, b, c, d] = [at[cell - p - q]!, at[cell - q]!, at[cell]!, at[cell - p]!]
          if (isIn) index.push(a, b, c, a, c, d)
          else index.push(a, c, b, a, d, c)
        }
      }
    }
  }
  return { position: Float32Array.from(points), index: Uint32Array.from(index) }
}

/** Puts the points on the true surface, and gives their normals. */
function settle(field: Field, position: Float32Array, grain: number): Float32Array {
  const normal = new Float32Array(position.length)
  const n = new Float64Array(3)
  const cells = new Cells(field, 0.03, grain * 3)
  for (let i = 0; i < position.length; i += 3) {
    let [x, y, z] = [position[i]!, position[i + 1]!, position[i + 2]!]
    const near = cells.at(x, y, z)
    const d = (a: number, b: number, c: number) => near.plain(a, b, c)
    for (let turn = 0; turn < 3; turn++) {
      gradient(d, x, y, z, grain * 0.2, n)
      const far = Math.max(-grain, Math.min(grain, d(x, y, z))) * 0.8
      x -= n[0]! * far
      y -= n[1]! * far
      z -= n[2]! * far
    }
    position.set([x, y, z], i)
    gradient(d, x, y, z, grain * 0.4, n)
    normal.set(n, i)
  }
  return normal
}

/** Without the triangles under the ground. */
function grounded({ position, index }: Raw): Raw {
  const isSeen = (v: number) => position[v * 3 + 1]! > -0.012
  const kept: number[] = []
  for (let i = 0; i < index.length; i += 3) {
    const [a, b, c] = [index[i]!, index[i + 1]!, index[i + 2]!]
    if (isSeen(a) || isSeen(b) || isSeen(c)) kept.push(a, b, c)
  }
  return { position, index: Uint32Array.from(kept) }
}

/** Few triangles where it is flat, many where it bends. */
function thin(raw: Raw, normal: Float32Array, triangles: number): { raw: Raw; normal: Float32Array } {
  const [index] = MeshoptSimplifier.simplifyWithAttributes(
    raw.index, raw.position, 3, normal, 3, [0.25, 0.25, 0.25], null, triangles * 3, 1,
  )
  const [remap, count] = MeshoptSimplifier.compactMesh(index)
  const position = new Float32Array(count * 3)
  const kept = new Float32Array(count * 3)
  remap.forEach((to, from) => {
    if (to === 0xffffffff) return
    for (let a = 0; a < 3; a++) {
      position[to * 3 + a] = raw.position[from * 3 + a]!
      kept[to * 3 + a] = normal[from * 3 + a]!
    }
  })
  return { raw: { position, index }, normal: kept }
}

/** How much sky each point sees, among all the pieces. */
function openness(all: Field, position: Float32Array, normal: Float32Array, grain: number): Float32Array {
  const RAYS = 48
  const FAR = 0.22
  const grid = measure(all, grain)
  const open = new Float32Array(position.length / 3)
  for (let v = 0; v < open.length; v++) {
    const [x, y, z] = [position[v * 3]!, position[v * 3 + 1]!, position[v * 3 + 2]!]
    const [nx, ny, nz] = [normal[v * 3]!, normal[v * 3 + 1]!, normal[v * 3 + 2]!]
    let free = 0
    for (let ray = 0; ray < RAYS; ray++) {
      // Evenly on the ball, added to the normal: more rays straight up.
      const up = 1 - (2 * (ray + 0.5)) / RAYS
      const flat = Math.sqrt(1 - up * up)
      const angle = ray * 2.39996 + v
      const [a, b, c] = [nx * 1.02 + Math.cos(angle) * flat, ny * 1.02 + up, nz * 1.02 + Math.sin(angle) * flat]
      const long = hypot(a, b, c)
      let far = 0.008
      while (far < FAR) {
        const d = read(grid, x + (a / long) * far + nx * 0.006, y + (b / long) * far + ny * 0.006, z + (c / long) * far + nz * 0.006)
        if (d < 0.0005) break
        far += Math.max(d * 0.8, 0.005)
      }
      free += Math.min(1, far / FAR)
    }
    open[v] = free / RAYS
  }
  return open
}

/**
 * Shares out the triangles by the shape they are on. To lay a skin flat takes a
 * time that grows much faster than its triangles: a body with its horns, spines
 * and claws in one piece has to be cut, and where the material changes is the
 * place where nobody sees it.
 */
function cutByShape(field: Field, { position, index }: Raw, normal: Float32Array): { raw: Raw; normal: Float32Array }[] {
  const count = index.length / 3
  const of = new Int32Array(count)
  const edges = new Map<number, number>()
  const sides = new Int32Array(index.length).fill(-1)
  for (let face = 0; face < count; face++) {
    const v = [index[face * 3]!, index[face * 3 + 1]!, index[face * 3 + 2]!]
    const [x, y, z] = [0, 1, 2].map((a) => (position[v[0]! * 3 + a]! + position[v[1]! * 3 + a]! + position[v[2]! * 3 + a]!) / 3)
    field.plain(x!, y!, z!)
    of[face] = field.shapes.indexOf(field.nearest)
    for (let i = 0; i < 3; i++) {
      const [a, b] = [v[i]!, v[(i + 1) % 3]!]
      const key = Math.min(a, b) * 0x4000000 + Math.max(a, b)
      const other = edges.get(key)
      if (other === undefined) edges.set(key, face * 3 + i)
      else {
        sides[face * 3 + i] = Math.floor(other / 3)
        sides[other] = face
      }
    }
  }
  // A triangle alone among others goes with them.
  for (let turn = 0; turn < 4; turn++) {
    for (let face = 0; face < count; face++) {
      const near = [0, 1, 2].map((i) => sides[face * 3 + i]!).filter((side) => side >= 0).map((side) => of[side]!)
      const most = near.find((shape, i) => near.indexOf(shape) !== i)
      if (most !== undefined) of[face] = most
    }
  }
  const groups = new Map<number, number[]>()
  of.forEach((shape, face) => {
    const group = groups.get(shape) ?? []
    groups.set(shape, group)
    group.push(index[face * 3]!, index[face * 3 + 1]!, index[face * 3 + 2]!)
  })
  return [...groups.values()].map((group) => {
    // Only the points that it uses.
    const [own, points] = [new Map<number, number>(), [] as number[]]
    const near = group.map((v) => {
      if (!own.has(v)) {
        own.set(v, points.length)
        points.push(v)
      }
      return own.get(v)!
    })
    const gather = (from: Float32Array) => Float32Array.from({ length: points.length * 3 }, (_, i) => from[points[Math.floor(i / 3)]! * 3 + (i % 3)]!)
    return { raw: { position: gather(position), index: Uint32Array.from(near) }, normal: gather(normal) }
  })
}

/**
 * Makes the skin of the pieces, sharing out the triangles by their surface. The
 * first mesh is `coarse` times as large, for who is in a hurry.
 */
export async function makeSkin(pieces: readonly Piece[], triangles: number, size: number, isGrounded = false, coarse = 1): Promise<Skin> {
  await Promise.all([MeshoptSimplifier.ready, watlas.Initialize()])
  const all = new Field(pieces.flatMap(({ shapes }) => shapes))
  const raws = pieces.map((piece) => {
    const field = new Field(piece.shapes)
    const grain = piece.grain * coarse
    const whole = polygons(field, grain)
    const raw = isGrounded ? grounded(whole) : whole
    return { raw, normal: settle(field, raw.position, grain), area: raw.index.length * grain ** 2 }
  })
  const whole = raws.reduce((sum, { area }) => sum + area, 0)
  const thinned = raws.map(({ raw, normal, area }) => thin(raw, normal, Math.round((triangles * area) / whole)))

  const parts = thinned.flatMap(({ raw, normal }, piece) => {
    const { shapes, isCut } = pieces[piece]!
    return (isCut ? cutByShape(new Field(shapes), raw, normal) : [{ raw, normal }]).map((part) => ({ ...part, piece }))
  })
  const atlas = new watlas.Atlas()
  for (const { raw, normal } of parts) {
    atlas.addMesh({
      vertexPositionData: raw.position,
      vertexCount: raw.position.length / 3,
      vertexPositionStride: 12,
      vertexNormalData: normal,
      vertexNormalStride: 12,
      indexData: raw.index,
      indexCount: raw.index.length,
    })
  }
  atlas.generate({ maxIterations: 3 }, { resolution: size, padding: 5, bilinear: true, rotateCharts: true })
  if (atlas.atlasCount !== 1) console.warn(`  ${atlas.atlasCount} sheets instead of one`)

  const skins = parts.map(({ raw, normal }, part) => {
    const mesh = atlas.getMesh(part)
    const count = mesh.vertexCount
    const index = new Uint32Array(mesh.indexCount)
    mesh.getIndexArray(index)
    const skin = { position: new Float32Array(count * 3), normal: new Float32Array(count * 3), uv: new Float32Array(count * 2), index }
    for (let v = 0; v < count; v++) {
      const { uv, xref } = mesh.getVertex(v)
      skin.position.set(raw.position.subarray(xref * 3, xref * 3 + 3), v * 3)
      skin.normal.set(normal.subarray(xref * 3, xref * 3 + 3), v * 3)
      skin.uv.set([uv[0] / atlas.width, uv[1] / atlas.height], v * 2)
    }
    return skin
  })
  atlas.delete()

  const vertices = skins.reduce((sum, { position }) => sum + position.length / 3, 0)
  const skin: Skin = {
    position: new Float32Array(vertices * 3),
    normal: new Float32Array(vertices * 3),
    uv: new Float32Array(vertices * 2),
    index: new Uint32Array(skins.reduce((sum, { index }) => sum + index.length, 0)),
    open: new Float32Array(vertices),
    piece: new Uint16Array(vertices),
  }
  let [v, i] = [0, 0]
  skins.forEach((part, n) => {
    skin.position.set(part.position, v * 3)
    skin.normal.set(part.normal, v * 3)
    skin.uv.set(part.uv, v * 2)
    skin.index.set(part.index.map((to) => to + v), i)
    skin.piece.fill(parts[n]!.piece, v, v + part.position.length / 3)
    v += part.position.length / 3
    i += part.index.length
  })
  skin.open = openness(all, skin.position, skin.normal, 0.009 * coarse)
  return skin
}
