/**
 * The borders of the spells on the ground. They are gameplay: the shape is the
 * one of the rules, and nothing that burns or shines is drawn over them.
 */

import { inked, ListBatch, square, type Uniforms } from '../batch'
import { SHAPES } from '../glsl'
import type { Tint } from '../palette'
import type { Place } from '../place'

export const STYLE = {
  /** The fill grows until the blow. */
  growing: 0,
  /** It strikes in a moment: full, and it beats. */
  due: 1,
  /** It stays on the ground. */
  staying: 2,
  /** What the hero is aiming, with its direction. */
  aimed: 3,
  /** Only a thin border. */
  range: 4,
} as const

/** Above everything else that lies on the ground. */
const HEIGHT = 0.045

const VERTEX = /* glsl */ `
${SHAPES}
attribute vec4 aPlace; // x, z, direction
attribute vec4 aShape; // kind, sizes, how much it has grown
attribute vec4 aColor; // colour, strength
attribute vec4 aStyle; // style
varying vec2 vP;
varying vec4 vShape;
varying vec4 vColor;
varying float vStyle;

void main() {
  vP = spread(position.xy, aShape.x, aShape.yz, 0.15);
  vShape = aShape;
  vColor = aColor;
  vStyle = aStyle.x;
  vec3 at = lay(vec3(aPlace.x, ${HEIGHT}, aPlace.y), aPlace.zw, vP);
  gl_Position = projectionMatrix * viewMatrix * vec4(at, 1.0);
}
`

const FRAGMENT = /* glsl */ `
${SHAPES}
varying vec2 vP;
varying vec4 vShape;
varying vec4 vColor;
varying float vStyle;

void main() {
  float d = border(vP, vShape.x, vShape.yz);
  float soft = max(fwidth(d), 0.0001);
  float within = 1.0 - smoothstep(-soft, 0.0, d);
  float isRange = step(3.5, vStyle);
  // The line is inside: beyond it nobody is hit.
  float width = mix(0.075, 0.035, isRange) + soft * 0.5;
  float line = smoothstep(-width - soft, -width, d) * within;
  // A dark rim makes it readable also on something bright.
  float rim = smoothstep(0.0, soft, d) * (1.0 - smoothstep(0.03 + soft, 0.03 + soft * 2.0, d));

  float far = reach(vP, vShape.x, vShape.yz);
  float edge = max(fwidth(far), 0.0001);
  float fill = 0.0;
  float front = 0.0;
  if (vStyle < 0.5) {
    float grown = 1.0 - smoothstep(vShape.w - edge, vShape.w, far);
    fill = 0.12 + 0.24 * grown;
    front = (1.0 - smoothstep(edge, edge + 0.03, abs(far - vShape.w))) * 0.6;
  } else if (vStyle < 1.5) {
    fill = 0.34 + 0.12 * sin(uNow * 40.0);
  } else if (vStyle < 2.5) {
    fill = 0.07 + 0.02 * sin(uNow * 3.0);
  } else if (vStyle < 3.5) {
    // Arrows that go the way the spell goes. A circle goes nowhere.
    float way = fract(vP.x * 0.8 - abs(vP.y) * 0.8 - uNow * 1.2);
    float arrow = smoothstep(0.7, 0.76, way) * (1.0 - smoothstep(0.92, 0.98, way));
    fill = 0.16 + (vShape.x > 0.5 ? 0.12 * arrow : 0.0);
  }

  vec4 color = ink(vColor.rgb, max(fill, front) * within * vColor.a, 0.0);
  color = over(ink(vec3(0.05, 0.03, 0.04), rim * 0.45 * vColor.a * (1.0 - isRange), 0.0), color);
  color = over(color, ink(mix(vColor.rgb, vec3(1.0), 0.22), line * vColor.a, 0.0));
  if (color.a < 0.004) discard;
  gl_FragColor = color;
}
`

export class Warnings {
  readonly batch: ListBatch

  constructor(uniforms: Uniforms, size: number) {
    const material = inked(uniforms, VERTEX, FRAGMENT)
    this.batch = new ListBatch(square(), ['aPlace', 'aShape', 'aColor', 'aStyle'], size, material, 8)
  }

  /** `grown` goes from 0 to 1, and is only for `STYLE.growing`. */
  put(style: number, { x, z, dirX, dirZ, area }: Place, color: Tint, strength: number, grown = 1): void {
    this.write(style, x, z, dirX, dirZ, area.kind, area.a, area.b, color, strength, grown)
  }

  circle(style: number, x: number, z: number, radius: number, color: Tint, strength: number): void {
    this.write(style, x, z, 1, 0, 0, radius, 0, color, strength, 1)
  }

  private write(
    style: number, x: number, z: number, dirX: number, dirZ: number,
    kind: number, a: number, b: number, color: Tint, strength: number, grown: number,
  ): void {
    const { data } = this.batch
    const at = this.batch.take()
    if (at < 0) return
    data[at] = x
    data[at + 1] = z
    data[at + 2] = dirX
    data[at + 3] = dirZ
    data[at + 4] = kind
    data[at + 5] = a
    data[at + 6] = b
    data[at + 7] = grown
    data[at + 8] = color[0]
    data[at + 9] = color[1]
    data[at + 10] = color[2]
    data[at + 11] = strength
    data[at + 12] = style
  }
}
