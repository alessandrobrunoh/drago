/**
 * Everything small that flies: flames, dust, feathers, stars. The shader moves
 * them, so each one is written only once. The same shader draws the signs over
 * the heads, which are written again at each drawing.
 */

import { ATLAS } from '../atlas'
import { inked, ListBatch, RingBatch, square, type Uniforms } from '../batch'
import { HIDE } from '../glsl'
import type { Tint } from '../palette'

const NAMES = ['aFrom', 'aGo', 'aLook', 'aColor', 'aForce'] as const
const FLYING = 6000
/** Particles in half a second above which new ones thin out. */
const CROWDED = 2600

const VERTEX = /* glsl */ `
attribute vec4 aFrom; // point, birth
attribute vec4 aGo; // speed, life
attribute vec4 aLook; // size at the start and at the end, cell, turns
attribute vec4 aColor; // colour, glow
attribute vec4 aForce; // pull up or down, drag, how long along its way, strength
varying vec2 vUv;
varying vec4 vColor;
varying vec3 vMore; // strength, cell, share of the life

void main() {
  float age = uNow - aFrom.w;
  float u = age / aGo.w;
  if (age < 0.0 || u >= 1.0) {
    ${HIDE}
    return;
  }
  float drag = max(aForce.y, 0.001);
  float left = exp(-drag * age);
  vec3 at = aFrom.xyz + aGo.xyz * (1.0 - left) / drag;
  at.y = max(at.y + 0.5 * aForce.x * age * age, 0.05);
  vec4 seen = viewMatrix * vec4(at, 1.0);

  float size = mix(aLook.x, aLook.y, u);
  vec2 corner = position.xy - 0.5;
  if (aForce.z > 0.0) {
    vec3 speed = aGo.xyz * left + vec3(0.0, aForce.x * age, 0.0);
    vec2 way = (viewMatrix * vec4(speed, 0.0)).xy;
    way /= max(length(way), 0.001);
    seen.xy += way * corner.y * size * aForce.z + vec2(way.y, -way.x) * corner.x * size;
  } else {
    // Who does not turn stays upright. The others start from any angle.
    float angle = aLook.w == 0.0 ? 0.0 : aLook.w * age + fract(aFrom.x * 7.13 + aFrom.w * 3.71) * 6.2831853;
    float s = sin(angle);
    float c = cos(angle);
    seen.xy += vec2(c * corner.x - s * corner.y, s * corner.x + c * corner.y) * size;
  }
  vUv = position.xy;
  vColor = aColor;
  vMore = vec3(aForce.w * smoothstep(0.0, 0.1, u) * (1.0 - smoothstep(0.5, 1.0, u)), aLook.z, u);
  gl_Position = projectionMatrix * seen;
}
`

const FRAGMENT = /* glsl */ `
${ATLAS}
varying vec2 vUv;
varying vec4 vColor;
varying vec3 vMore;

void main() {
  float shape = drawing(vMore.y, vUv);
  float alpha = shape * vMore.x;
  if (alpha < 0.004) discard;
  // What glows is born almost white and cools down.
  float hot = vColor.a * pow(1.0 - vMore.z, 3.0) * shape * 0.75;
  gl_FragColor = ink(mix(vColor.rgb, vec3(1.0, 0.96, 0.86), hot), alpha, vColor.a);
}
`

/** What does not change between the particles of a kind. */
export interface Kind {
  cell: number
  /** Size at the end, as a share of the one at the start. */
  grows: number
  /** Radians in a second. 0 stays upright. */
  turns: number
  /** 1 is light, 0 is matter. */
  glow: number
  pull: number
  drag: number
  /** Length along its way for each unit of width. 0 always faces the camera. */
  stretch: number
  strength: number
}

export class Particles {
  readonly flying: RingBatch
  readonly signs: ListBatch
  private now = 0
  /** How many were born lately. */
  private crowd = 0

  constructor(uniforms: Uniforms, signs: number) {
    const material = inked(uniforms, VERTEX, FRAGMENT)
    this.flying = new RingBatch(square(), NAMES, FLYING, material, 6)
    this.signs = new ListBatch(square(), NAMES, signs, material, 9)
  }

  begin(now: number, delta: number): void {
    this.now = now
    this.crowd *= Math.exp(-delta * 2)
    this.signs.begin()
  }

  flush(): void {
    this.flying.flush(this.now)
    this.signs.flush()
  }

  /** Fewer of them when many are casting: at least one, so that all is seen. */
  many(count: number): number {
    return Math.max(1, Math.round(this.crowd > CROWDED ? (count * CROWDED) / this.crowd : count))
  }

  emit(
    kind: Kind, x: number, y: number, z: number, goX: number, goY: number, goZ: number,
    birth: number, life: number, size: number, color: Tint,
  ): void {
    this.crowd += 1
    const at = this.flying.take(birth + life)
    write(this.flying.data, at, kind, x, y, z, goX, goY, goZ, birth, life, size, color, kind.strength)
  }

  /** A sign of this drawing only, that faces the camera. */
  sign(cell: number, x: number, y: number, z: number, size: number, color: Tint, strength: number): void {
    const at = this.signs.take()
    if (at < 0) return
    SIGN.cell = cell
    // At a third of a long life nothing has faded.
    write(this.signs.data, at, SIGN, x, y, z, 0, 0, 0, this.now - 30, 100, size, color, strength)
  }
}
const SIGN: Kind = { cell: 0, grows: 1, turns: 0, glow: 0.25, pull: 0, drag: 0, stretch: 0, strength: 1 }

function write(
  data: Float32Array, at: number, kind: Kind,
  x: number, y: number, z: number, goX: number, goY: number, goZ: number,
  birth: number, life: number, size: number, color: Tint, strength: number,
): void {
  data[at] = x
  data[at + 1] = y
  data[at + 2] = z
  data[at + 3] = birth
  data[at + 4] = goX
  data[at + 5] = goY
  data[at + 6] = goZ
  data[at + 7] = life
  data[at + 8] = size
  data[at + 9] = size * kind.grows
  data[at + 10] = kind.cell
  data[at + 11] = kind.turns
  data[at + 12] = color[0]
  data[at + 13] = color[1]
  data[at + 14] = color[2]
  data[at + 15] = kind.glow
  data[at + 16] = kind.pull
  data[at + 17] = kind.drag
  data[at + 18] = kind.stretch
  data[at + 19] = strength
}
