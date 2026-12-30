/** Around who has a shield, and the ice of who cannot be touched. */

import { FrontSide, IcosahedronGeometry } from 'three'
import { inked, ListBatch, type Uniforms } from '../batch'
import type { Tint } from '../palette'

const VERTEX = /* glsl */ `
attribute vec4 aAt; // middle, radius
attribute vec4 aColor; // colour, strength
attribute vec4 aMore; // light of a blow, whether it is ice
varying vec3 vPoint;
varying vec4 vColor;
varying vec2 vMore;

void main() {
  vPoint = normalize(position);
  vColor = aColor;
  vMore = aMore.xy;
  // Ice is a tall block, the shield a ball.
  vec3 size = aAt.w * mix(vec3(1.0), vec3(0.8, 1.25, 0.8), aMore.y);
  gl_Position = projectionMatrix * viewMatrix * vec4(aAt.xyz + vPoint * size, 1.0);
}
`

const FRAGMENT = /* glsl */ `
varying vec3 vPoint;
varying vec4 vColor;
varying vec2 vMore;

void main() {
  vec3 towards = vec3(viewMatrix[0][2], viewMatrix[1][2], viewMatrix[2][2]);
  if (vMore.y > 0.5) {
    vec3 flat_ = normalize(cross(dFdx(vPoint), dFdy(vPoint)));
    float face = abs(dot(flat_, normalize(vec3(-0.283, 0.637, 0.717))));
    gl_FragColor = ink(mix(vColor.rgb * 0.75, vec3(1.0), face * face * 0.8), (0.4 + 0.25 * face) * vColor.a, 0.15);
    return;
  }
  float facing = clamp(dot(normalize(vPoint), towards), 0.0, 1.0);
  float rim = pow(1.0 - facing, 2.6);
  // A gleam that slides over it now and then.
  float gleam = smoothstep(0.96, 1.0, sin(vPoint.y * 2.0 + vPoint.x * 1.4 - uNow * 2.2));
  float alpha = 0.05 + rim * 0.75 + gleam * 0.16 + vMore.x * (0.25 + rim * 0.5);
  gl_FragColor = ink(mix(vColor.rgb, vec3(1.0), clamp(rim * 0.3 + vMore.x * 0.6, 0.0, 1.0)), alpha * vColor.a, 0.6);
}
`

export class Bubbles {
  readonly batch: ListBatch

  constructor(uniforms: Uniforms, size: number) {
    const material = inked(uniforms, VERTEX, FRAGMENT, FrontSide)
    this.batch = new ListBatch(new IcosahedronGeometry(1, 3), ['aAt', 'aColor', 'aMore'], size, material, 7)
  }

  /** `blow` is 1 when something has just hit it, and falls to 0. */
  put(x: number, y: number, z: number, radius: number, color: Tint, strength: number, blow: number, isIce: boolean): void {
    const { data } = this.batch
    const at = this.batch.take()
    if (at < 0) return
    data[at] = x
    data[at + 1] = y
    data[at + 2] = z
    data[at + 3] = radius
    data[at + 4] = color[0]
    data[at + 5] = color[1]
    data[at + 6] = color[2]
    data[at + 7] = strength
    data[at + 8] = blow
    data[at + 9] = isIce ? 1 : 0
  }
}
