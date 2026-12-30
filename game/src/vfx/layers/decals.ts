/**
 * What the spells leave on the ground: burns, cracks, light, signs. Two batches
 * with the same shader: the marks of a blow live on their own, the beds of the
 * zones are written again at each drawing because they may follow somebody.
 */

import { ATLAS, CELL, GLYPHS } from '../atlas'
import { inked, ListBatch, RingBatch, square, type Uniforms } from '../batch'
import { HIDE, SHAPES } from '../glsl'
import type { Tint } from '../palette'
import type { Place } from '../place'

export const PATTERN = {
  /** Black ground with embers that go out. */
  scorch: 0,
  cracks: 1,
  /** The light of a blow. There are no real lights. */
  flash: 2,
  /** Rounded rings that widen up to the border. */
  ring: 3,
  /** Circles and stars drawn with a compass. */
  sigil: 4,
  /** Rings that close on the middle. */
  implosion: 5,
  /** Runes that flow along the direction. */
  lane: 6,
  flames: 7,
  light: 8,
  rubble: 9,
  /** The way of a blade, in the air. */
  slash: 10,
  /** Around the feet of who cannot walk. */
  roots: 11,
  /** Three points that close on who is marked. */
  mark: 12,
} as const

const NAMES = ['aPlace', 'aLine', 'aShape', 'aColor'] as const
/** Above the ground, under the rings of the fighters. */
const HEIGHT = 0.014
const MARKS = 420

const VERTEX = /* glsl */ `
${SHAPES}
attribute vec4 aPlace; // point, birth
attribute vec4 aLine; // direction, life, pattern
attribute vec4 aShape; // kind, sizes, seed
attribute vec4 aColor; // colour, strength
varying vec2 vP;
varying vec4 vShape;
varying vec4 vColor;
varying vec3 vTime; // age, share of the life, pattern

void main() {
  float age = uNow - aPlace.w;
  if (age < 0.0 || age >= aLine.z) {
    ${HIDE}
    return;
  }
  vP = spread(position.xy, aShape.x, aShape.yz, 0.5);
  vShape = aShape;
  vColor = aColor;
  vTime = vec3(age, age / aLine.z, aLine.w);
  gl_Position = projectionMatrix * viewMatrix * vec4(lay(aPlace.xyz, aLine.xy, vP), 1.0);
}
`

const FRAGMENT = /* glsl */ `
${SHAPES}
${ATLAS}
varying vec2 vP;
varying vec4 vShape;
varying vec4 vColor;
varying vec3 vTime;

float bell(float x) { return exp(-x * x); }

vec2 turned(vec2 p, float angle) {
  float s = sin(angle);
  float c = cos(angle);
  return vec2(c * p.x - s * p.y, s * p.x + c * p.y);
}

/** Tiles from the sides of a triangle with this distance from its middle. */
float triangle(vec2 p, float size) {
  p.x = abs(p.x);
  return max(p.x * 0.866 + p.y * 0.5, -p.y) - size;
}

vec4 scorch(float d, float age, float u, float seed) {
  float rough = noise(vP * 2.3 + seed) * 0.6 + noise(vP * 6.0 + seed) * 0.4;
  float mask = 1.0 - smoothstep(-0.45, 0.0, d + (rough - 0.4) * 0.7);
  float veins = 1.0 - smoothstep(0.0, 0.1, abs(noise(vP * 3.1 - seed) - 0.5));
  float heat = veins * exp(-age * 1.8);
  vec3 color = mix(vec3(0.08, 0.055, 0.05), vColor.rgb * 1.25, heat);
  return ink(color, mask * (0.62 + 0.38 * heat) * (1.0 - smoothstep(0.55, 1.0, u)), heat * 0.8);
}

vec4 cracks(float d, float age, float u, float seed) {
  float open = 1.0 - smoothstep(age * 9.0 - 0.15, age * 9.0, reach(vP, vShape.x, vShape.yz));
  float large = abs(noise(vP * 1.25 + seed) - 0.5);
  float small = abs(noise(vP * 3.2 + seed * 2.0) - 0.5);
  float split = max(1.0 - smoothstep(0.02, 0.05, large), (1.0 - smoothstep(0.02, 0.07, small)) * 0.6);
  float lip = (1.0 - smoothstep(0.05, 0.1, large)) * (1.0 - split);
  float mask = (1.0 - smoothstep(-0.35, 0.0, d)) * open * (1.0 - smoothstep(0.6, 1.0, u));
  vec4 dark = ink(vec3(0.1, 0.075, 0.06), split * mask * 0.85, 0.0);
  return over(ink(vColor.rgb * 0.95, lip * mask * 0.45, 0.0), dark);
}

vec4 flash(float d, float u) {
  float light = d < 0.0 ? 1.0 : exp(-d * 6.0) * (1.0 - smoothstep(0.3, 0.5, d));
  float fall = (1.0 - u) * (1.0 - u);
  return ink(mix(vColor.rgb, vec3(1.0), 0.45 * fall), light * fall, 1.0);
}

vec4 rings(float d, float u) {
  float size = max(vShape.y, vShape.z);
  float far = reach(vP, vShape.x, vShape.yz) * size;
  float open = size * (1.0 - pow(1.0 - u, 2.2));
  float ring = bell((far - open) / 0.16);
  float second = bell((far - open * 0.68) / 0.1) * 0.55;
  float trail = far < open ? 0.22 * far / max(open, 0.01) : 0.0;
  float within = 1.0 - smoothstep(-0.05, 0.05, d);
  return ink(mix(vColor.rgb, vec3(1.0), 0.35 * ring), (ring + second + trail) * within * (1.0 - u), 0.85);
}

vec4 sigil(float d, float age, float u) {
  float drawn = min(1.0, age * 7.0);
  float fade = 1.0 - smoothstep(0.7, 1.0, u);
  float lines = 0.0;
  if (vShape.x < 0.5) {
    float size = vShape.y;
    vec2 p = vP / size;
    float r = length(p);
    float thin = 0.018 / max(1.0, size * 0.5);
    vec2 slow = turned(p, age * 0.7);
    vec2 back = turned(p, -age * 0.45);
    lines = max(stroke(r - 0.95, thin), stroke(r - 0.76, thin * 0.7));
    lines = max(lines, stroke(triangle(slow, 0.38), thin));
    lines = max(lines, stroke(triangle(-slow, 0.38), thin));
    lines = max(lines, stroke(r - 0.2, thin * 0.7));
    // Marks as on a clock, between the two outer circles.
    float part = fract(atan(back.y, back.x) / 6.2831853 * 24.0) - 0.5;
    lines = max(lines, (1.0 - smoothstep(0.08, 0.14, abs(part))) * step(0.8, r) * step(r, 0.91));
    lines *= step(fract(atan(slow.y, slow.x) / 6.2831853 + 0.5), drawn);
  } else {
    lines = max(stroke(d + 0.12, 0.02), stroke(d + 0.24, 0.012));
    lines = max(lines, stripes(vP.x * 0.9 - abs(vP.y) * 0.45 - age * 1.6, 0.025) * 0.8);
  }
  float within = 1.0 - smoothstep(-0.03, 0.0, d);
  return ink(mix(vColor.rgb, vec3(1.0), 0.3), (lines * 0.9 + 0.1) * within * fade, 0.65);
}

vec4 implosion(float d, float age, float u) {
  float far = reach(vP, vShape.x, vShape.yz);
  float closing = fract(far * 2.0 + u * 2.6);
  float line = smoothstep(0.72, 0.95, closing) * (1.0 - smoothstep(0.95, 1.0, closing));
  float spokes = pow(abs(sin(atan(vP.y, vP.x) * 9.0 + far * 3.0 + age * 5.0)), 14.0) * smoothstep(0.15, 0.6, far);
  float within = 1.0 - smoothstep(-0.05, 0.0, d);
  // The middle goes dark, as if the light fell in.
  vec4 hole = ink(vColor.rgb * 0.16, (1.0 - smoothstep(0.0, 0.85, far)) * 0.7 * u * within, 0.0);
  return over(hole, ink(mix(vColor.rgb, vec3(1.0), 0.3), (line + spokes * 0.5) * within, 0.8));
}

vec4 lane(float d, float age) {
  float within = 1.0 - smoothstep(-0.04, 0.0, d);
  vec2 flow = vec2(vP.x - age * 1.9, vP.y);
  vec2 q = flow / 0.95 + vec2(0.0, 0.5);
  vec2 cell = floor(q);
  float pick = hash(cell + vShape.w);
  // The top of the signs points where the lane goes.
  vec2 at = q - cell;
  at = (vec2(1.0 - at.y, at.x) - 0.5) / 0.72 + 0.5;
  float shown = step(0.0, min(at.x, at.y)) * step(max(at.x, at.y), 1.0) * step(0.3, pick);
  // Read everywhere, or the card could not choose the size of the texture.
  float glyph = drawing(${CELL.glyph}.0 + floor(pick * ${GLYPHS}.0 * 0.999), at) * shown;
  float beat = 0.55 + 0.45 * sin(flow.x * 0.8 + age * 5.0);
  float edge = fract(flow.x * 0.45);
  float rails = stroke(d + 0.2, 0.025) * smoothstep(0.1, 0.9, edge);
  float ends = min(1.0, min(vP.x, vShape.y - vP.x) * 1.6);
  vec4 floor_ = ink(vColor.rgb * 0.5, 0.26 * within, 0.35);
  return over(floor_, ink(mix(vColor.rgb, vec3(1.0), 0.3), (glyph * beat + rails) * within * clamp(ends, 0.0, 1.0), 0.7));
}

vec4 flames(float d, float age, float seed) {
  float slow = noise(vP * 1.3 + seed + vec2(age * 0.3, -age * 0.6));
  float fast = noise(vP * 3.4 - seed + vec2(-age * 1.1, age * 1.9));
  float body = slow * 0.6 + fast * 0.4;
  float mask = 1.0 - smoothstep(-0.5, 0.0, d + (body - 0.5) * 0.35);
  float hot = smoothstep(0.42, 0.72, body);
  vec3 color = mix(vColor.rgb * 0.55, mix(vColor.rgb, vec3(1.0, 0.86, 0.4), 0.55), hot);
  return over(ink(vec3(0.09, 0.05, 0.04), mask * 0.42, 0.0), ink(color, mask * (0.12 + 0.6 * hot), 0.85));
}

vec4 light(float d, float age, float seed) {
  float far = reach(vP, vShape.x, vShape.yz);
  float wave = bell((fract(far - age * 0.22) - 0.5) * 7.0);
  float rays = 0.5 + 0.5 * noise(vec2(atan(vP.y, vP.x) * 3.0 + seed, age * 0.5));
  float within = 1.0 - smoothstep(-0.5, 0.0, d);
  return ink(mix(vColor.rgb, vec3(1.0), 0.2), within * (0.13 + 0.2 * wave * rays), 0.8);
}

vec4 rubble(float d, float seed) {
  vec2 q = vP * 1.35 + (noise(vP * 1.7 + seed) - 0.5) * 1.1;
  // Rows that do not line up, as in a wall.
  q.x += step(1.0, mod(q.y, 2.0)) * 0.5;
  vec2 cell = floor(q);
  vec2 near = abs(q - cell - 0.5);
  float slab = 1.0 - smoothstep(0.36, 0.44, max(near.x, near.y));
  float shade = 0.5 + 0.35 * hash(cell + seed);
  float mask = 1.0 - smoothstep(-0.4, 0.0, d + (shade - 0.6) * 0.5);
  return ink(vColor.rgb * mix(0.22, shade, slab), mask * mix(0.5, 0.42, slab), 0.0);
}

vec4 slash(float u) {
  float r = length(vP) / vShape.y;
  float angle = atan(vP.y, vP.x) / max(vShape.z, 0.01);
  float front = mix(-1.1, 1.6, 1.0 - pow(1.0 - u, 2.5));
  float behind = (front - angle) * 0.62;
  float tail = behind < 0.0 ? 0.0 : max(0.0, 1.0 - behind);
  float blade = smoothstep(0.4, 0.93, r) * (1.0 - smoothstep(0.95, 1.0, r)) * step(abs(angle), 1.0);
  float edge = smoothstep(0.8, 0.93, r);
  float alpha = blade * tail * tail * (1.0 - smoothstep(0.65, 1.0, u));
  return ink(mix(vColor.rgb, vec3(1.0), 0.65 * edge), alpha, 0.55);
}

vec4 roots(float age) {
  float r = length(vP) / vShape.y;
  float angle = atan(vP.y, vP.x);
  float knot = 0.72 + 0.09 * sin(angle * 5.0 + 0.6);
  float other = 0.72 - 0.09 * sin(angle * 5.0 + 0.6);
  float coil = max(1.0 - smoothstep(0.05, 0.09, abs(r - knot)), 1.0 - smoothstep(0.05, 0.09, abs(r - other)));
  float thorn = pow(abs(cos(angle * 5.0)), 10.0) * step(0.72, r) * (1.0 - smoothstep(0.9, 1.0, r));
  float open = min(1.0, age * 6.0);
  vec4 shadow = ink(vec3(0.08, 0.06, 0.05), (1.0 - smoothstep(0.75, 1.0, r)) * 0.35, 0.0);
  return over(shadow, ink(vColor.rgb, max(coil, thorn) * open, 0.0));
}

vec4 mark(float age) {
  vec2 p = turned(vP / vShape.y, age * 0.9);
  float r = length(p);
  float part = 2.0943951;
  float angle = mod(atan(p.y, p.x) + part * 0.5, part) - part * 0.5;
  vec2 q = r * vec2(cos(angle), sin(angle));
  float beat = 0.05 * sin(age * 5.0);
  // A point towards the middle, on each third.
  float point = step(0.56 + beat, q.x) * step(abs(q.y), (q.x - 0.56 - beat) * 0.55) * step(q.x, 0.86 + beat);
  float ring = stroke(r - 0.93, 0.02) * step(0.35, abs(angle));
  return ink(mix(vColor.rgb, vec3(1.0), 0.2), max(point, ring) * 0.9, 0.35);
}

void main() {
  float d = border(vP, vShape.x, vShape.yz);
  float age = vTime.x;
  float u = vTime.y;
  float seed = vShape.w * 37.0;
  int pattern = int(vTime.z + 0.5);
  vec4 color;
  if (pattern == ${PATTERN.scorch}) color = scorch(d, age, u, seed);
  else if (pattern == ${PATTERN.cracks}) color = cracks(d, age, u, seed);
  else if (pattern == ${PATTERN.flash}) color = flash(d, u);
  else if (pattern == ${PATTERN.ring}) color = rings(d, u);
  else if (pattern == ${PATTERN.sigil}) color = sigil(d, age, u);
  else if (pattern == ${PATTERN.implosion}) color = implosion(d, age, u);
  else if (pattern == ${PATTERN.lane}) color = lane(d, age);
  else if (pattern == ${PATTERN.flames}) color = flames(d, age, seed);
  else if (pattern == ${PATTERN.light}) color = light(d, age, seed);
  else if (pattern == ${PATTERN.rubble}) color = rubble(d, seed);
  else if (pattern == ${PATTERN.slash}) color = slash(u);
  else if (pattern == ${PATTERN.roots}) color = roots(age);
  else color = mark(age);
  // The colour already has its alpha in it, so both fade together.
  color *= vColor.a;
  if (max(color.a, max(color.r, max(color.g, color.b))) < 0.004) discard;
  gl_FragColor = color;
}
`

export class Decals {
  readonly marks: RingBatch
  readonly beds: ListBatch

  constructor(uniforms: Uniforms, beds: number) {
    const material = inked(uniforms, VERTEX, FRAGMENT)
    this.beds = new ListBatch(square(), NAMES, beds, material, -2)
    this.marks = new RingBatch(square(), NAMES, MARKS, material, -1)
  }

  /** The mark of a blow, that ends on its own. */
  mark(pattern: number, { x, z, dirX, dirZ, area }: Place, birth: number, life: number, color: Tint, strength: number): void {
    const at = this.marks.take(birth + life)
    write(this.marks.data, at, pattern, x, HEIGHT, z, dirX, dirZ, area.kind, area.a, area.b, Math.random(), birth, life, color, strength)
  }

  round(pattern: number, x: number, z: number, radius: number, birth: number, life: number, color: Tint, strength: number): void {
    const at = this.marks.take(birth + life)
    write(this.marks.data, at, pattern, x, HEIGHT, z, 1, 0, 0, radius, 0, Math.random(), birth, life, color, strength)
  }

  /** The way of a blade at this height: `half` is half its angle. */
  swing(x: number, y: number, z: number, dirX: number, dirZ: number, length: number, half: number, birth: number, life: number, color: Tint): void {
    const at = this.marks.take(birth + life)
    write(this.marks.data, at, PATTERN.slash, x, y, z, dirX, dirZ, 1, length, half, 0, birth, life, color, 1)
  }

  /** For this drawing only. `seed` must stay the same, or it would flicker. */
  bed(pattern: number, { x, z, dirX, dirZ, area }: Place, birth: number, seed: number, color: Tint, strength: number): void {
    const at = this.beds.take()
    if (at < 0) return
    write(this.beds.data, at, pattern, x, HEIGHT, z, dirX, dirZ, area.kind, area.a, area.b, seed, birth, FOREVER, color, strength)
  }

  under(pattern: number, x: number, z: number, radius: number, birth: number, color: Tint, strength: number): void {
    const at = this.beds.take()
    if (at < 0) return
    write(this.beds.data, at, pattern, x, HEIGHT, z, 1, 0, 0, radius, 0, 0, birth, FOREVER, color, strength)
  }
}
/** Longer than a battle: who writes it decides when it ends. */
const FOREVER = 1e5

function write(
  data: Float32Array, at: number, pattern: number,
  x: number, y: number, z: number, dirX: number, dirZ: number,
  kind: number, a: number, b: number, seed: number,
  birth: number, life: number, color: Tint, strength: number,
): void {
  data[at] = x
  data[at + 1] = y
  data[at + 2] = z
  data[at + 3] = birth
  data[at + 4] = dirX
  data[at + 5] = dirZ
  data[at + 6] = life
  data[at + 7] = pattern
  data[at + 8] = kind
  data[at + 9] = a
  data[at + 10] = b
  data[at + 11] = seed
  data[at + 12] = color[0]
  data[at + 13] = color[1]
  data[at + 14] = color[2]
  data[at + 15] = strength
}
