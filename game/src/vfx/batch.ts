/**
 * Many things drawn in one call. The numbers of each one are groups of four in
 * a single buffer, of a size that never changes.
 */

import {
  AddEquation,
  BufferGeometry,
  CustomBlending,
  DoubleSide,
  DynamicDrawUsage,
  Float32BufferAttribute,
  InstancedBufferGeometry,
  InstancedInterleavedBuffer,
  InterleavedBufferAttribute,
  Mesh,
  OneFactor,
  OneMinusSrcAlphaFactor,
  ShaderMaterial,
  type Side,
} from 'three'
import { COMMON, STROKE } from './glsl'
import { Ring } from './pool'

/** Shared by reference: one change reaches every material. */
export type Uniforms = Record<string, { value: unknown }>

/** A material for shaders that end with `ink`. */
export function inked(uniforms: Uniforms, vertex: string, fragment: string, side: Side = DoubleSide): ShaderMaterial {
  return new ShaderMaterial({
    uniforms,
    vertexShader: COMMON + vertex,
    fragmentShader: COMMON + STROKE + fragment,
    transparent: true,
    depthWrite: false,
    toneMapped: false,
    side,
    // Both sides at once, or each would be a call more.
    forceSinglePass: true,
    blending: CustomBlending,
    blendEquation: AddEquation,
    blendSrc: OneFactor,
    blendDst: OneMinusSrcAlphaFactor,
  })
}

/** A square from 0 to 1. The shaders decide where its corners go. */
export function square(): BufferGeometry {
  const geometry = new BufferGeometry()
  geometry.setAttribute('position', new Float32BufferAttribute([0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0], 3))
  geometry.setIndex([0, 1, 2, 0, 2, 3])
  return geometry
}

abstract class Batch {
  readonly mesh: Mesh<InstancedBufferGeometry, ShaderMaterial>
  readonly data: Float32Array
  protected readonly buffer: InstancedInterleavedBuffer
  protected readonly geometry = new InstancedBufferGeometry()
  /** Numbers of each one. */
  protected readonly stride: number

  /** `names` are the attributes of the shader, each a `vec4`. */
  constructor(base: BufferGeometry, names: readonly string[], readonly size: number, material: ShaderMaterial, order: number) {
    this.stride = names.length * 4
    this.data = new Float32Array(size * this.stride)
    this.buffer = new InstancedInterleavedBuffer(this.data, this.stride)
    this.buffer.setUsage(DynamicDrawUsage)
    this.geometry.setIndex(base.getIndex())
    for (const name of ['position', 'normal']) {
      if (base.hasAttribute(name)) this.geometry.setAttribute(name, base.getAttribute(name))
    }
    names.forEach((name, i) => this.geometry.setAttribute(name, new InterleavedBufferAttribute(this.buffer, 4, i * 4)))
    this.geometry.instanceCount = 0
    this.mesh = new Mesh(this.geometry, material)
    // They are all over the field.
    this.mesh.frustumCulled = false
    this.mesh.matrixAutoUpdate = false
    this.mesh.renderOrder = order
    this.mesh.visible = false
  }

  dispose(): void {
    this.geometry.dispose()
    // Two batches may share it: the second time does nothing.
    this.mesh.material.dispose()
  }
}

/**
 * Written once and moved by the shader. When it is full the oldest is lost, so
 * only what is there for beauty goes here.
 */
export class RingBatch extends Batch {
  private readonly ring = new Ring(this.size)
  /** The first serial number that the card does not have yet. */
  private sent = 0
  private isRewritten = false
  /** When the last one ends: after that there is nothing to draw. */
  private until = -Infinity
  // Always the same two, not to make new ones at every frame.
  private readonly first = { start: 0, count: 0 }
  private readonly second = { start: 0, count: 0 }

  /** Where in `data` to write the next one, which lasts until this time. */
  take(until: number): number {
    if (until > this.until) this.until = until
    return this.ring.slot(this.ring.take()) * this.stride
  }

  /** The serial number that the next `take` will use. */
  get next(): number {
    return this.ring.next
  }

  /** Where one is, or -1 if it has been lost. */
  find(serial: number): number {
    return this.ring.holds(serial) ? this.ring.slot(serial) * this.stride : -1
  }

  /** After changing something found with `find`. */
  rewrite(): void {
    this.isRewritten = true
  }

  flush(now: number): void {
    const { ring, buffer, stride, size } = this
    const fresh = ring.next - this.sent
    if (fresh > 0 || this.isRewritten) {
      const ranges = buffer.updateRanges
      ranges.length = 0
      // Without ranges everything is sent.
      if (fresh < size && !this.isRewritten) {
        const from = ring.slot(this.sent)
        const { first, second } = this
        first.start = from * stride
        first.count = Math.min(fresh, size - from) * stride
        ranges.push(first)
        if (from + fresh > size) {
          second.start = 0
          second.count = (from + fresh - size) * stride
          ranges.push(second)
        }
      }
      buffer.needsUpdate = true
      this.sent = ring.next
      this.isRewritten = false
    }
    this.geometry.instanceCount = Math.min(ring.next, size)
    // What was written must be sent even if it is already over.
    this.mesh.visible = fresh > 0 || now < this.until
  }
}

/** Written again at each drawing, for what follows somebody or changes. */
export class ListBatch extends Batch {
  private count = 0
  private readonly range = { start: 0, count: 0 }

  begin(): void {
    this.count = 0
  }

  /** Where in `data` to write the next one, or -1 when there is no place. */
  take(): number {
    return this.count === this.size ? -1 : this.count++ * this.stride
  }

  flush(): void {
    this.geometry.instanceCount = this.count
    this.mesh.visible = this.count > 0
    if (!this.count) return
    this.range.start = 0
    this.range.count = this.count * this.stride
    this.buffer.updateRanges.length = 0
    this.buffer.updateRanges.push(this.range)
    this.buffer.needsUpdate = true
  }
}
