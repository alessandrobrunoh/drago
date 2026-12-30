/** What flies from one place to another, with its trail behind. */

import { inked, ListBatch, square, type Uniforms } from '../batch'
import type { Tint } from '../palette'

export const STREAK = {
  arrow: 0,
  orb: 1,
  /** A head of flames as wide as what it hits, lying flat. */
  dragon: 2,
  rock: 3,
} as const

const VERTEX = /* glsl */ `
attribute vec4 aHead; // point, half width
attribute vec4 aTail; // point, kind
attribute vec4 aColor; // colour, strength
varying vec3 vAt; // in half widths: 1 at the tip, 0 at the middle of the head; aside; length of the trail
varying vec4 vColor;
varying float vKind;

void main() {
  vec3 way = aHead.xyz - aTail.xyz;
  float long_ = max(length(way), 0.001);
  way /= long_;
  vec3 towards = vec3(viewMatrix[0][2], viewMatrix[1][2], viewMatrix[2][2]);
  vec3 side = normalize(cross(aTail.w == ${STREAK.dragon}.0 ? vec3(0.0, 1.0, 0.0) : towards, way));
  float half_ = aHead.w;
  float along = mix(-long_ - half_, half_, position.x);
  float aside = position.y * 2.0 - 1.0;
  vAt = vec3(along / half_, aside, long_ / half_);
  vColor = aColor;
  vKind = aTail.w;
  vec3 at = aHead.xyz + way * along + side * aside * half_;
  gl_Position = projectionMatrix * viewMatrix * vec4(at, 1.0);
}
`

const FRAGMENT = /* glsl */ `
varying vec3 vAt;
varying vec4 vColor;
varying float vKind;

void main() {
  float x = vAt.x;
  float y = vAt.y;
  // From 1 at the head to 0 where the trail ends.
  float near = clamp(1.0 + min(x, 0.0) / max(vAt.z, 0.01), 0.0, 1.0);
  vec3 bright = mix(vColor.rgb, vec3(1.0), 0.6);
  vec4 color;
  int kind = int(vKind + 0.5);
  if (kind == ${STREAK.arrow}) {
    float trail = exp(-y * y * 14.0) * near * near * step(x, 0.6);
    float shaft = step(abs(y), 0.1) * step(-4.5, x) * step(x, 0.2);
    float point = step(0.0, x) * step(abs(y), (1.0 - x) * 0.42);
    color = ink(vColor.rgb, trail * 0.75, 0.8);
    color = over(color, ink(bright, max(shaft * 0.9, point), 0.25));
  } else if (kind == ${STREAK.orb}) {
    float r = length(vec2(max(x, 0.0) + min(x, 0.0) * 0.8, y));
    float trail = exp(-y * y * 7.0 / (0.25 + 0.75 * near)) * near * near * step(x, 0.0);
    float core = 1.0 - smoothstep(0.3, 0.55, r);
    float halo = exp(-r * r * 4.0) * (1.0 - smoothstep(0.85, 1.0, r));
    color = ink(vColor.rgb, max(trail * 0.7, halo), 0.85);
    color = over(color, ink(bright, core, 0.2));
  } else if (kind == ${STREAK.dragon}) {
    // A curved front, with the flames torn away behind it.
    float front = x - (0.95 - y * y * 1.1);
    float n = noise(vec2(x * 2.4 + uNow * 14.0, y * 4.5)) * 0.6 + noise(vec2(x * 5.0 + uNow * 24.0, y * 9.0)) * 0.4;
    float body = (1.0 - smoothstep(-0.1, 0.02, front)) * smoothstep(-0.25, 0.35, near * 1.15 - abs(y) * 0.55 - (1.0 - n) * 0.75 + 0.2);
    float crest = exp(-front * front * 40.0) * (1.0 - smoothstep(0.85, 1.0, abs(y)));
    float jaw = exp(-pow(abs(abs(y) - 0.42) * 7.0, 2.0)) * smoothstep(-1.6, 0.1, x) * step(front, 0.0);
    color = ink(mix(vColor.rgb * 0.8, vColor.rgb, n), body * 0.8, 0.5);
    color = over(color, ink(bright, max(crest, jaw * 0.7), 0.5));
  } else {
    float angle = atan(y, x) + uNow * 9.0;
    float r = length(vec2(x, y)) * (1.0 + 0.13 * cos(angle * 5.0));
    float rock = 1.0 - smoothstep(0.62, 0.68, r);
    float trail = near * near * (1.0 - smoothstep(0.25, 0.9, abs(y))) * step(x, 0.0);
    color = ink(vColor.rgb * 0.8, trail * 0.45, 0.0);
    color = over(color, ink(vColor.rgb * (0.55 + 0.35 * y + 0.2 * cos(angle * 5.0)), rock, 0.0));
  }
  color *= vColor.a;
  if (max(color.a, max(color.r, max(color.g, color.b))) < 0.004) discard;
  gl_FragColor = color;
}
`

export class Streaks {
  readonly batch: ListBatch

  constructor(uniforms: Uniforms, size: number) {
    this.batch = new ListBatch(square(), ['aHead', 'aTail', 'aColor'], size, inked(uniforms, VERTEX, FRAGMENT), 5)
  }

  /** From the end of the trail to the head. */
  put(
    kind: number, fromX: number, fromY: number, fromZ: number, x: number, y: number, z: number,
    half: number, color: Tint, strength: number,
  ): void {
    const { data } = this.batch
    const at = this.batch.take()
    if (at < 0) return
    data[at] = x
    data[at + 1] = y
    data[at + 2] = z
    data[at + 3] = half
    data[at + 4] = fromX
    data[at + 5] = fromY
    data[at + 6] = fromZ
    data[at + 7] = kind
    data[at + 8] = color[0]
    data[at + 9] = color[1]
    data[at + 10] = color[2]
    data[at + 11] = strength
  }
}
