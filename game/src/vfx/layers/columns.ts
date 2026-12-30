/**
 * What stands on the ground and is made of light: columns, pillars of fire, thin
 * beams, and the curtains of the walls. Each one is a single upright square.
 */

import { inked, ListBatch, RingBatch, square, type Uniforms } from '../batch'
import { HIDE } from '../glsl'
import type { Tint } from '../palette'
import type { Place } from '../place'

export const COLUMN = {
  /** Comes down from above, slow and round. */
  light: 0,
  /** Shoots up from the ground. */
  fire: 1,
  /** A line and two threads that turn around it. */
  beam: 2,
} as const

const NAMES = ['aFrom', 'aSize', 'aColor', 'aLine'] as const
const COLUMNS = 160
const CURTAIN_HEIGHT = 1.7

const VERTEX = /* glsl */ `
attribute vec4 aFrom; // x, z, birth, life
attribute vec4 aSize; // half width, height, kind, seed
attribute vec4 aColor; // colour, strength
attribute vec4 aLine; // along a wall, or zero to face the camera; whether it is a curtain
varying vec2 vAt; // from -1 to 1 across, in tiles for a curtain; from 0 to 1 up
varying vec4 vColor;
varying vec4 vMore; // age, share of the life, kind, seed
varying float vWall; // half length of a curtain, or zero

void main() {
  float age = uNow - aFrom.z;
  if (age < 0.0 || age >= aFrom.w) {
    ${HIDE}
    return;
  }
  bool isWall = aLine.z > 0.5;
  vec3 right = vec3(viewMatrix[0][0], 0.0, viewMatrix[2][0]);
  vec3 side = isWall ? vec3(aLine.x, 0.0, aLine.y) : normalize(right);
  float across = position.x * 2.0 - 1.0;
  vAt = vec2(isWall ? across * aSize.x : across, position.y);
  vColor = aColor;
  vMore = vec4(age, age / aFrom.w, aSize.z, aSize.w * 31.0);
  vWall = isWall ? aSize.x : 0.0;
  vec3 at = vec3(aFrom.x, position.y * aSize.y, aFrom.y) + side * across * aSize.x;
  gl_Position = projectionMatrix * viewMatrix * vec4(at, 1.0);
}
`

const FRAGMENT = /* glsl */ `
varying vec2 vAt;
varying vec4 vColor;
varying vec4 vMore;
varying float vWall;

vec4 column(float x, float y, float age, float u, float seed) {
  // It falls, stays, and becomes thinner until it is gone.
  float fallen = smoothstep(1.0 - age * 6.0 - 0.15, 1.0 - age * 6.0, y);
  float width = mix(1.0, 0.25, u * u);
  float q = x / width;
  float body = exp(-q * q * 3.2);
  float rays = 0.65 + 0.35 * noise(vec2(q * 4.0 + seed, y * 1.4 + age * 0.8));
  float ends = smoothstep(0.0, 0.07, y) * (1.0 - smoothstep(0.35, 1.0, y));
  float core = exp(-q * q * 18.0);
  float alpha = body * rays * ends * fallen * (1.0 - smoothstep(0.55, 1.0, u)) * (1.0 - smoothstep(0.9, 1.0, abs(x)));
  return ink(mix(vColor.rgb, vec3(1.0), 0.65 * core), alpha * 0.8, 0.9);
}

vec4 pillar(float x, float y, float age, float u, float seed) {
  float up = 1.0 - smoothstep(age * 8.0 - 0.2, age * 8.0, y);
  float n = noise(vec2(x * 2.2 + seed, y * 3.0 - age * 7.0)) * 0.65 + noise(vec2(x * 5.0 - seed, y * 7.0 - age * 12.0)) * 0.35;
  float body = 1.05 - abs(x) * 1.25 - y * 0.75 - u * 0.75 + (n - 0.5) * 1.1;
  float mask = smoothstep(0.0, 0.25, body);
  vec3 color = mix(vColor.rgb * vec3(0.95, 0.5, 0.4), vColor.rgb, smoothstep(0.05, 0.4, body));
  color = mix(color, vec3(1.0, 0.93, 0.65), smoothstep(0.4, 0.85, body));
  return ink(color, mask * up * smoothstep(0.0, 0.05, y) * (1.0 - smoothstep(0.75, 1.0, u)), 0.55);
}

vec4 beam(float x, float y, float age, float u) {
  float wave = sin(y * 11.0 - age * 9.0) * 0.55 * (1.0 - u);
  float lines = stroke(x, 0.05);
  lines = max(lines, stroke(x - wave, 0.035) * 0.8);
  lines = max(lines, stroke(x + wave, 0.035) * 0.8);
  float halo = exp(-x * x * 9.0) * 0.3;
  float ends = smoothstep(0.0, 0.04, y) * (1.0 - smoothstep(0.5, 1.0, y));
  float open = 1.0 - smoothstep(age * 9.0 - 0.1, age * 9.0, y);
  return ink(mix(vColor.rgb, vec3(1.0), 0.45 * lines), (lines + halo) * ends * open * (1.0 - smoothstep(0.6, 1.0, u)), 0.8);
}

/** A low wall that lets one see who is behind it. */
vec4 curtain(float x, float y, float age, float seed, int kind) {
  float open = min(1.0, age * 5.0);
  float side = smoothstep(0.0, 0.12, vWall - abs(x));
  float base = 1.0 - smoothstep(0.0, 0.1, y);
  float alpha = 0.0;
  float bright = 0.0;
  if (kind == ${COLUMN.fire}) {
    float n = noise(vec2(x * 1.9 + seed, y * 2.2 - age * 3.2)) * 0.6 + noise(vec2(x * 4.5, y * 5.0 - age * 6.0)) * 0.4;
    float body = 0.85 - y * 1.15 + (n - 0.5) * 1.3;
    alpha = smoothstep(0.1, 0.45, body) * 0.75;
    bright = smoothstep(0.55, 0.95, body);
  } else if (kind == ${COLUMN.light}) {
    float n = noise(vec2(x * 1.6 + seed, age * 0.5)) * 0.7 + noise(vec2(x * 4.0, age * 0.8 + seed)) * 0.3;
    alpha = pow(1.0 - y, 1.4) * (0.2 + 0.55 * n);
    bright = base;
  } else {
    // Two rows of thin lines that slide one over the other.
    float first = stripes(x * 1.5 + y * 0.5 - age * 0.35, 0.025);
    float second = stripes(x * 1.5 - y * 0.5 + age * 0.35, 0.025);
    alpha = max(first, second) * (1.0 - y * 0.75) + (1.0 - y) * 0.16 + stroke(y - 0.9, 0.012) * 0.6;
    bright = first * second;
  }
  alpha = max(alpha, base * 0.7) * side * (1.0 - smoothstep(open * 1.05 - 0.08, open * 1.05, y));
  return ink(mix(vColor.rgb, vec3(1.0), 0.55 * bright), alpha, 0.65);
}

void main() {
  int kind = int(vMore.z + 0.5);
  vec4 color;
  if (vWall > 0.0) color = curtain(vAt.x, vAt.y, vMore.x, vMore.w, kind);
  else if (kind == ${COLUMN.fire}) color = pillar(vAt.x, vAt.y, vMore.x, vMore.y, vMore.w);
  else if (kind == ${COLUMN.beam}) color = beam(vAt.x, vAt.y, vMore.x, vMore.y);
  else color = column(vAt.x, vAt.y, vMore.x, vMore.y, vMore.w);
  gl_FragColor = color * vColor.a;
}
`

export class Columns {
  readonly blows: RingBatch
  readonly curtains: ListBatch

  constructor(uniforms: Uniforms, curtains: number) {
    const material = inked(uniforms, VERTEX, FRAGMENT)
    this.blows = new RingBatch(square(), NAMES, COLUMNS, material, 4)
    this.curtains = new ListBatch(square(), NAMES, curtains, material, 3)
  }

  put(kind: number, x: number, z: number, radius: number, height: number, birth: number, life: number, color: Tint, strength: number): void {
    const at = this.blows.take(birth + life)
    write(this.blows.data, at, kind, x, z, radius, height, Math.random(), birth, life, color, strength, 0, 0, 0)
  }

  /** Along a `wall`, for this drawing only. */
  curtain(kind: number, { x, z, dirX, dirZ, area }: Place, birth: number, seed: number, color: Tint, strength: number): void {
    const at = this.curtains.take()
    if (at < 0) return
    write(this.curtains.data, at, kind, x, z, area.b, CURTAIN_HEIGHT, seed, birth, 1e5, color, strength, -dirZ, dirX, 1)
  }
}

function write(
  data: Float32Array, at: number, kind: number, x: number, z: number, half: number, height: number, seed: number,
  birth: number, life: number, color: Tint, strength: number, lineX: number, lineZ: number, isCurtain: number,
): void {
  data[at] = x
  data[at + 1] = z
  data[at + 2] = birth
  data[at + 3] = life
  data[at + 4] = half
  data[at + 5] = height
  data[at + 6] = kind
  data[at + 7] = seed
  data[at + 8] = color[0]
  data[at + 9] = color[1]
  data[at + 10] = color[2]
  data[at + 11] = strength
  data[at + 12] = lineX
  data[at + 13] = lineZ
  data[at + 14] = isCurtain
}
