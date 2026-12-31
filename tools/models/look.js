/**
 * The look of the models in the pages of this folder: the same as `painted.wesl` and
 * `paint.wesl` of the game, that is «Dipinto 1» of `painted.js`. Whoever changes one of
 * them changes this too.
 */
import * as THREE from 'three'

const vertexShader = `
  attribute vec4 paint;
  varying vec4 vPaint;
  varying vec3 vNormalW;
  varying vec3 vPlace;
  varying vec3 vRest;
  #include <common>
  #include <skinning_pars_vertex>
  #include <shadowmap_pars_vertex>
  void main() {
    #include <beginnormal_vertex>
    #include <skinbase_vertex>
    #include <skinnormal_vertex>
    #include <begin_vertex>
    #include <skinning_vertex>
    vec3 transformedNormal = normalMatrix * objectNormal;
    vec4 worldPosition = modelMatrix * vec4(transformed, 1.0);
    #include <shadowmap_vertex>
    vPaint = paint;
    vNormalW = mat3(modelMatrix) * objectNormal;
    vPlace = worldPosition.xyz;
    vRest = position;
    gl_Position = projectionMatrix * viewMatrix * worldPosition;
  }`

const fragmentShader = `
  uniform vec3 team;
  uniform vec3 sunWay;
  uniform vec4 mist;
  uniform vec2 far;
  varying vec4 vPaint;
  varying vec3 vNormalW;
  varying vec3 vPlace;
  varying vec3 vRest;
  #include <common>
  #include <packing>
  #include <lights_pars_begin>
  #include <shadowmap_pars_fragment>
  #include <shadowmask_pars_fragment>

  const vec3 SKY = vec3(0.462, 0.398, 0.462);
  const vec3 EARTH = vec3(0.276, 0.141, 0.238);
  const vec3 SUN = vec3(0.748, 0.551, 0.316);
  const vec3 FIRE = vec3(0.637, 0.203, 0.052);
  const vec3 BACK = vec3(-0.289, 0.408, -0.866);
  const vec3 LIT = vec3(1.13, 1.02, 0.92);
  const vec3 SHADE = vec3(0.64, 0.62, 0.86);
  const vec3 BLUSH = vec3(0.87, 0.64, 0.65);

  float dab(vec3 cell) {
    vec3 p = fract(cell * 0.1031);
    p += dot(p, p.zyx + 31.32);
    return fract((p.x + p.y) * p.z);
  }

  float strokes(vec3 rest, float grain) {
    vec3 slant = vec3(rest.x + rest.y * 0.45, rest.y - rest.x * 0.3, rest.z + rest.y * 0.3);
    vec3 p = slant * vec3(32.0, 12.0, 36.0) * grain;
    vec3 wide = fwidth(p);
    vec3 i = floor(p), f = fract(p);
    vec3 t = f * f * (3.0 - 2.0 * f);
    vec2 e = vec2(0.0, 1.0);
    float low = mix(mix(dab(i), dab(i + e.yxx), t.x), mix(dab(i + e.xyx), dab(i + e.yyx), t.x), t.y);
    float high = mix(mix(dab(i + e.xxy), dab(i + e.yxy), t.x), mix(dab(i + e.xyy), dab(i + e.yyy), t.x), t.y);
    return (mix(low, high, t.z) - 0.5) * (1.0 - smoothstep(0.4, 1.1, max(wide.x, max(wide.y, wide.z))));
  }

  void main() {
    // metal, skin, leather, stroke
    vec4 matter = vec4(0.0, 0.0, 0.0, 0.34);
    float grain = 0.4;
    if (vPaint.a > 0.975) matter.z = 0.2;
    else if (vPaint.a > 0.925) { matter.yw = vec2(1.0, 0.1); grain = 0.6; }
    else if (vPaint.a > 0.85) { matter.w = 0.55; grain = 0.3; }
    else if (vPaint.a > 0.75) { matter.xw = vec2(1.0, 0.3); grain = 0.5; }
    else if (vPaint.a > 0.65) { matter.zw = vec2(0.6, 0.5); grain = 0.35; }
    float tooth = strokes(vRest, grain);

    vec3 color = vPaint.rgb;
    if (vPaint.a > 0.55) {
      if (vPaint.a < 0.65) color *= team;
      vec3 normal = normalize(vNormalW) * (gl_FrontFacing ? 1.0 : -1.0);
      float facing = dot(normal, sunWay);
      float plane = facing + tooth * matter.w;
      float sunlit = plane > -0.25 ? getShadowMask() : 0.0;
      vec3 light = mix(EARTH, SKY, normal.y * 0.5 + 0.5) + SUN * max(facing, 0.0) * sunlit + FIRE * max(dot(normal, BACK), 0.0);
      float lit = (smoothstep(-0.25, 0.16, plane) * 0.55 + smoothstep(0.44, 0.72, plane) * 0.45) * (0.25 + 0.75 * sunlit);
      vec3 base = color * mix(light, vec3(1.0), 0.24) * mix(mix(SHADE, BLUSH, matter.y), LIT, lit);
      base *= 1.0 + tooth * matter.w * (1.25 + matter.z);
      vec3 seen = isOrthographic ? vec3(viewMatrix[0].z, viewMatrix[1].z, viewMatrix[2].z) : normalize(cameraPosition - vPlace);
      float graze = pow(1.0 - saturate(dot(normal, seen)), 3.2);
      float gleam = smoothstep(0.78, 0.97, dot(normal, normalize(sunWay + seen)) + 0.12 * tooth);
      base += matter.x * (gleam * (0.05 + 0.75 * color) + graze * lit * (0.05 + 0.6 * color));
      color = base / (1.0 + 0.24 * base);
    }
    color = mix(color, mist.rgb, mist.a * smoothstep(far.x, far.y, -vPlace.z));
    gl_FragColor = vec4(color, 1.0);
    #include <colorspace_fragment>
  }`

/** As in `paint.rs`. */
const SIDES = { blue: 0x3a7ed6, red: 0xce3a2e }

/** The paint of a model. `sun` is where its light comes from; `mist` a colour, and how much of it hides what is behind. */
export function look({ side = 'blue', sun, mist = new THREE.Vector4() }) {
  return new THREE.ShaderMaterial({
    vertexShader,
    fragmentShader,
    lights: true,
    side: THREE.DoubleSide,
    uniforms: {
      ...THREE.UniformsUtils.clone(THREE.UniformsLib.lights),
      team: { value: new THREE.Color(SIDES[side]) },
      sunWay: { value: sun.clone().normalize() },
      mist: { value: mist },
      far: { value: new THREE.Vector2(6, 26) },
    },
  })
}

/** Paints all that a model has. */
export function dress(root, options) {
  root.traverse((object) => {
    const color = object.geometry?.getAttribute('color')
    if (!color || color.itemSize !== 4) return
    object.geometry.setAttribute('paint', color)
    object.material = look(options)
    object.castShadow = object.receiveShadow = true
    object.frustumCulled = false
  })
}
