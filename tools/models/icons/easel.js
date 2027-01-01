/**
 * Where an icon is painted. What is sculpted is not lit by the materials: first come its
 * colours, its normals and its depth, then a single light paints them all in the same way,
 * with dark hollows, worn bright edges, a warm sun and a coloured light from behind. Over it
 * come the lights (`fx.js`), the glow, the strokes of a brush, and last the reduction.
 *
 * The square goes from -1 to 1, +Y up, +Z towards who looks.
 */
import * as THREE from 'three'

/** The side of the painting, before it is reduced. */
export const WORK = 1024
/** How far the eye is: at z = 0 the square is seen whole. */
export const EYE = 1 / Math.tan((12 * Math.PI) / 180)

export const NOISE = `
  float dab(vec3 p) { p = fract(p * 0.1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
  float noise(vec3 p) {
    vec3 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    vec2 e = vec2(0.0, 1.0);
    return mix(
      mix(mix(dab(i), dab(i + e.yxx), f.x), mix(dab(i + e.xyx), dab(i + e.yyx), f.x), f.y),
      mix(mix(dab(i + e.xxy), dab(i + e.yxy), f.x), mix(dab(i + e.xyy), dab(i + e.yyy), f.x), f.y), f.z);
  }
  float fbm(vec3 p) {
    float sum = 0.0, part = 0.5;
    for (int i = 0; i < 5; i++) { sum += part * noise(p); p = p * 2.03 + 17.1; part *= 0.5; }
    return sum / 0.97;
  }`

const SCREEN = `
  out vec2 vUv;
  void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }`

const BACKGROUND = `
  in vec2 vUv;
  layout(location = 0) out vec4 outColor;
  uniform vec3 deep, tone, glow;
  uniform vec4 spot;
  uniform vec4 marks;
  ${NOISE}
  void main() {
    vec2 p = vUv * 2.0 - 1.0;
    vec2 d = p - spot.xy;
    float far = length(d) / spot.z;
    // Long strokes, along a slanted way.
    float c = cos(marks.x), s = sin(marks.x);
    vec2 way = vec2(c * p.x + s * p.y, -s * p.x + c * p.y);
    float stroke = fbm(vec3(way * vec2(1.6, 7.0), marks.w));
    float cloud = fbm(vec3(p * 2.2 + stroke * 0.7, marks.w + 4.0));
    float rays = noise(vec3(normalize(d + 1e-4) * 5.0, marks.w)) * noise(vec3(normalize(d + 1e-4) * 11.0, marks.w + 9.0));
    far += (cloud - 0.5) * 0.75 + (stroke - 0.5) * 0.35 * marks.y;
    vec3 color = mix(tone, deep, smoothstep(0.1, 1.15, far));
    color += glow * spot.w * exp(-far * far * 4.2);
    color += glow * marks.z * smoothstep(0.12, 0.5, rays) * exp(-far * 1.5);
    color *= 0.72 + 0.56 * stroke;
    outColor = vec4(color, 1.0);
  }`

const LIGHT = `
  in vec2 vUv;
  layout(location = 0) out vec4 outColor;
  uniform sampler2D paints, places, matters, back;
  uniform vec3 sunWay, sun, sky, earth, rim, rimWay;
  uniform float solid, outline;
  uniform vec3 ink;
  ${NOISE}
  const float EYE = ${EYE.toFixed(5)};
  vec3 spotAt(vec2 uv) { float z = texture(places, uv).w; return vec3((uv * 2.0 - 1.0) * (1.0 - z / EYE), z); }
  vec3 world(vec3 r) {
    // What a metal sees: a dark ground, a bright line, a sky.
    float up = r.y * 0.9 + r.x * -0.35;
    vec3 seen = mix(earth * 0.55, sky * 0.4, smoothstep(-0.8, -0.1, up));
    seen = mix(seen, sun * 1.15, smoothstep(0.08, 0.34, up) * (1.0 - smoothstep(0.42, 0.7, up)));
    return seen + sky * 0.5 * smoothstep(0.45, 0.95, up);
  }
  void main() {
    vec4 behind = texture(back, vUv);
    vec4 paint = texture(paints, vUv);
    float px = 1.0 / float(${WORK});
    if (paint.a < 0.5) {
      // A dark line around it keeps the shape clear on anything.
      float near = 0.0;
      for (int i = 0; i < 20; i++) {
        float a = float(i) * 0.31416;
        for (int j = 1; j <= 3; j++) near = max(near, texture(paints, vUv + vec2(cos(a), sin(a)) * outline * px * float(j) / 3.0).a * (1.15 - float(j) * 0.18));
      }
      near = clamp(near, 0.0, 1.0) * step(0.5, outline);
      outColor = vec4(mix(behind.rgb, ink, near * 0.9), max(behind.a, near * 0.94));
      outColor.rgb = solid > 0.5 ? outColor.rgb : ink * outColor.a;
      return;
    }
    vec4 matter = texture(matters, vUv);
    vec4 place = texture(places, vUv);
    vec3 n = normalize(place.xyz);
    vec3 p = spotAt(vUv);
    // Each touch of the brush has one light: it takes the side that its middle has.
    vec2 lean = mat2(0.8, 0.6, -0.6, 0.8) * vUv * vec2(1.0);
    vec2 cells = lean * vec2(46.0, 24.0);
    float best = 9.0;
    vec2 middle = cells;
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
      vec2 c = floor(cells) + vec2(float(i), float(j));
      vec2 o = c + vec2(dab(vec3(c, 1.0)), dab(vec3(c, 2.0)));
      float d = dot(o - cells, o - cells);
      if (d < best) { best = d; middle = o; }
    }
    vec2 touchAt = mat2(0.8, -0.6, 0.6, 0.8) * (middle / vec2(46.0, 24.0));
    vec4 touch = texture(places, touchAt);
    float same = smoothstep(0.09, 0.03, abs(touch.w - place.w)) * smoothstep(0.8, 0.9, dot(normalize(touch.xyz), n));
    n = normalize(mix(n, normalize(touch.xyz), same * 0.75));
    float dabbed = dab(vec3(floor(middle * 7.0), 5.0)) - 0.5;
    vec3 eye = normalize(vec3(0.0, 0.0, EYE) - p);
    float jitter = dab(vec3(gl_FragCoord.xy, 1.0));

    // Hollows, near and far.
    float shut = 0.0;
    for (int i = 0; i < 40; i++) {
      float r = sqrt((float(i) + jitter) / 40.0);
      float a = float(i) * 2.39996 + jitter * 6.283;
      vec3 d = spotAt(vUv + vec2(cos(a), sin(a)) * r * 0.13) - p;
      float l = length(d);
      shut += max(0.0, dot(n, d / (l + 1e-4)) - 0.12) * smoothstep(0.7, 0.1, l);
    }
    float open = clamp(1.0 - shut / 40.0 * 2.7, 0.0, 1.0);

    // Edges: how the normals turn around here.
    float edge = 0.0;
    for (int i = 1; i <= 2; i++) {
      float w = i == 1 ? 3.5 : 9.0;
      vec4 l = texture(places, vUv - vec2(w * px, 0.0)), r = texture(places, vUv + vec2(w * px, 0.0));
      vec4 u = texture(places, vUv + vec2(0.0, w * px)), d = texture(places, vUv - vec2(0.0, w * px));
      float reach = 0.10;
      float bend = 0.0;
      bend += (abs(r.w - place.w) < reach ? r.x - n.x : 0.25) - (abs(l.w - place.w) < reach ? l.x - n.x : -0.25);
      bend += (abs(u.w - place.w) < reach ? u.y - n.y : 0.25) - (abs(d.w - place.w) < reach ? d.y - n.y : -0.25);
      edge += clamp(bend, -1.4, 1.4) * 0.5;
    }

    // The shadow of a part on another.
    float lit = 1.0;
    for (int i = 1; i <= 26; i++) {
      vec3 q = p + n * 0.012 + sunWay * (float(i) + jitter - 0.5) * 0.026;
      vec2 at = q.xy / (1.0 - q.z / EYE) * 0.5 + 0.5;
      float gap = texture(places, at).w - q.z;
      if (gap > 0.012 && gap < 0.4) lit = min(lit, 0.12 + 0.03 * float(i));
    }

    float grain = noise(vec3(p.xy * vec2(26.0, 15.0) + p.z * 9.0, 3.0)) - 0.5;
    float facing = dot(n, sunWay);
    float plane = facing + grain * 0.24;
    float day = (smoothstep(-0.22, 0.3, plane) * 0.6 + smoothstep(0.42, 0.72, plane) * 0.5) * lit;
    // Darker below, and no two touches the same.
    vec3 color = paint.rgb * mix(0.62, 1.1, smoothstep(-0.95, 0.6, p.y)) * (1.0 + dabbed * 0.24);
    vec3 half_ = normalize(sunWay + eye);
    vec3 fill = mix(earth, sky, n.y * 0.5 + 0.5) * (0.3 + 0.7 * open);
    vec3 plain = color * (fill + sun * day);
    // Darks stay full of colour.
    plain = mix(plain, plain * (0.55 + color / (max(color.r, max(color.g, color.b)) + 0.02)) * 0.8, 0.45 * (1.0 - day));
    float gleam = pow(max(dot(n, half_), 0.0), mix(14.0, 90.0, matter.y)) * lit;
    plain += sun * gleam * matter.y * (0.25 + 0.6 * color);
    vec3 mirror = color * world(reflect(-eye, n) + grain * 0.12) * (0.45 + 0.55 * lit) * (0.35 + 0.65 * open) * 1.5;
    mirror += color * sun * day * 0.4 + sun * (0.35 + 0.65 * color) * gleam * 1.1;
    vec3 seen = mix(plain, mirror, matter.x);
    seen *= mix(1.0, open, 0.55);
    seen *= 1.0 - 0.62 * smoothstep(0.05, 0.85, -edge);
    float high = smoothstep(0.12, 0.85, edge) * (0.35 + 0.65 * smoothstep(-0.4, 0.5, facing));
    seen += (color * 0.9 + 0.1) * sun * high * mix(0.5, 1.15, matter.x) * (0.7 + grain);
    float graze = pow(1.0 - clamp(dot(n, eye), 0.0, 1.0), 2.2);
    seen += rim * graze * smoothstep(-0.25, 0.75, dot(n, rimWay)) * (0.3 + 0.7 * open);
    // What is only lit never burns: that is left to the lights.
    seen = seen * (1.0 + seen * 0.12) / (1.0 + seen * 0.46);
    seen = mix(seen, paint.rgb * matter.z * (0.75 + 0.5 * n.z), clamp(matter.z, 0.0, 1.0) * matter.w);
    outColor = vec4(seen, 1.0);
  }`

const BLUR = `
  in vec2 vUv;
  layout(location = 0) out vec4 outColor;
  uniform sampler2D map;
  uniform vec2 way;
  uniform float keep;
  void main() {
    vec4 sum = vec4(0.0);
    float all = 0.0;
    for (int i = -12; i <= 12; i++) {
      float w = exp(-float(i * i) / 50.0);
      vec4 c = texture(map, vUv + way * float(i));
      if (keep > 0.0) { float top = max(c.r, max(c.g, c.b)); c *= smoothstep(keep, keep * 2.4, top); c = min(c, vec4(5.0)); }
      sum += c * w; all += w;
    }
    outColor = sum / all;
  }`

const JOIN = `
  in vec2 vUv;
  layout(location = 0) out vec4 outColor;
  uniform sampler2D map, near, middle, wide;
  uniform float bloom;
  void main() {
    vec4 c = texture(map, vUv);
    vec3 add = (texture(near, vUv).rgb * 0.42 + texture(middle, vUv).rgb * 0.36 + texture(wide, vUv).rgb * 0.34) * bloom;
    c.rgb += add;
    c.a = max(c.a, clamp(max(add.r, max(add.g, add.b)) * 0.9, 0.0, 1.0));
    c.a = clamp(c.a, 0.0, 1.0);
    // The light burns towards white, as on a photograph.
    c.rgb = 1.0 - exp(-c.rgb * 1.22);
    outColor = c;
  }`

const TENSOR = `
  in vec2 vUv;
  layout(location = 0) out vec4 outColor;
  uniform sampler2D map;
  void main() {
    vec2 e = vec2(1.5 / float(${WORK}), 0.0);
    vec3 x = texture(map, vUv + e.xy).rgb - texture(map, vUv - e.xy).rgb;
    vec3 y = texture(map, vUv + e.yx).rgb - texture(map, vUv - e.yx).rgb;
    outColor = vec4(dot(x, x), dot(y, y), dot(x, y), 1.0) * 40.0;
  }`

/** The brush: each place takes the colour of the calmest side around it, along the shapes. */
const BRUSH = `
  in vec2 vUv;
  layout(location = 0) out vec4 outColor;
  uniform sampler2D map, tensor;
  uniform float reach;
  void main() {
    vec3 g = texture(tensor, vUv).xyz;
    float root = sqrt((g.x - g.y) * (g.x - g.y) + 4.0 * g.z * g.z);
    float big = 0.5 * (g.x + g.y + root), small = 0.5 * (g.x + g.y - root);
    vec2 t = length(vec2(big - g.x, -g.z)) > 1e-5 ? normalize(vec2(big - g.x, -g.z)) : vec2(0.0, 1.0);
    float along = big + small > 1e-5 ? (big - small) / (big + small) : 0.0;
    float a = reach * clamp(1.0 + along, 1.0, 2.0), b = reach / clamp(1.0 + along, 1.0, 2.0);
    vec4 sums[8];
    vec4 mean[8];
    float weight[8];
    for (int k = 0; k < 8; k++) { sums[k] = vec4(0.0); mean[k] = vec4(0.0); weight[k] = 0.0; }
    int most = int(ceil(a));
    for (int j = -most; j <= most; j += 1) for (int i = -most; i <= most; i += 1) {
      vec2 o = vec2(float(i), float(j));
      vec2 v = vec2(dot(o, t) / a, dot(o, vec2(-t.y, t.x)) / b);
      float r = dot(v, v);
      if (r > 1.0) continue;
      vec4 c = texture(map, vUv + o / float(${WORK}));
      float turn = atan(v.y, v.x) / 0.785398 + 8.0;
      int k = int(floor(turn + 0.5)) % 8;
      float w = exp(-2.2 * r);
      if (r < 0.02) { for (int q = 0; q < 8; q++) { mean[q] += c * w; sums[q] += c * c * w; weight[q] += w; } }
      else { mean[k] += c * w; sums[k] += c * c * w; weight[k] += w; }
    }
    vec4 total = vec4(0.0);
    float all = 0.0;
    for (int k = 0; k < 8; k++) {
      vec4 m = mean[k] / weight[k];
      vec4 s = abs(sums[k] / weight[k] - m * m);
      float w = 1.0 / (1.0 + pow(900.0 * (s.r + s.g + s.b), 4.0));
      total += m * w; all += w;
    }
    outColor = total / max(all, 1e-6);
    if (all < 1e-6) outColor = texture(map, vUv);
  }`

const REDUCE = `
  in vec2 vUv;
  layout(location = 0) out vec4 outColor;
  uniform sampler2D map;
  uniform float side, solid, vignette, rich;
  void main() {
    float step_ = 1.0 / float(${WORK});
    int n = int(float(${WORK}) / side + 0.5);
    vec4 c = vec4(0.0);
    vec2 from = floor(vUv * side) / side + step_ * 0.5;
    for (int j = 0; j < n; j++) for (int i = 0; i < n; i++) c += texture(map, from + vec2(float(i), float(j)) * step_);
    c /= float(n * n);
    if (solid > 0.5) c.a = 1.0;
    vec3 v = c.a > 0.003 ? c.rgb / c.a : vec3(0.0);
    v = clamp(v, 0.0, 1.0);
    vec2 p = vUv * 2.0 - 1.0;
    float corner = dot(p * p, p * p);
    v *= 1.0 - vignette * smoothstep(0.35, 1.9, corner);
    v = pow(v, vec3(1.0 / 2.2));
    float grey = dot(v, vec3(0.3, 0.55, 0.15));
    v = clamp(mix(vec3(grey), v, rich), 0.0, 1.0);
    v = mix(v, v * v * (3.0 - 2.0 * v), 0.42);
    outColor = vec4(v, c.a);
  }`

const half = (options = {}) => ({ type: THREE.HalfFloatType, minFilter: THREE.LinearFilter, magFilter: THREE.LinearFilter, depthBuffer: false, ...options })
const color = (value) => (value?.isColor ? value : new THREE.Color(value))

export class Easel {
  constructor() {
    this.renderer = new THREE.WebGLRenderer({ antialias: false, alpha: true })
    this.renderer.setPixelRatio(1)
    this.renderer.setSize(WORK, WORK, false)
    this.renderer.autoClear = false
    this.renderer.outputColorSpace = THREE.LinearSRGBColorSpace
    this.renderer.sortObjects = true
    this.camera = new THREE.PerspectiveCamera(24, 1, 0.5, 14)
    this.camera.position.z = EYE
    this.camera.updateMatrixWorld()
    const plain = { type: THREE.FloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter }
    this.shapes = new THREE.WebGLRenderTarget(WORK, WORK, { ...plain, count: 3, depthBuffer: true })
    this.pages = [0, 1, 2].map(() => new THREE.WebGLRenderTarget(WORK, WORK, half()))
    this.blurs = [2, 4, 8, 2].flatMap((by) => [0, 1].map(() => new THREE.WebGLRenderTarget(WORK / by, WORK / by, half())))
    this.quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2))
    this.quad.frustumCulled = false
    this.flat = new THREE.Scene().add(this.quad)
    this.programs = new Map()
  }

  pass(source, uniforms, target) {
    let material = this.programs.get(source)
    if (!material) {
      material = new THREE.ShaderMaterial({
        glslVersion: THREE.GLSL3, vertexShader: SCREEN, fragmentShader: source, depthTest: false, depthWrite: false, blending: THREE.NoBlending,
        uniforms: Object.fromEntries(Object.keys(uniforms).map((name) => [name, { value: null }])),
      })
      this.programs.set(source, material)
    }
    for (const [name, value] of Object.entries(uniforms)) material.uniforms[name].value = value
    this.quad.material = material
    this.renderer.setRenderTarget(target)
    this.renderer.render(this.flat, this.camera)
  }

  blur(from, to, by, keep = 0) {
    const [first, second] = [this.blurs[to * 2], this.blurs[to * 2 + 1]]
    const step = by / WORK
    this.pass(BLUR, { map: from, way: new THREE.Vector2(step, 0), keep }, first)
    this.pass(BLUR, { map: first.texture, way: new THREE.Vector2(0, step), keep: 0 }, second)
    return second.texture
  }

  /** Paints a picture and returns its pixels, `side` large, from the top. */
  paint(picture, sides) {
    const { renderer, camera, shapes, pages } = this
    const { back, light } = picture
    const solid = back ? 1 : 0
    renderer.setRenderTarget(pages[0])
    renderer.setClearColor(0x000000, 0)
    renderer.clear()
    if (back) {
      this.pass(BACKGROUND, {
        deep: color(back.deep), tone: color(back.tone), glow: color(back.glow),
        spot: new THREE.Vector4(...(back.at ?? [0, 0]), back.wide ?? 0.9, back.power ?? 0.9),
        marks: new THREE.Vector4(((back.slant ?? 40) * Math.PI) / 180, back.strokes ?? 1, back.rays ?? 0, picture.seed),
      }, pages[0])
    }

    renderer.setRenderTarget(shapes)
    renderer.setClearColor(0x000000, 0)
    renderer.clear()
    // Far away where there is nothing.
    picture.solids.updateMatrixWorld(true)
    this.pass(`layout(location = 0) out vec4 a; layout(location = 1) out vec4 b; layout(location = 2) out vec4 c;
      void main() { a = vec4(0.0); b = vec4(0.0, 0.0, 1.0, -9.0); c = vec4(0.0); }`, {}, shapes)
    renderer.render(picture.solids, camera)

    const [paints, places, matters] = shapes.textures
    // The scene is seen in what stands in it.
    const around = (plain, name, part, more) => (back ? color(plain).clone().lerp(color(back[name]).clone().multiplyScalar(more), part) : color(plain))
    this.pass(LIGHT, {
      paints, places, matters, back: pages[0].texture, solid,
      sunWay: new THREE.Vector3(...(light.from ?? [-0.5, 0.75, 0.62])).normalize(), sun: color(light.sun ?? 0xffe2b8).clone().multiplyScalar(light.power ?? 1.95),
      sky: around(light.sky ?? 0x7d7aa8, 'glow', 0.22, 0.6), earth: around(light.earth ?? 0x4a2a44, 'glow', 0.5, 0.34),
      rim: color(light.rim ?? 0x6f7fc0).clone().multiplyScalar(light.rimPower ?? 1.1), rimWay: new THREE.Vector3(...(light.rimFrom ?? [0.75, -0.25, -0.2])).normalize(),
      ink: color(light.ink ?? 0x0a0609), outline: light.outline ?? (solid ? 7 : 11),
    }, pages[1])

    // The lights, over what they are not behind of.
    for (const mesh of picture.lights.children) mesh.material.uniforms.places.value = places
    picture.lights.updateMatrixWorld(true)
    renderer.setRenderTarget(pages[1])
    renderer.render(picture.lights, camera)

    const near = this.blur(pages[1].texture, 0, 1.2, 0.95)
    const middle = this.blur(near, 1, 4)
    const wide = this.blur(middle, 2, 11)
    this.pass(JOIN, { map: pages[1].texture, near, middle, wide, bloom: picture.bloom }, pages[0])
    this.pass(TENSOR, { map: pages[0].texture }, pages[2])
    const tensor = this.blur(pages[2].texture, 3, 1.6)
    this.pass(BRUSH, { map: pages[0].texture, tensor, reach: picture.brush }, pages[1])

    return sides.map((side) => {
      const small = new THREE.WebGLRenderTarget(side, side, { type: THREE.FloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter, depthBuffer: false })
      this.pass(REDUCE, { map: pages[1].texture, side, solid, vignette: solid ? picture.vignette : 0, rich: picture.rich }, small)
      const values = new Float32Array(side * side * 4)
      renderer.readRenderTargetPixels(small, 0, 0, side, side, values)
      small.dispose()
      return finished(values, side, side <= 300 ? 0.5 : 0.15)
    })
  }
}

/** Upright, a little sharper, with the colours that go on where nothing is seen. */
function finished(values, side, sharp) {
  const at = (x, y, c) => values[(Math.min(side - 1, Math.max(0, y)) * side + Math.min(side - 1, Math.max(0, x))) * 4 + c]
  const out = new Uint8ClampedArray(side * side * 4)
  for (let y = 0; y < side; y++) for (let x = 0; x < side; x++) {
    const a = at(x, y, 3)
    const i = ((side - 1 - y) * side + x) * 4
    for (let c = 0; c < 3; c++) {
      let [sum, all] = [0, 0]
      for (const [dx, dy, w] of [[1, 0, 1], [-1, 0, 1], [0, 1, 1], [0, -1, 1], [1, 1, 0.5], [-1, 1, 0.5], [1, -1, 0.5], [-1, -1, 0.5]]) {
        const k = w * at(x + dx, y + dy, 3)
        sum += at(x + dx, y + dy, c) * k
        all += k
      }
      const here = at(x, y, c)
      const mean = all > 0 ? sum / all : here
      out[i + c] = 255 * (a > 0.02 ? here + (here - mean) * sharp : mean)
    }
    out[i + 3] = 255 * a
  }
  return out
}
