/** Slabs that break out of the ground and shards that fly: the matter of the stone. */

import { CylinderGeometry, ShaderMaterial, type BufferGeometry } from 'three'
import { RingBatch, type Uniforms } from '../batch'
import { COMMON, HIDE } from '../glsl'
import type { Tint } from '../palette'

const SOLIDS = 900
/** Seconds to come out of the ground. */
const RISE = 0.13
const GRAVITY = 16

const VERTEX = /* glsl */ `
attribute vec4 aFrom; // point, birth
attribute vec4 aGo; // speed, life
attribute vec4 aSize; // half width, height, half depth, turn
attribute vec4 aLean; // lean on x and z, spin, shade
attribute vec4 aColor; // colour
varying vec3 vColor;

vec3 turnY(vec3 p, float angle) {
  float s = sin(angle);
  float c = cos(angle);
  return vec3(c * p.x + s * p.z, p.y, c * p.z - s * p.x);
}

vec3 turnAround(vec3 p, vec3 axis, float angle) {
  float c = cos(angle);
  return p * c + cross(axis, p) * sin(angle) + axis * dot(axis, p) * (1.0 - c);
}

void main() {
  float age = uNow - aFrom.w;
  float u = age / aGo.w;
  if (age < 0.0 || u >= 1.0) {
    ${HIDE}
    return;
  }
  vec3 p = position * aSize.xyz;
  // The sides of something stretched look the other way round.
  vec3 n = normalize(normal / max(aSize.xyz, vec3(0.001)));
  p = turnY(p, aSize.w);
  n = turnY(n, aSize.w);
  vec3 at = aFrom.xyz;
  if (aLean.z == 0.0) {
    vec3 axis = vec3(aLean.y, 0.0, -aLean.x);
    float lean = length(axis);
    if (lean > 0.001) {
      p = turnAround(p, axis / lean, lean);
      n = turnAround(n, axis / lean, lean);
    }
    float out_ = min(age / ${RISE}, 1.0);
    // A little too high, then it settles.
    float up = 1.0 - pow(1.0 - out_, 3.0) + 0.18 * sin(out_ * 3.1415927);
    float down = smoothstep(max(0.0, 1.0 - 0.35 / aGo.w), 1.0, u);
    p.y += aSize.y * 1.15 * (up - 1.0 - down);
  } else {
    vec3 axis = normalize(vec3(aLean.x, 0.4, aLean.y));
    p = turnAround(p, axis, aLean.z * age) * (1.0 - smoothstep(0.7, 1.0, u));
    n = turnAround(n, axis, aLean.z * age);
    at += aGo.xyz * age;
    at.y = max(at.y - ${GRAVITY / 2}.0 * age * age, 0.04);
  }
  // The light of the scene, near enough: these are gone in a moment.
  float sun = max(dot(n, vec3(-0.283, 0.637, 0.717)), 0.0);
  vColor = aColor.rgb * aLean.w * (0.48 + 0.2 * n.y + 0.5 * sun);
  gl_Position = projectionMatrix * viewMatrix * vec4(at + p, 1.0);
}
`

const FRAGMENT = /* glsl */ `
varying vec3 vColor;
void main() {
  gl_FragColor = vec4(vColor, 1.0);
}
`

/** A stump with five sides, its base on the ground. */
function shard(): BufferGeometry {
  const round = new CylinderGeometry(0.42, 1, 1, 5, 1).translate(0, 0.5, 0)
  // Each face on its own, for hard edges.
  const flat = round.toNonIndexed()
  flat.computeVertexNormals()
  round.dispose()
  return flat
}

export class Solids {
  readonly batch: RingBatch

  constructor(uniforms: Uniforms) {
    const material = new ShaderMaterial({ uniforms, vertexShader: COMMON + VERTEX, fragmentShader: FRAGMENT, toneMapped: false })
    this.batch = new RingBatch(shard(), ['aFrom', 'aGo', 'aSize', 'aLean', 'aColor'], SOLIDS, material, 0)
  }

  /** Comes out of the ground and goes back at the end. It leans by these angles. */
  slab(
    x: number, z: number, width: number, height: number, depth: number, yaw: number,
    leanX: number, leanZ: number, birth: number, life: number, color: Tint,
  ): void {
    this.write(x, 0, z, 0, 0, 0, width, height, depth, yaw, leanX, leanZ, 0, birth, life, color)
  }

  /** Thrown in the air, it falls and stays there a moment. */
  shard(
    x: number, y: number, z: number, goX: number, goY: number, goZ: number,
    size: number, birth: number, life: number, color: Tint,
  ): void {
    const spin = 6 + Math.random() * 10
    this.write(
      x, y, z, goX, goY, goZ, size, size * 1.5, size * 0.8, Math.random() * 6.28,
      Math.random() - 0.5, Math.random() - 0.5, spin, birth, life, color,
    )
  }

  /** Sends back into the ground the slabs from one serial number to another. */
  sink(from: number, to: number, now: number): void {
    const { batch } = this
    for (let serial = from; serial < to; serial++) {
      const at = batch.find(serial)
      if (at < 0) continue
      const age = now - batch.data[at + 3]!
      batch.data[at + 7] = Math.min(batch.data[at + 7]!, Math.max(0, age) + 0.35)
    }
    if (to > from) batch.rewrite()
  }

  private write(
    x: number, y: number, z: number, goX: number, goY: number, goZ: number,
    width: number, height: number, depth: number, yaw: number,
    leanX: number, leanZ: number, spin: number, birth: number, life: number, color: Tint,
  ): void {
    const { data } = this.batch
    const at = this.batch.take(birth + life)
    data[at] = x
    data[at + 1] = y
    data[at + 2] = z
    data[at + 3] = birth
    data[at + 4] = goX
    data[at + 5] = goY
    data[at + 6] = goZ
    data[at + 7] = life
    data[at + 8] = width
    data[at + 9] = height
    data[at + 10] = depth
    data[at + 11] = yaw
    data[at + 12] = leanX
    data[at + 13] = leanZ
    data[at + 14] = spin
    data[at + 15] = 0.8 + Math.random() * 0.35
    data[at + 16] = color[0]
    data[at + 17] = color[1]
    data[at + 18] = color[2]
  }
}
