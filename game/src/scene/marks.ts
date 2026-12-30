/**
 * What lies on the ground under the fighters or turns around them. One call to
 * draw each kind, however many the fighters are.
 */

import {
  BufferGeometry,
  CircleGeometry,
  Color,
  DoubleSide,
  Float32BufferAttribute,
  Group,
  InstancedMesh,
  Matrix4,
  Mesh,
  MeshBasicMaterial,
  RingGeometry,
  Shape as Outline,
  ShapeGeometry,
  type Material,
} from 'three'
import { RUNE_COLORS, SIDE_COLORS } from '../contracts'
import type { BattleInfo } from '../protocol'
import type { Look } from './looks'
import type { Place } from './motion'

/** Above the ground by as little as avoids flickering. */
const GROUND = 0.025
const GLYPHS = 3
/** Turns of the glyphs in a second. Slow: they are not a spell. */
const GLYPH_PACE = 0.09
const GLYPH_REACH = 0.72
const HERO_RING = 1.3

export class Marks {
  readonly root = new Group()
  private readonly rings: InstancedMesh
  private readonly blobs: InstancedMesh
  private readonly glyphs: InstancedMesh
  private readonly arrow: Mesh | null
  /** Who has glyphs, in the order of their instances. */
  private readonly casters: number[]
  private time = 0

  constructor(private readonly info: BattleInfo, private readonly looks: readonly Look[]) {
    const count = info.fighters.length
    this.rings = instances(new RingGeometry(0.5, 0.6, 36).rotateX(-Math.PI / 2), flat(0xffffff, 0.85), count)
    this.rings.renderOrder = 1
    const color = new Color()
    const white = new Color(0xffffff)
    for (const { id, side } of info.fighters) {
      color.set(SIDE_COLORS[side])
      if (id === info.hero) color.lerp(white, 0.45)
      this.rings.setColorAt(id, color)
    }

    this.blobs = instances(blob(), flat(0xffffff, 1, true), count)
    this.casters = info.fighters.filter(({ id }) => looks[id]!.hasGlyphs).map(({ id }) => id)
    const glow = new MeshBasicMaterial({ color: new Color(RUNE_COLORS.arcane).lerp(white, 0.2), side: DoubleSide })
    this.glyphs = instances(glyph(), glow, Math.max(1, this.casters.length * GLYPHS))

    this.arrow = info.hero === null ? null : new Mesh(chevron(), flat(0xffffff, 0.95))
    if (this.arrow) {
      ;(this.arrow.material as MeshBasicMaterial).color.set(SIDE_COLORS[0]).lerp(white, 0.6)
      this.arrow.renderOrder = 1
    }
    this.root.add(this.rings, this.blobs, this.glyphs)
    if (this.arrow) this.root.add(this.arrow)
  }

  /** The dead lose ring, glyphs and arrow, and keep only the shadow. */
  update(delta: number, places: readonly Place[], dead: Uint8Array, hasBlobs: boolean): void {
    this.time += delta
    this.blobs.visible = hasBlobs
    for (let id = 0; id < places.length; id++) {
      const { x, z } = places[id]!
      const { scale } = this.looks[id]!
      const size = dead[id] ? 0 : id === this.info.hero ? scale * HERO_RING : scale
      put(this.rings, id, x, GROUND, z, size, 0)
      if (hasBlobs) put(this.blobs, id, x, GROUND * 0.6, z, scale, 0)
    }
    this.rings.instanceMatrix.needsUpdate = true
    if (hasBlobs) this.blobs.instanceMatrix.needsUpdate = true

    for (let i = 0; i < this.casters.length; i++) {
      const id = this.casters[i]!
      const { x, z } = places[id]!
      for (let k = 0; k < GLYPHS; k++) {
        const angle = (this.time * GLYPH_PACE + k / GLYPHS + i * 0.13) * Math.PI * 2
        const y = 1.15 + 0.12 * Math.sin(this.time * 1.3 + k * 2.1)
        const reach = GLYPH_REACH
        put(this.glyphs, i * GLYPHS + k, x + Math.sin(angle) * reach, y, z + Math.cos(angle) * reach, dead[id] ? 0 : 1, angle)
      }
    }
    this.glyphs.visible = this.casters.length > 0
    this.glyphs.instanceMatrix.needsUpdate = true

    const { hero } = this.info
    if (this.arrow && hero !== null) {
      const { x, z, yaw } = places[hero]!
      this.arrow.visible = !dead[hero]
      this.arrow.position.set(x, GROUND, z)
      this.arrow.rotation.y = yaw
    }
  }

  dispose(): void {
    for (const mesh of [this.rings, this.blobs, this.glyphs, this.arrow]) {
      if (!mesh) continue
      mesh.geometry.dispose()
      ;(mesh.material as Material).dispose()
      if (mesh instanceof InstancedMesh) mesh.dispose()
    }
  }
}

function flat(color: number, opacity: number, vertexColors = false): MeshBasicMaterial {
  return new MeshBasicMaterial({ color, opacity, vertexColors, transparent: true, depthWrite: false })
}

function instances(geometry: BufferGeometry, material: Material, count: number): InstancedMesh {
  const mesh = new InstancedMesh(geometry, material, count)
  // They follow the fighters, so there is no fixed volume to test.
  mesh.frustumCulled = false
  for (let i = 0; i < count; i++) mesh.setMatrixAt(i, HIDDEN)
  return mesh
}
const HIDDEN = new Matrix4().makeScale(0, 0, 0)

/** Writes a matrix in place: position, one scale and the turn around `y`. */
function put(mesh: InstancedMesh, index: number, x: number, y: number, z: number, scale: number, yaw: number): void {
  const out = mesh.instanceMatrix.array
  const at = index * 16
  const sin = Math.sin(yaw) * scale
  const cos = Math.cos(yaw) * scale
  out[at] = cos
  out[at + 2] = -sin
  out[at + 5] = scale
  out[at + 8] = sin
  out[at + 10] = cos
  out[at + 12] = x
  out[at + 13] = y
  out[at + 14] = z
  out[at + 15] = 1
}

/** A dark spot that fades towards the edge. */
function blob(): BufferGeometry {
  const geometry = new CircleGeometry(0.62, 20).rotateX(-Math.PI / 2)
  const { count } = geometry.getAttribute('position')
  const colors = new Float32Array(count * 4)
  // The first vertex is the middle.
  colors[3] = 0.6
  geometry.setAttribute('color', new Float32BufferAttribute(colors, 4))
  return geometry
}

/** A sign of three strokes, readable from above and from the front. */
function glyph(): BufferGeometry {
  const sign = new Outline()
  sign.moveTo(0, 0.15)
  sign.lineTo(0.1, 0)
  sign.lineTo(0, -0.15)
  sign.lineTo(-0.1, 0)
  const hole = new Outline()
  hole.moveTo(0, 0.075)
  hole.lineTo(-0.045, 0)
  hole.lineTo(0, -0.075)
  hole.lineTo(0.045, 0)
  sign.holes.push(hole)
  return new ShapeGeometry(sign).rotateX(-0.5)
}

/** Points along +z, where the models look. */
function chevron(): BufferGeometry {
  const sign = new Outline()
  sign.moveTo(0, -1.12)
  sign.lineTo(0.24, -0.82)
  sign.lineTo(0, -0.92)
  sign.lineTo(-0.24, -0.82)
  return new ShapeGeometry(sign).rotateX(-Math.PI / 2)
}
