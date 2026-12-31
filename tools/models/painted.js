/**
 * The painted look, one for the whole scene: people, beasts, trees, stones and ground.
 *
 * `paint(material, matter)` adds it to any lit material, over what that material does.
 * `Painting` then goes over the finished picture as a painter would: it gathers the
 * small noise into strokes, lights the bevels and darkens the cracks.
 */
import * as T from 'three'
import { FullScreenQuad } from 'three/addons/postprocessing/Pass.js'

/** 0: as the models were made. 1 and 2: the first tries. 3: bold, like Hearthstone. 4: grey clay, only the shape. */
export const look = { value: 0 }

/** Where the sun and the light from behind come from. The lights of the scene use them too. */
export const SUN = new T.Vector3(-5, 8, 4)
export const BACK = new T.Vector3(3, 3, -6)

/**
 * What each mesh is made of, by its name.
 * metal, skin, leather: how much it behaves like them. stroke: how strong the brush is.
 * grain: how fine the strokes are. wash: large pools of light and shade, for the ground.
 */
const MATTERS = {
  metal: { metal: 1, stroke: 0.3, rim: 0x8088a8 },
  skin: { skin: 1, stroke: 0.1, rim: 0x6a3a34 },
  hair: { stroke: 0.35, rim: 0x7a4426 },
  cloth: { stroke: 0.34, rim: 0x4a4468 },
  leather: { leather: 1, stroke: 0.38 },
  body: { skin: 0.3, stroke: 0.4, grain: 0.5 },
  head: { skin: 0.3, stroke: 0.3, grain: 0.7 },
  plates: { metal: 0.12, stroke: 0.4, grain: 0.5 },
  cracks: { stroke: 0.3 },
  horns: { metal: 0.15, stroke: 0.35, grain: 0.6 },
  teeth: { metal: 0.2, stroke: 0.15 },
  'ember-shell': { leather: 0.4, stroke: 0.45, grain: 0.6 },
  'maple-wood': { leather: 0.6, stroke: 0.5, grain: 0.35 },
  'maple-leaves': { stroke: 0.3, grain: 0.3, rim: 0x6a2c20 },
  rocks: { stroke: 0.55, grain: 0.3 },
  tufts: { stroke: 0.3, grain: 0.4 },
  sand: { stroke: 0.22, grain: 0.12, wash: 1 },
  slabs: { stroke: 0.35, grain: 0.2, wash: 0.5 },
  road: { metal: 0.12, stroke: 0.3, grain: 0.2, wash: 0.5 },
}

const COMMON = `
  varying vec3 vPaintAt;
  uniform int paintLook;
  uniform vec3 paintMatter;
  uniform vec3 paintRim;
  uniform vec3 paintBrush;
  uniform vec3 paintSun;
  uniform vec3 paintBack;
  float paintDab(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
  float paintNoise(vec3 p) {
    vec3 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    vec2 e = vec2(0.0, 1.0);
    return mix(
      mix(mix(paintDab(i), paintDab(i + e.yxx), f.x), mix(paintDab(i + e.xyx), paintDab(i + e.yyx), f.x), f.y),
      mix(mix(paintDab(i + e.xxy), paintDab(i + e.yxy), f.x), mix(paintDab(i + e.xyy), paintDab(i + e.yyy), f.x), f.y), f.z);
  }`

const LIGHT = `
  if (paintLook > 0) {
    float metal = paintMatter.x, skin = paintMatter.y, leather = paintMatter.z;
    float stroke = paintBrush.x, grain = paintBrush.y;
    vec3 seen = normalize(vViewPosition);
    vec3 sun = mat3(viewMatrix) * paintSun;
    float sunlit = getShadowMask();
    float graze = pow(1.0 - saturate(dot(normal, seen)), 3.2);

    // Broad, slanted strokes that stay on the thing as it turns.
    vec3 slant = vec3(vPaintAt.x + vPaintAt.y * 0.45, vPaintAt.y - vPaintAt.x * 0.3, vPaintAt.z + vPaintAt.y * 0.3) * grain;
    float fine = paintNoise(slant * vec3(150.0, 38.0, 150.0)) * 0.6 + paintNoise(slant * vec3(330.0, 90.0, 330.0)) * 0.4 - 0.5;
    float dry = paintNoise(slant * vec3(32.0, 12.0, 36.0)) - 0.5;
    float tooth = dry * 0.8 + fine * 0.2;
    float plane = dot(normal, sun) + tooth * stroke;

    if (paintLook == 4) {
      float wrap = saturate(dot(normal, sun) * 0.6 + 0.4);
      float from = saturate(dot(normal, mat3(viewMatrix) * paintBack));
      vec3 clay = vec3(0.09, 0.1, 0.115) + vec3(0.5, 0.49, 0.47) * wrap * wrap * mix(0.45, 1.0, sunlit);
      clay += 0.2 * saturate(dot(normal, seen)) + 0.12 * from + graze * vec3(0.1, 0.11, 0.13);
      clay += 0.1 * pow(saturate(dot(normal, normalize(sun + seen))), 24.0) * sunlit;
      outgoingLight = clay * clay * 1.25 + clay * 0.12;
    } else if (paintLook < 3) {
      float lit = (smoothstep(-0.25, 0.16, plane) * 0.55 + smoothstep(0.44, 0.72, plane) * 0.45) * (0.25 + 0.75 * sunlit);
      vec3 shade = mix(vec3(0.64, 0.62, 0.86), vec3(0.87, 0.64, 0.65), skin);
      vec3 base = mix(outgoingLight, diffuseColor.rgb, 0.24) * mix(shade, vec3(1.13, 1.02, 0.92), lit);
      base *= 1.0 + tooth * stroke * (1.25 + leather);
      float gleam = smoothstep(0.78, 0.97, dot(normal, normalize(sun + seen)) + 0.12 * tooth);
      base += metal * (gleam * vec3(0.26, 0.26, 0.33) + graze * lit * vec3(0.32, 0.19, 0.09));
      outgoingLight = base / (1.0 + 0.24 * base);
      if (paintLook == 2) {
        float soft = 0.08 + skin * 0.24;
        float side = smoothstep(-soft, soft, plane + 0.14) * sunlit;
        vec3 ink = diffuseColor.rgb * mix(vec3(0.54, 0.55, 0.81), vec3(1.19, 1.04, 0.93), side);
        ink *= 1.0 + stroke * (dry + 0.35 * fine);
        ink += skin * vec3(0.09, 0.023, 0.012) * (1.0 - abs(plane));
        float sky = dot(reflect(-seen, normal), viewMatrix[1].xyz) + tooth * 0.16;
        float band = 1.0 - smoothstep(0.06, 0.23, abs(sky - 0.38));
        ink += metal * (vec3(0.11, 0.14, 0.21) * band + vec3(0.65, 0.45, 0.26) * smoothstep(0.68, 0.95, gleam) + paintRim * graze);
        ink += leather * vec3(0.09, 0.045, 0.02) * graze * side;
        outgoingLight = mix(outgoingLight, ink + totalEmissiveRadiance, 0.55);
      }
    } else {
      vec3 up = inverseTransformDirection(normal, viewMatrix);
      vec3 pigment = diffuseColor.rgb;
      // Fuller colours where they are grey, calmer ones where they shout already.
      float most = max(pigment.r, max(pigment.g, pigment.b)), least = min(pigment.r, min(pigment.g, pigment.b));
      float vivid = (most - least) / max(most, 1e-4);
      pigment = max(mix(vec3(dot(pigment, vec3(0.3, 0.55, 0.15))), pigment, mix(1.4, 0.97, smoothstep(0.4, 1.0, vivid))), 0.0);
      pigment *= 1.0 + tooth * stroke * 1.3;

      // Three tones with a ragged border, not a gradient.
      float soft = 0.07 + skin * 0.2;
      float open = smoothstep(0.15, 0.85, sunlit + tooth * 0.4);
      float halfway = smoothstep(-soft, soft, plane + 0.05) * open;
      float full = smoothstep(0.5 - soft, 0.5 + soft, plane) * open;
      vec3 dark = mix(vec3(0.4, 0.32, 0.62), vec3(0.62, 0.36, 0.42), skin);
      vec3 tone = mix(mix(dark, vec3(0.95, 0.79, 0.74), halfway), mix(vec3(1.46, 1.24, 0.95), vec3(1.2, 1.02, 0.86), skin), full);
      // What the sand gives back from below, and the sky from above.
      tone += (1.0 - halfway) * (max(-up.y, 0.0) * vec3(0.42, 0.17, 0.04) + max(up.y, 0.0) * vec3(0.03, 0.06, 0.16));
      // On the ground the light lies in pools.
      float pool = paintNoise(vPaintAt * 0.32 + 7.0) * 0.7 + paintNoise(vPaintAt * 0.9 + 3.0) * 0.3 + tooth * 0.12;
      tone *= mix(vec3(1.0), mix(vec3(0.72, 0.62, 0.84), vec3(1.26, 1.2, 1.08), smoothstep(0.3, 0.54, pool)), paintBrush.z);
      vec3 ink = pigment * tone;

      // Metal as it is painted: bright sky, a dark horizon, warm earth under it.
      float sky = dot(reflect(-seen, normal), viewMatrix[1].xyz) + tooth * 0.22;
      vec3 above = mix(vec3(0.5, 0.56, 0.8), vec3(1.85, 1.65, 1.42), smoothstep(0.05, 0.8, sky));
      vec3 below = mix(vec3(0.95, 0.6, 0.38), vec3(0.3, 0.25, 0.4), smoothstep(-0.8, -0.05, sky));
      ink = mix(ink, pigment * mix(below, above, smoothstep(-0.05, 0.05, sky)) * (0.62 + 0.38 * halfway), metal * 0.75);
      float glint = smoothstep(0.93, 0.965, dot(normal, normalize(sun + seen)) + tooth * 0.05);
      ink += metal * glint * open * vec3(0.75, 0.62, 0.42);
      ink += skin * pigment * vec3(0.5, 0.12, 0.05) * (1.0 - smoothstep(0.0, 0.45, abs(plane + 0.02)));

      // A border of fire on the side of the light behind, a violet one on the other.
      float border = smoothstep(0.5, 0.72, 1.0 - saturate(dot(normal, seen)) + tooth * 0.15);
      float behind = smoothstep(0.0, 0.5, dot(normal, mat3(viewMatrix) * paintBack));
      ink += border * (0.12 + pigment) * mix(vec3(0.12, 0.1, 0.3), vec3(1.0, 0.52, 0.2), behind) * 0.7;
      outgoingLight = ink + totalEmissiveRadiance;
    }
  }
  #include <opaque_fragment>`

/** Adds the look to a lit material, after what the material already does by itself. */
export function paint(material, { metal = 0, skin = 0, leather = 0, stroke = 0.3, grain = 1, wash = 0, rim = 0x57402f } = {}) {
  if (material.userData.isPainted) return
  material.userData.isPainted = true
  const [own, key] = [material.onBeforeCompile, material.customProgramCacheKey()]
  material.onBeforeCompile = (shader, renderer) => {
    own.call(material, shader, renderer)
    Object.assign(shader.uniforms, {
      paintLook: look,
      paintMatter: { value: new T.Vector3(metal, skin, leather) },
      paintBrush: { value: new T.Vector3(stroke, grain, wash) },
      paintRim: { value: new T.Color(rim) },
      paintSun: { value: SUN.clone().normalize() },
      paintBack: { value: BACK.clone().normalize() },
    })
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vPaintAt;')
      .replace('#include <project_vertex>', `#include <project_vertex>
        vPaintAt = transformed;
        #ifdef USE_INSTANCING
          vPaintAt = (instanceMatrix * vec4(transformed, 1.0)).xyz;
        #endif`)
    shader.fragmentShader = shader.fragmentShader
      .replace('#include <common>', `#include <common>${COMMON}`)
      .replace('void main() {', '#include <shadowmask_pars_fragment>\nvoid main() {')
      .replace('#include <opaque_fragment>', LIGHT)
  }
  material.customProgramCacheKey = () => `${key}+painted`
  material.needsUpdate = true
}

/** Paints all that is lit in a group; what glows by itself stays as it is. */
export function paintAll(root) {
  root.traverse(({ isMesh, name, material }) => {
    if (!isMesh || !(material.isMeshStandardMaterial || material.isMeshLambertMaterial)) return
    paint(material, MATTERS[name])
  })
}

// ---------------------------------------------------------------- the finished picture

const vertexShader = 'varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }'

/** Which way the shapes run in each point of the picture. */
const FLOW = `
  varying vec2 vUv;
  uniform sampler2D picture;
  uniform vec2 dot_;
  vec3 at(float x, float y) { return sqrt(clamp(texture2D(picture, vUv + vec2(x, y) * dot_).rgb, 0.0, 1.0)); }
  void main() {
    vec3 a = at(-1., -1.), b = at(0., -1.), c = at(1., -1.), d = at(-1., 0.), e = at(1., 0.), f = at(-1., 1.), g = at(0., 1.), h = at(1., 1.);
    vec3 u = (c + 2. * e + h - a - 2. * d - f) / 4.;
    vec3 v = (f + 2. * g + h - a - 2. * b - c) / 4.;
    gl_FragColor = vec4(dot(u, u), dot(v, v), dot(u, v), 1.0);
  }`

/**
 * An anisotropic Kuwahara filter: every point takes the colour of the calmest of the
 * eight slices around it, stretched along the shapes. Borders stay sharp, noise goes.
 */
const STROKES = `
  varying vec2 vUv;
  uniform sampler2D picture;
  uniform sampler2D flow;
  uniform sampler2D shape;
  uniform sampler2D depth;
  uniform vec2 dot_;
  uniform float radius;
  uniform float scale;
  uniform float span;
  uniform bool clay;
  #include <common>

  vec3 way(vec2 at) { return texture2D(shape, at).xyz * 2.0 - 1.0; }
  float deep(vec2 at) { return texture2D(depth, at).x * span; }

  vec3 strokes() {
    vec3 g = vec3(0.0);
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++)
      g += texture2D(flow, vUv + vec2(i, j) * 2.4 * dot_).xyz * exp(-float(i * i + j * j) * 0.6);
    float root = sqrt(max((g.x - g.y) * (g.x - g.y) + 4.0 * g.z * g.z, 0.0));
    float most = 0.5 * (g.x + g.y + root), least = 0.5 * (g.x + g.y - root);
    vec2 along = vec2(most - g.x, -g.z);
    along = dot(along, along) > 1e-10 ? normalize(along) : vec2(0.0, 1.0);
    float pull = most + least > 1e-6 ? (most - least) / (most + least) : 0.0;
    float a = radius * (1.0 + pull), b = radius / (1.0 + pull);
    mat2 turn = mat2(along.x / a, -along.y / b, along.y / a, along.x / b);

    // The eight slices are the columns of two matrices for each colour: arrays are slow to index.
    vec4 wa = vec4(0.0), wb = vec4(0.0);
    mat3x4 ma = mat3x4(0.0), mb = mat3x4(0.0), sa = mat3x4(0.0), sb = mat3x4(0.0);
    // As many samples on a dense screen as on any other: they only are farther apart.
    int far = int(ceil(radius / scale * 1.5));
    for (int j = -far; j <= far; j++) for (int i = -far; i <= far; i++) {
      vec2 step_ = vec2(i, j) * scale;
      vec2 p = turn * step_;
      float r = dot(p, p);
      if (r > 1.0) continue;
      vec3 c = sqrt(clamp(texture2D(picture, vUv + step_ * dot_).rgb, 0.0, 4.0));
      vec4 qa = vec4(0.125), qb = vec4(0.125);
      if (r > 1e-6) {
        vec2 n = p / sqrt(r), t = vec2(n.x - n.y, n.x + n.y) * 0.70710678;
        vec4 near = vec4(n.x, t.y, n.y, -t.x);
        qa = max(near, 0.0);
        qb = max(-near, 0.0);
        qa *= qa * qa;
        qb *= qb * qb;
        float fade = exp(-2.0 * r);
        qa *= qa * fade;
        qb *= qb * fade;
      }
      wa += qa;
      wb += qb;
      ma += outerProduct(qa, c);
      mb += outerProduct(qb, c);
      sa += outerProduct(qa, c * c);
      sb += outerProduct(qb, c * c);
    }
    vec4 spreadA = vec4(0.0), spreadB = vec4(0.0);
    for (int k = 0; k < 3; k++) {
      ma[k] /= wa;
      mb[k] /= wb;
      spreadA += abs(sa[k] / wa - ma[k] * ma[k]);
      spreadB += abs(sb[k] / wb - mb[k] * mb[k]);
    }
    vec4 calmA = 1.0 / (1.0 + pow(1200.0 * spreadA, vec4(3.0)));
    vec4 calmB = 1.0 / (1.0 + pow(1200.0 * spreadB, vec4(3.0)));
    vec4 sum = vec4(calmA * ma + calmB * mb, dot(calmA + calmB, vec4(1.0)));
    vec3 c = sum.w > 1e-6 ? sum.rgb / sum.w : sqrt(texture2D(picture, vUv).rgb);
    return c * c;
  }

  void main() {
    vec3 color = texture2D(picture, vUv).rgb;
    if (!clay) color = mix(color, strokes(), 0.85);

    // Light on what sticks out, shade in what goes in: the bevels of a painted sculpture.
    vec2 w = dot_ * 1.1 * scale;
    vec2 x = vec2(w.x, 0.0), y = vec2(0.0, w.y);
    float here = deep(vUv);
    float jump = max(max(abs(deep(vUv + x) - here), abs(deep(vUv - x) - here)), max(abs(deep(vUv + y) - here), abs(deep(vUv - y) - here)));
    float bend = way(vUv + x).x - way(vUv - x).x + way(vUv + y).y - way(vUv - y).y;
    bend *= 1.0 - smoothstep(0.08, 0.25, jump);
    float ridge = smoothstep(0.12, 0.9, bend), crack = smoothstep(0.12, 1.0, -bend);
    color += ridge * (clay ? color * 0.35 : color * vec3(0.75, 0.62, 0.45) + vec3(0.035, 0.024, 0.012));
    color *= mix(vec3(1.0), clay ? vec3(0.28) : vec3(0.45, 0.36, 0.5), crack);

    // Whoever stands in front of something leaves a soft dark border on it.
    float cover = 0.0;
    for (int k = 0; k < 12; k++) {
      float a = float(k) * PI / 6.0;
      float reach = k % 2 == 0 ? 3.2 : 1.7;
      cover += smoothstep(0.12, 0.5, here - deep(vUv + vec2(cos(a), sin(a)) * reach * scale * dot_)) / 12.0;
    }
    color *= mix(vec3(1.0), clay ? vec3(0.4) : vec3(0.34, 0.26, 0.44), min(cover * 1.5, 1.0));
    if (clay) {
      gl_FragColor = vec4(color, 1.0);
      return;
    }

    // The eye goes to the middle: warm there, violet and darker at the borders.
    vec2 off = (vUv - 0.5) * vec2(1.05, 1.15);
    color *= mix(vec3(1.05, 1.02, 0.98), vec3(0.5, 0.41, 0.62), smoothstep(0.12, 0.66, dot(off, off) * 1.6));
    // Bright colours bend instead of burning out, and a bright red goes to coral.
    color += max(color.r - 0.45, 0.0) * vec3(0.0, 0.1, 0.035);
    color = mix(color, 1.0 - exp(-(color - 0.6) / 0.4) * 0.4, step(0.6, color));
    gl_FragColor = vec4(color, 1.0);
  }`

const COPY = `
  varying vec2 vUv;
  uniform sampler2D picture;
  void main() {
    gl_FragColor = texture2D(picture, vUv);
    #include <colorspace_fragment>
  }`

const FLAMES = 4

/** Draws the scene as a painted picture. */
export class Painting {
  constructor(renderer) {
    this.renderer = renderer
    this.color = new T.WebGLRenderTarget(1, 1, { type: T.HalfFloatType, samples: 4 })
    this.shape = new T.WebGLRenderTarget(1, 1, { depthTexture: new T.DepthTexture(1, 1, T.FloatType) })
    this.flow = new T.WebGLRenderTarget(1, 1, { type: T.HalfFloatType, depthBuffer: false })
    // The strokes work on a picture of their own size, which can be smaller than the page.
    this.done = new T.WebGLRenderTarget(1, 1, { type: T.HalfFloatType, depthBuffer: false })
    this.normals = new T.MeshNormalMaterial({ side: T.DoubleSide })
    this.dot = { value: new T.Vector2() }
    const picture = { value: this.color.texture }
    this.first = new FullScreenQuad(new T.ShaderMaterial({ vertexShader, fragmentShader: FLOW, uniforms: { picture, dot_: this.dot } }))
    this.last = new FullScreenQuad(new T.ShaderMaterial({
      vertexShader,
      fragmentShader: STROKES,
      uniforms: {
        picture,
        flow: { value: this.flow.texture },
        shape: { value: this.shape.texture },
        depth: { value: this.shape.depthTexture },
        dot_: this.dot,
        radius: { value: 3 },
        scale: { value: 1 },
        span: { value: 1 },
        clay: { value: false },
      },
    }))
    this.copy = new FullScreenQuad(new T.ShaderMaterial({
      vertexShader, fragmentShader: COPY, uniforms: { picture: { value: this.done.texture } }, depthTest: false, depthWrite: false,
    }))
  }

  setSize(width, height, ratio) {
    const [w, h] = [Math.floor(width * ratio), Math.floor(height * ratio)]
    for (const target of [this.color, this.shape, this.done]) target.setSize(w, h)
    this.flow.setSize(Math.ceil(w / 2), Math.ceil(h / 2))
    this.dot.value.set(1 / w, 1 / h)
    const { radius, scale } = this.last.material.uniforms
    radius.value = 2.2 * ratio
    scale.value = ratio
  }

  /** An orthographic camera is expected: its depth is a distance already. */
  render(scene, camera) {
    const { renderer } = this
    this.last.material.uniforms.span.value = camera.far - camera.near
    this.last.material.uniforms.clay.value = look.value === 4

    // What glows is light, not a shape with bevels.
    const lights = []
    scene.traverseVisible((part) => {
      if (part.isSprite || (part.isMesh && !part.material.userData.isPainted)) lights.push(part)
    })
    const { background } = scene
    for (const part of lights) part.visible = false
    scene.background = null
    scene.overrideMaterial = this.normals
    renderer.setRenderTarget(this.shape)
    renderer.clear()
    renderer.render(scene, camera)
    scene.overrideMaterial = null
    scene.background = background
    for (const part of lights) part.visible = true

    // Flames are added to a picture that is not yet as bright as the eye sees it: alone they would vanish.
    const flames = lights.filter(({ material }) => material.blending === T.AdditiveBlending)
      .map(({ material }) => material.color ?? material.uniforms.tint.value)
    for (const color of flames) color.multiplyScalar(FLAMES)
    renderer.setRenderTarget(this.color)
    renderer.render(scene, camera)
    for (const color of flames) color.multiplyScalar(1 / FLAMES)
    renderer.setRenderTarget(this.flow)
    this.first.render(renderer)
    renderer.setRenderTarget(this.done)
    this.last.render(renderer)
    renderer.setRenderTarget(null)
    this.copy.render(renderer)
  }
}
