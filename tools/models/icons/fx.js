/**
 * The lights of the icons: flames, blades of light, lightning, sparks, smoke, circles on the
 * ground. Each is a sheet that lies somewhere in the square: what is sculpted hides it when it
 * stands before it.
 */
import * as THREE from 'three'
import { EYE, NOISE } from './easel.js'
import { RAD, clamp, dice, lerp } from './kit.js'

const VERTEX = `
  in float order;
  out vec2 vUv;
  out vec3 vSpot;
  out float vOrder;
  void main() {
    vUv = uv;
    vOrder = order;
    vec4 spot = modelMatrix * vec4(position, 1.0);
    vSpot = spot.xyz;
    gl_Position = projectionMatrix * viewMatrix * spot;
  }`

const wrap = (body) => `
  in vec2 vUv;
  in vec3 vSpot;
  in float vOrder;
  layout(location = 0) out vec4 outColor;
  uniform sampler2D places;
  uniform vec3 edge, body, core;
  uniform float seed, power, cover, blend;
  uniform vec4 a, b;
  ${NOISE}
  // From nothing to the hottest: edge, body, core.
  vec3 heat(float t) {
    vec3 c = mix(edge, body, smoothstep(0.12, 0.5, t));
    return mix(c, core, smoothstep(0.5, 0.95, t)) * (0.5 + 1.5 * t);
  }
  void main() {
    vec2 at = vSpot.xy / (1.0 - vSpot.z / ${EYE.toFixed(5)}) * 0.5 + 0.5;
    float seen = smoothstep(-0.01, blend, vSpot.z - texture(places, at).w + 0.005);
    vec2 p = vUv * 2.0 - 1.0;
    vec4 made = vec4(0.0);
    ${body}
    made = max(made, 0.0) * seen;
    outColor = vec4(made.rgb * power, clamp(made.a * cover, 0.0, 1.0));
  }`

const BODIES = {
  glow: `
    float d = length(p);
    float t = pow(max(1.0 - d, 0.0), a.x);
    made = vec4(mix(body, core, t * t) * t, t);`,
  // Along y, from its root to its tips. a: how torn, how thin at the end, roundness at the root.
  flame: `
    float y = vUv.y;
    vec2 q = vec2(p.x, y * 2.6);
    float slow = fbm(vec3(q.x * 1.6 + seed, q.y * 1.3 - seed, seed));
    float fast = fbm(vec3(q.x * 4.0, q.y * 2.2, seed + 3.0) + slow);
    float x = p.x + (slow - 0.5) * a.x * 1.5 * y;
    float wide = mix(1.0, a.y, pow(y, 0.8)) * smoothstep(-0.02, a.z, y) * 0.8;
    float d = 1.0 - abs(x) / max(wide, 0.02);
    float t = d * 0.95 - (1.0 - fast * 1.35) * (0.25 + y * 1.35) * a.x - pow(y, 3.0) * 0.55 + 0.22;
    // The tongues have a clean edge.
    float shape = smoothstep(0.02, 0.14, t) * smoothstep(1.0, 0.85, y) * smoothstep(1.0, 0.8, abs(p.x));
    float hot = clamp(t * 1.05 + (fast - 0.5) * 0.7 - y * 0.18, 0.0, 1.0);
    made = vec4(heat(hot) * shape, shape);`,
  // A ball with its tail, head at the bottom.
  comet: `
    float y = vUv.y;
    float lines = fbm(vec3(p.x * 7.0 + seed, y * 1.1 - seed, seed)) * 0.65 + fbm(vec3(p.x * 16.0, y * 2.0, seed + 5.0)) * 0.35;
    float wide = y < a.x ? sqrt(max(1.0 - pow((a.x - y) / a.x, 2.0), 0.0)) : mix(1.0, a.y, pow((y - a.x) / (1.0 - a.x), 0.85));
    float d = 1.0 - abs(p.x) / max(wide * 0.92, 0.02);
    float far = clamp((y - a.x) / (1.0 - a.x), 0.0, 1.0);
    float t = d * 1.15 - (1.0 - lines * 1.25) * (0.2 + far * 1.7) - far * far * 0.4 + 0.12;
    float shape = smoothstep(0.0, 0.16, t);
    // The heart is where the head is, and the skin around it is darker.
    float heart = 1.0 - length(vec2(p.x, (y - a.x) / a.x * 0.8)) * 0.9;
    float hot = max(heart * 0.95, t * 0.62 - far * 0.2) + (lines - 0.5) * 0.75;
    made = vec4(heat(clamp(hot, 0.05, 1.0)) * shape, shape);`,
  // The way of a blade: u goes along it, v from the inside to the edge.
  slash: `
    float u = vUv.x, v = vUv.y;
    float ends = pow(sin(3.14159 * clamp(mix(u, sqrt(u), a.x), 0.0, 1.0)), 0.75);
    float lines = fbm(vec3(v * 13.0 + seed, u * 2.2, seed)) * 0.7 + fbm(vec3(v * 30.0, u * 3.0, seed + 2.0)) * 0.3;
    // A crescent: both its sides close at the ends.
    float low = (1.0 - ends) * 0.93, top = 1.0 - (1.0 - ends) * 0.06 - (lines - 0.5) * 0.02;
    float inside = clamp((v - low) / max(top - low, 0.01), 0.0, 1.0);
    float t = pow(inside, 1.5) * (0.15 + 1.45 * smoothstep(0.2, 0.75, lines)) * smoothstep(0.0, 0.5, ends);
    float rim = smoothstep(0.84, 0.97, inside) * smoothstep(0.05, 0.6, ends);
    t = max(t, rim * 1.05) * smoothstep(top, top - 0.02, v);
    made = vec4(heat(clamp(t, 0.0, 1.0)) * smoothstep(0.02, 0.2, t) , smoothstep(0.1, 0.6, t));`,
  // A line of light, u along it and v across.
  ray: `
    float across = abs(vUv.y * 2.0 - 1.0);
    float ends = smoothstep(0.0, a.x, vUv.x) * smoothstep(0.0, a.y, 1.0 - vUv.x);
    float t = pow(max(1.0 - across, 0.0), 1.4) * ends;
    made = vec4(heat(clamp(t * 1.2, 0.0, 1.0)) * smoothstep(0.0, 0.3, t), t);`,
  // A stroke of wind or of a brush.
  wind: `
    float across = vUv.y * 2.0 - 1.0;
    float lines = fbm(vec3(vUv.y * 9.0 + seed, vUv.x * 2.5, seed));
    float ends = pow(sin(3.14159 * clamp(vUv.x, 0.0, 1.0)), 0.6);
    float t = (1.0 - pow(abs(across), 2.0)) * (0.25 + 1.1 * lines) * ends;
    t = max(t, smoothstep(0.6, 0.8, across) * smoothstep(1.0, 0.86, across) * ends * a.x);
    made = vec4(heat(clamp(t, 0.0, 1.0)) * smoothstep(0.05, 0.3, t), smoothstep(0.1, 0.5, t));`,
  // Lances of light from the middle. a: how many, how thin, how far, a hole in the middle.
  burst: `
    float d = length(p);
    float turn = atan(p.y, p.x) / 6.28318 + 0.5;
    float k = turn * a.x;
    float cell = floor(k), f = abs(fract(k) - 0.5) * 2.0;
    float long_ = mix(0.45, 1.0, dab(vec3(cell, seed, 1.0))) * a.z;
    float t = max(1.0 - f - d / long_ * 0.95, 0.0) * smoothstep(a.w, a.w + 0.12, d);
    t = pow(t, a.y);
    float middle = pow(max(1.0 - d * 1.7, 0.0), 3.0) * step(a.w, 0.02);
    t = max(t * 1.3, middle * 1.4);
    made = vec4(heat(clamp(t, 0.0, 1.0)) * smoothstep(0.02, 0.18, t), t);`,
  // A sparkle with four points.
  star: `
    vec2 q = abs(p);
    float t = max(0.0, 1.0 - (q.x * a.x + q.y)) * max(0.0, 1.0 - q.y);
    t = max(t, max(0.0, 1.0 - (q.y * a.x + q.x)) * max(0.0, 1.0 - q.x));
    float d = length(p);
    t = pow(t, 1.3) + pow(max(1.0 - d * 2.2, 0.0), 2.0) * 0.8;
    made = vec4(heat(clamp(t * 1.4, 0.0, 1.0)) * smoothstep(0.0, 0.2, t), t);`,
  // A wave that runs away from the middle. a: radius, width, how torn.
  ring: `
    float d = length(p);
    float turn = atan(p.y, p.x);
    float torn = fbm(vec3(cos(turn) * 3.0 + seed, sin(turn) * 3.0, d * 2.0 + seed));
    float off = (d - a.x + (torn - 0.5) * a.z) / a.y;
    float t = off < 0.0 ? exp(off * 1.6) * (0.4 + torn * 0.7) : exp(-off * off * 9.0);
    t *= smoothstep(1.0, 0.92, d);
    made = vec4(heat(clamp(t, 0.0, 1.0)) * smoothstep(0.05, 0.3, t), t);`,
  // Smoke and dust, lit from above. a: how torn, softness.
  smoke: `
    float d = length(p);
    vec3 q = vec3(p * 1.9, seed), r = q + vec3(-0.18, 0.24, 0.0);
    float n = noise(q) * 0.6 + noise(q * 2.3) * 0.3 + noise(q * 5.0) * 0.1, m = noise(r) * 0.6 + noise(r * 2.3) * 0.3 + noise(r * 5.0) * 0.1;
    float t = 1.0 - d - (1.0 - n * 1.3) * a.x;
    float shape = smoothstep(0.0, a.y, t);
    float light = clamp(0.5 + (n - m) * 4.5 + p.y * 0.35 - p.x * 0.2, 0.0, 1.0);
    vec3 c = light < 0.5 ? mix(edge, body, light * 2.0) : mix(body, core, light * 2.0 - 1.0);
    made = vec4(c * shape, shape);`,
  // The light that goes up from a circle.
  pillar: `
    float lines = fbm(vec3(p.x * 6.0 + seed, vUv.y * 0.6, seed));
    float side = pow(max(1.0 - abs(p.x), 0.0), a.x);
    float t = side * (0.35 + lines) * pow(1.0 - vUv.y, a.y);
    made = vec4(heat(clamp(t * 1.25, 0.0, 1.0)) * smoothstep(0.0, 0.25, t), t);`,
  // Cracks full of light in the ground, more in the middle.
  cracks: `
    vec2 q = p * a.x + seed;
    vec2 cell = floor(q), f = fract(q);
    float one = 9.0, two = 9.0;
    vec2 near = vec2(0.0), way = vec2(0.0);
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
      vec2 g = vec2(float(i), float(j));
      vec2 o = vec2(dab(vec3(cell + g, 1.0)), dab(vec3(cell + g, 2.0)));
      vec2 r = g + o - f;
      float d = dot(r, r);
      if (d < one) { one = d; near = g; way = r; }
    }
    for (int j = -2; j <= 2; j++) for (int i = -2; i <= 2; i++) {
      vec2 g = near + vec2(float(i), float(j));
      vec2 o = vec2(dab(vec3(cell + g, 1.0)), dab(vec3(cell + g, 2.0)));
      vec2 r = g + o - f;
      if (dot(way - r, way - r) > 1e-4) two = min(two, dot(0.5 * (way + r), normalize(r - way)));
    }
    float far = length(p);
    float w = a.y * (1.0 - far);
    float t = smoothstep(w, w * 0.25, two) * smoothstep(1.0, 0.45, far);
    t += exp(-two * 9.0) * 0.4 * smoothstep(1.0, 0.2, far);
    made = vec4(heat(clamp(t, 0.0, 1.0)) * smoothstep(0.02, 0.25, t), t);`,
  // The skin of a bubble. a: how much its inside is seen.
  bubble: `
    float d = length(p);
    float z = sqrt(max(1.0 - d * d, 0.0));
    float rim = pow(1.0 - z, 1.8);
    float swirl = fbm(vec3(p * 2.4 + fbm(vec3(p * 2.0, seed)) * 1.6, z + seed));
    float t = rim * 0.95 + smoothstep(0.5, 0.72, swirl) * 0.32 * (0.4 + rim) + a.x;
    float shine = smoothstep(0.24, 0.05, length((p - vec2(-0.42, 0.52)) * vec2(1.0, 1.5) * mat2(0.8, -0.6, 0.6, 0.8)));
    float inside = smoothstep(1.0, 0.965, d);
    made = vec4((heat(clamp(t, 0.0, 1.0)) * smoothstep(0.0, 0.35, t) + core * shine * 1.5) * inside, (t * 0.7 + shine) * inside);`,
  sparks: `
    float t = max(0.0, 1.0 - abs(p.x) - abs(p.y));
    made = vec4(heat(clamp(t * 1.8 * vOrder, 0.0, 1.0)) * smoothstep(0.0, 0.25, t), t * 1.4);`,
  picture: `
    float t = texture(map, vUv).r;
    made = vec4(heat(clamp(t, 0.0, 1.0)) * smoothstep(0.03, 0.3, t), t);`,
}

const tone = (value) => new THREE.Color(value)

/** The colours of each kind of light: edge, body, core. */
export const HUE = {
  fire: [0xb01c04, 0xff7614, 0xffe08a],
  ember: [0x7a1204, 0xf04a0c, 0xffb040],
  gold: [0xa85a08, 0xffb62e, 0xfff3b8],
  holy: [0xc07a1c, 0xffd65a, 0xfffbe6],
  arcane: [0x4a14b8, 0xa552ff, 0xf3dcff],
  void: [0x3a0c72, 0x8a2be0, 0xff9cf0],
  blue: [0x0c3cb8, 0x2f9cff, 0xd8f6ff],
  ice: [0x1f6cc8, 0x7ad4ff, 0xffffff],
  teal: [0x046a70, 0x1fd6c0, 0xdcfff2],
  green: [0x1f7a1c, 0x7ee03a, 0xf4ffc0],
  red: [0x7a0410, 0xff2c20, 0xffc09a],
  blood: [0x4a0410, 0xc8101c, 0xff7a5a],
  steel: [0x4a5a80, 0xb4c8ea, 0xffffff],
  dust: [0x5a4034, 0xb08a64, 0xf2dcb4],
  smoke: [0x1e1822, 0x4c4250, 0x8f8490],
}

const SHEETS = new Map()

export function light(kind, geometry, hue, { power = 1, cover = 0.35, blend = 0.05, a = [0, 0, 0, 0], b = [0, 0, 0, 0], seed = 1, map } = {}) {
  const [edge, body, core] = (typeof hue === 'string' ? HUE[hue] : hue).map(tone)
  if (!geometry.getAttribute('order')) geometry.setAttribute('order', new THREE.BufferAttribute(new Float32Array(geometry.getAttribute('position').count).fill(1), 1))
  const material = new THREE.ShaderMaterial({
    glslVersion: THREE.GLSL3, vertexShader: VERTEX, fragmentShader: map ? wrap(BODIES[kind]).replace('uniform vec4 a, b;', 'uniform vec4 a, b;\n  uniform sampler2D map;') : wrap(BODIES[kind]),
    transparent: true, depthTest: false, depthWrite: false, side: THREE.DoubleSide,
    blending: THREE.CustomBlending, blendEquation: THREE.AddEquation, blendSrc: THREE.OneFactor, blendDst: THREE.OneMinusSrcAlphaFactor,
    blendSrcAlpha: THREE.OneFactor, blendDstAlpha: THREE.OneMinusSrcAlphaFactor,
    uniforms: {
      places: { value: null }, map: { value: map ?? null }, edge: { value: edge }, body: { value: body }, core: { value: core },
      seed: { value: seed * 7.31 }, power: { value: power }, cover: { value: cover }, blend: { value: blend },
      a: { value: new THREE.Vector4(...a) }, b: { value: new THREE.Vector4(...b) },
    },
  })
  const mesh = new THREE.Mesh(geometry, material)
  mesh.frustumCulled = false
  return mesh
}

export const square = (w, h, { root = false } = {}) => new THREE.PlaneGeometry(w, h).translate(0, root ? h / 2 : 0, 0)

/** A ribbon along points `[x, y, z]`, `wide(u)` its half width; it always looks at us. */
export function ribbon(points, wide, { n = 60, smooth = true } = {}) {
  const list = points.map(([x, y, z = 0]) => new THREE.Vector3(x, y, z))
  const line = smooth ? new THREE.CatmullRomCurve3(list, false, 'centripetal').getPoints(n) : list
  const [place, uv, index] = [[], [], []]
  const long = [0]
  for (let i = 1; i < line.length; i++) long.push(long[i - 1] + line[i].distanceTo(line[i - 1]))
  line.forEach((p, i) => {
    const t = line[Math.min(i + 1, line.length - 1)].clone().sub(line[Math.max(i - 1, 0)])
    const side = new THREE.Vector2(-t.y, t.x).normalize()
    const u = long[i] / long.at(-1)
    const w = typeof wide === 'function' ? wide(u) : wide
    place.push(p.x + side.x * w, p.y + side.y * w, p.z, p.x - side.x * w, p.y - side.y * w, p.z)
    uv.push(u, 1, u, 0)
    if (i) index.push(i * 2 - 2, i * 2 - 1, i * 2, i * 2, i * 2 - 1, i * 2 + 1)
  })
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(place, 3))
  geometry.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2))
  geometry.setIndex(index)
  return geometry
}

/** A part of a ring, from the angle `from` to `to`, as the way of a blade. */
export function sector(inside, outside, from, to, n = 90) {
  const [place, uv, index] = [[], [], []]
  for (let i = 0; i <= n; i++) {
    const a = lerp(from, to, i / n) * RAD
    for (const [r, v] of [[inside, 0], [outside, 1]]) {
      place.push(Math.cos(a) * r, Math.sin(a) * r, 0)
      uv.push(i / n, v)
    }
    if (i) index.push(i * 2 - 2, i * 2 - 1, i * 2, i * 2, i * 2 - 1, i * 2 + 1)
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(place, 3))
  geometry.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2))
  geometry.setIndex(index)
  return geometry
}

/** Many small diamonds of light: `list` has `[x, y, z, long, wide, angle, strength]`. */
export function diamonds(list) {
  const [place, uv, order, index] = [[], [], [], []]
  list.forEach(([x, y, z, long, wide, angle, strength = 1], i) => {
    const [c, s] = [Math.cos(angle), Math.sin(angle)]
    for (const [a, b] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) {
      place.push(x + c * a * long - s * b * wide, y + s * a * long + c * b * wide, z)
      uv.push((a + 1) / 2, (b + 1) / 2)
      order.push(strength)
    }
    index.push(i * 4, i * 4 + 1, i * 4 + 2, i * 4, i * 4 + 2, i * 4 + 3)
  })
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(place, 3))
  geometry.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2))
  geometry.setAttribute('order', new THREE.Float32BufferAttribute(order, 1))
  geometry.setIndex(index)
  return geometry
}

/** The way of a lightning between two points. */
export function jagged([x0, y0, z0 = 0], [x1, y1, z1 = z0], { seed = 1, steps = 7, wild = 0.12 } = {}) {
  const roll = dice(seed * 977 + 3)
  const [dx, dy] = [x1 - x0, y1 - y0]
  const long = Math.hypot(dx, dy) || 1
  return Array.from({ length: steps + 1 }, (_, i) => {
    const u = i / steps
    const off = i === 0 || i === steps ? 0 : roll(-1, 1) * wild * (i % 2 ? 1 : -0.6)
    return [x0 + dx * u - (dy / long) * off, y0 + dy * u + (dx / long) * off, lerp(z0, z1, u)]
  })
}

/** A drawing in white lines on black, to be painted with light: `draw(context, side)`. */
export function sheet(name, draw) {
  if (!SHEETS.has(name)) {
    const canvas = Object.assign(document.createElement('canvas'), { width: 1024, height: 1024 })
    const context = canvas.getContext('2d')
    context.fillStyle = '#000'
    context.fillRect(0, 0, 1024, 1024)
    context.translate(512, 512)
    context.scale(512, -512)
    context.strokeStyle = context.fillStyle = '#fff'
    context.lineCap = context.lineJoin = 'round'
    draw(context)
    const map = new THREE.CanvasTexture(canvas)
    Object.assign(map, { generateMipmaps: true, minFilter: THREE.LinearMipmapLinearFilter, anisotropy: 8, needsUpdate: true })
    SHEETS.set(name, map)
  }
  return SHEETS.get(name)
}

const line = (c, points, wide, close = false) => {
  c.lineWidth = wide
  c.beginPath()
  points.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y)))
  if (close) c.closePath()
  c.stroke()
}
const arc = (c, r, wide, x = 0, y = 0) => {
  c.lineWidth = wide
  c.beginPath()
  c.arc(x, y, r, 0, Math.PI * 2)
  c.stroke()
}
const GLYPHS = [
  [[0, -1], [0, 1], [0.6, 0.4]], [[-0.5, -1], [-0.5, 1], [0.5, 0], [0.5, -1]], [[-0.6, 1], [0, 0.2], [0.6, 1], [0, 0.2], [0, -1]],
  [[-0.5, -1], [0.5, 0.2], [-0.4, 0.4], [0.5, 1]], [[-0.5, 0], [0, 1], [0.5, 0], [0, -1], [-0.5, 0]], [[-0.5, 1], [0.5, 1], [-0.5, -1], [0.5, -1]],
  [[-0.5, -1], [-0.5, 0.6], [0.5, 1], [0.5, -0.6]], [[0, -1], [0, 1], [-0.6, 0.2], [0.6, -0.2]],
]
/** A magic circle: rings, signs between them and a star of `points` in the middle. */
export const circleSheet = (points = 6, name = `circle-${points}`) => sheet(name, (c) => {
  arc(c, 0.95, 0.045)
  arc(c, 0.72, 0.028)
  arc(c, 0.28, 0.022)
  for (let i = 0; i < 16; i++) {
    c.save()
    c.rotate((i / 16) * Math.PI * 2)
    c.translate(0, 0.835)
    c.scale(0.062, 0.062)
    line(c, GLYPHS[(i * 5) % GLYPHS.length], 0.38)
    c.restore()
  }
  const star = (turn, step) => Array.from({ length: points }, (_, i) => {
    const a = ((i * step) / points) * Math.PI * 2 + turn
    return [Math.cos(a) * 0.72, Math.sin(a) * 0.72]
  })
  if (points % 2 === 0) for (const turn of [0, 1]) line(c, star((turn * Math.PI * 2) / points + Math.PI / 2, 2).slice(0, points / 2), 0.03, true)
  else line(c, star(Math.PI / 2, 2), 0.03, true)
  for (let i = 0; i < points; i++) {
    const a = (i / points) * Math.PI * 2 + Math.PI / 2
    c.beginPath()
    c.arc(Math.cos(a) * 0.72, Math.sin(a) * 0.72, 0.05, 0, Math.PI * 2)
    c.fill()
  }
})
export { arc, line, clamp }
