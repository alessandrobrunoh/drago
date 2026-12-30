/** Pieces of shader that more than one layer needs. */

/** Corner of the triangle where nothing is drawn, for what is over or not yet begun. */
export const HIDE = 'gl_Position = vec4(2.0, 2.0, 2.0, 1.0);'

export const COMMON = /* glsl */ `
uniform float uNow;

// Colours are those of the screen already. With glow the light adds up, without
// it the colour covers what is behind: the same blending does both.
vec4 ink(vec3 color, float alpha, float glow) {
  float a = clamp(alpha, 0.0, 1.0);
  return vec4(color * a, a * (1.0 - clamp(glow, 0.0, 1.0)));
}

/** Puts a colour made by ink over another. */
vec4 over(vec4 below, vec4 above) {
  return above + below * (1.0 - above.a);
}

float hash(vec2 p) {
  vec3 q = fract(vec3(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = p - i;
  f = f * f * (3.0 - 2.0 * f);
  return mix(
    mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
    mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x),
    f.y
  );
}

`

/** It measures pixels, so only for the fragment shaders. */
export const STROKE = /* glsl */ `
/** One on a line of this half width, with an edge as soft as a pixel. */
float stroke(float away, float width) {
  float soft = max(fwidth(away), 0.0001);
  return 1.0 - smoothstep(width, width + soft, abs(away));
}

/** The same line once for each unit. Its softness ignores the jump of fract. */
float stripes(float along, float width) {
  float soft = max(fwidth(along), 0.0001);
  return 1.0 - smoothstep(width, width + soft, abs(fract(along) - 0.5));
}
`

/**
 * The shapes of `area.ts`, in tiles: x along the direction, y aside.
 * `kind` and `size` are its `kind`, `a` and `b`.
 */
export const SHAPES = /* glsl */ `
/** Tiles from the border: less than zero inside. */
float border(vec2 p, float kind, vec2 size) {
  if (kind < 0.5) return length(p) - size.x;
  if (kind < 1.5) {
    p.y = abs(p.y);
    vec2 side = vec2(cos(size.y), sin(size.y));
    float arc = length(p) - size.x;
    float edge = length(p - side * clamp(dot(p, side), 0.0, size.x));
    return max(arc, edge * sign(side.x * p.y - side.y * p.x));
  }
  if (kind < 2.5) p.x -= size.x * 0.5;
  vec2 half_ = kind < 2.5 ? vec2(size.x * 0.5, size.y) : size;
  vec2 q = abs(p) - half_;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0);
}

/** From 0, where the spell comes from, to 1, where it ends. */
float reach(vec2 p, float kind, vec2 size) {
  if (kind < 1.5) return length(p) / size.x;
  if (kind < 2.5) return p.x / size.x;
  return abs(p.y) / size.y;
}

/** The point of the shape for a corner, from 0 to 1, of the square around it. */
vec2 spread(vec2 corner, float kind, vec2 size, float margin) {
  vec2 low = -size.xx;
  vec2 high = size.xx;
  if (kind > 2.5) {
    low = -size;
    high = size;
  } else if (kind > 1.5) {
    low = vec2(0.0, -size.y);
    high = size;
  } else if (kind > 0.5) {
    bool isWide = size.y > 1.5707963;
    float aside = isWide ? size.x : size.x * sin(size.y);
    low = vec2(isWide ? size.x * cos(size.y) : 0.0, -aside);
    high = vec2(size.x, aside);
  }
  return mix(low - margin, high + margin, corner);
}

vec3 lay(vec3 at, vec2 direction, vec2 p) {
  return at + vec3(direction.x * p.x - direction.y * p.y, 0.0, direction.y * p.x + direction.x * p.y);
}
`
