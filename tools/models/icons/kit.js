/**
 * The matters and the shapes of the icons: plates cut from a drawing, turned things, tubes,
 * stones, and what is sculpted with a distance field as the models of the game.
 */
import * as THREE from 'three'
import { ConvexGeometry } from 'three/addons/geometries/ConvexGeometry.js'
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'
import { clone } from 'three/addons/utils/SkeletonUtils.js'
import { Statue, dice, noise as grainAt, smooth, uniform, way } from '../sculpt.js'
import { EYE, NOISE } from './easel.js'

export { dice, smooth }
export const clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v))
export const lerp = (a, b, t) => a + (b - a) * t
export const RAD = Math.PI / 180

// ---------------------------------------------------------------- matters

const VERTEX = `
  in vec4 paint;
  out vec4 vPaint;
  out vec3 vRest, vNormalW, vSpot;
  #include <common>
  #include <skinning_pars_vertex>
  void main() {
    #include <beginnormal_vertex>
    #include <skinbase_vertex>
    #include <skinnormal_vertex>
    #include <begin_vertex>
    #include <skinning_vertex>
    vPaint = paint;
    vRest = position;
    vNormalW = mat3(modelMatrix) * objectNormal;
    vec4 spot = modelMatrix * vec4(transformed, 1.0);
    vSpot = spot.xyz;
    gl_Position = projectionMatrix * viewMatrix * spot;
  }`

const FRAGMENT = `
  in vec4 vPaint;
  in vec3 vRest, vNormalW, vSpot;
  layout(location = 0) out vec4 outPaint;
  layout(location = 1) out vec4 outPlace;
  layout(location = 2) out vec4 outMatter;
  uniform vec3 base, dark, light;
  uniform vec4 matter;
  uniform vec4 grain;
  uniform float isFlat, painted;
  uniform vec3 plate, spark, team;
  ${NOISE}
  void main() {
    vec3 n = isFlat > 0.5 ? normalize(cross(dFdx(vSpot), dFdy(vSpot))) : normalize(vNormalW);
    if (n.z < 0.0 && !gl_FrontFacing && isFlat < 0.5) n = -n;
    vec3 q = vRest * grain.x;
    float v = noise(q * vec3(1.0, grain.y, 1.0) + grain.z) * 0.62 + noise(q * vec3(2.9, 2.9 * grain.y, 2.9) + 7.0) * 0.38;
    vec3 color = v < 0.5 ? mix(dark, base, 0.45 + 0.55 * smoothstep(0.16, 0.5, v)) : mix(base, light, smoothstep(0.5, 0.92, v) * 0.55);
    vec4 kind = matter;
    if (painted > 0.5) {
      color *= vPaint.rgb;
      if (painted > 1.5) {
        // A model of the game: what each part is made of is in its alpha.
        float a = vPaint.a;
        color = vPaint.rgb * (0.8 + 0.4 * v);
        kind = vec4(0.0, 0.25, 0.0, 0.0);
        if (a < 0.55) { kind = vec4(0.0, 0.0, 1.7, 1.0); color = mix(vPaint.rgb, spark * (0.35 + dot(vPaint.rgb, vec3(0.4))), step(0.001, spark.r + spark.g + spark.b)); }
        else if (a < 0.65) color *= team;
        else if (a > 0.75 && a < 0.85) {
          kind = vec4(0.8, 0.7, 0.0, 0.0);
          color = plate.r + plate.g + plate.b > 0.001 ? plate * (0.25 + 1.35 * dot(vPaint.rgb, vec3(0.33))) : color * 1.35;
        }
      }
    }
    outPaint = vec4(color, 1.0);
    outPlace = vec4(n, vSpot.z);
    outMatter = kind;
  }`

const tone = (value) => new THREE.Color(value)

/**
 * A matter. `metal` and `gloss` from 0 to 1, `glow` is light of its own; `grain` is how small
 * its spots are and `long` how much they are drawn along y.
 */
export function matter(base, { dark, light, metal = 0, gloss = 0.25, glow = 0, grain = 6, long = 1, flat = false, painted = 0, plate = 0, spark = 0, team = 0x3a7ed6 } = {}) {
  const middle = tone(base)
  return new THREE.ShaderMaterial({
    glslVersion: THREE.GLSL3, vertexShader: VERTEX, fragmentShader: FRAGMENT, side: THREE.DoubleSide, blending: THREE.NoBlending,
    uniforms: {
      base: { value: middle },
      dark: { value: dark === undefined ? middle.clone().multiply(new THREE.Color(0.42, 0.36, 0.5)) : tone(dark) },
      light: { value: light === undefined ? middle.clone().multiplyScalar(1.7).lerp(new THREE.Color(1, 0.86, 0.66), 0.1) : tone(light) },
      matter: { value: new THREE.Vector4(metal, gloss, glow, glow ? 1 : 0) },
      grain: { value: new THREE.Vector4(grain, 1 / long, Math.abs(Math.sin(middle.r * 91 + middle.g * 37)) * 20, 0) },
      isFlat: { value: flat ? 1 : 0 }, painted: { value: painted },
      plate: { value: tone(plate) }, spark: { value: tone(spark) }, team: { value: tone(team) },
    },
  })
}

export const M = {
  iron: () => matter(0x7b7f8c, { dark: 0x3a3b48, light: 0xb9bdc9, metal: 0.75, gloss: 0.5, grain: 5 }),
  steel: () => matter(0xa9b4c8, { dark: 0x5b6480, light: 0xeaf1fb, metal: 0.85, gloss: 0.8, grain: 4 }),
  bright: () => matter(0xd3dcec, { dark: 0x8792b4, light: 0xffffff, metal: 0.85, gloss: 0.95, grain: 3 }),
  dark: () => matter(0x4a5068, { dark: 0x20222f, light: 0x8a94b4, metal: 0.75, gloss: 0.6, grain: 5 }),
  black: () => matter(0x3a3040, { dark: 0x17121c, light: 0x7a6678, metal: 0.7, gloss: 0.8, grain: 4 }),
  copper: () => matter(0xc8723c, { dark: 0x6b2f1b, light: 0xffb678, metal: 0.75, gloss: 0.55, grain: 6 }),
  bronze: () => matter(0xb8793a, { dark: 0x5c3018, light: 0xf5c275, metal: 0.75, gloss: 0.6, grain: 7 }),
  gold: () => matter(0xf0ac34, { dark: 0x9a5312, light: 0xffeb9c, metal: 0.8, gloss: 0.9, grain: 5 }),
  wood: () => matter(0x8a5230, { dark: 0x40211a, light: 0xc88a50, gloss: 0.2, grain: 14, long: 7 }),
  darkWood: () => matter(0x5a3428, { dark: 0x281517, light: 0x8a5a40, gloss: 0.2, grain: 14, long: 7 }),
  leather: () => matter(0x7a4428, { dark: 0x3a1c18, light: 0xb8784a, gloss: 0.35, grain: 9 }),
  darkLeather: () => matter(0x4a2c26, { dark: 0x201214, light: 0x7c5040, gloss: 0.35, grain: 9 }),
  bone: () => matter(0xe6d3ae, { dark: 0x94704f, light: 0xfff6de, gloss: 0.35, grain: 6 }),
  skin: () => matter(0xe09a70, { dark: 0xa85a48, light: 0xffcfa0, gloss: 0.3, grain: 4 }),
  stone: () => matter(0x8b8791, { dark: 0x4a4556, light: 0xc3bdbd, gloss: 0.1, grain: 5 }),
  sand: () => matter(0xc9b18c, { dark: 0x7e6252, light: 0xf0e0bd, gloss: 0.1, grain: 5 }),
  red: () => matter(0xc22a24, { dark: 0x5c0d18, light: 0xff6a3c, gloss: 0.2, grain: 6 }),
  blue: () => matter(0x2f6fd0, { dark: 0x142c70, light: 0x74b8ff, gloss: 0.2, grain: 6 }),
  green: () => matter(0x5c9a34, { dark: 0x24501f, light: 0xb0dc58, gloss: 0.2, grain: 6 }),
  white: () => matter(0xf0ece4, { dark: 0xa8a0b0, light: 0xffffff, gloss: 0.4, grain: 5 }),
  ink: () => matter(0x1c1620, { dark: 0x0c090f, light: 0x3c3040, gloss: 0.5 }),
  gem: (color) => matter(color, { gloss: 1, metal: 0.25, grain: 3, light: tone(color).lerp(new THREE.Color(1, 1, 1), 0.55) }),
  light: (color, glow = 1.6) => matter(color, { glow, gloss: 0, grain: 4, dark: tone(color).multiplyScalar(0.55), light: tone(color).lerp(new THREE.Color(1, 1, 0.9), 0.5) }),
}

// ---------------------------------------------------------------- putting together

const BLANK = new Map()
export function mesh(geometry, paint) {
  if (!geometry.getAttribute('paint')) {
    const count = geometry.getAttribute('position').count
    if (!BLANK.has(count)) BLANK.set(count, new Float32Array(count * 4).fill(1))
    geometry.setAttribute('paint', new THREE.BufferAttribute(BLANK.get(count), 4))
  }
  const made = new THREE.Mesh(geometry, typeof paint === 'function' ? paint() : paint)
  made.frustumCulled = false
  return made
}
export const group = (...parts) => new THREE.Group().add(...parts.flat(Infinity).filter(Boolean))
/** Moves, turns (degrees) and sizes something. It is put in a group, so that it can be done again. */
export function put(thing, { at = [0, 0, 0], turn = [0, 0, 0], size = 1 } = {}) {
  const held = group(thing)
  held.position.set(at[0], at[1], at[2] ?? 0)
  held.rotation.set(turn[0] * RAD, turn[1] * RAD, turn[2] * RAD, 'ZYX')
  if (Array.isArray(size)) held.scale.set(...size)
  else held.scale.setScalar(size)
  return held
}

// ---------------------------------------------------------------- shapes

/** A closed smooth line through some points. */
export function soft(points, n = 64) {
  const curve = new THREE.CatmullRomCurve3(points.map(([x, y]) => new THREE.Vector3(x, y, 0)), true, 'centripetal')
  return curve.getPoints(n).slice(0, -1).map((p) => [p.x, p.y])
}
/** The other half of an outline that is the same on both sides, from the top to the bottom. */
export const mirrored = (points) => [...points, ...[...points].reverse().filter(([x]) => Math.abs(x) > 1e-4).map(([x, y]) => [-x, y])]
export const circle = (r, n = 40, [x, y] = [0, 0], tall = 1) => Array.from({ length: n }, (_, i) => [x + Math.cos((i / n) * Math.PI * 2) * r, y + Math.sin((i / n) * Math.PI * 2) * r * tall])
export const starred = (points, out, inside, turn = 90) => Array.from({ length: points * 2 }, (_, i) => {
  const [r, a] = [i % 2 ? inside : out, turn * RAD + (i * Math.PI) / points]
  return [Math.cos(a) * r, Math.sin(a) * r]
})

/** How far a point is inside an outline: negative outside. */
export function depth(outline) {
  const n = outline.length
  return (x, y) => {
    let [best, isIn] = [Infinity, false]
    for (let i = 0, j = n - 1; i < n; j = i++) {
      const [ax, ay] = outline[j]
      const [bx, by] = outline[i]
      const [ex, ey, wx, wy] = [bx - ax, by - ay, x - ax, y - ay]
      const t = clamp((wx * ex + wy * ey) / (ex * ex + ey * ey || 1))
      best = Math.min(best, (wx - ex * t) ** 2 + (wy - ey * t) ** 2)
      if (ay > y !== by > y && x < ((bx - ax) * (y - ay)) / (by - ay) + ax) isIn = !isIn
    }
    return isIn ? Math.sqrt(best) : -Math.sqrt(best)
  }
}

/**
 * A solid with this outline, as high at each point as `high(d, x, y)` says: `d` is how far
 * the border is. Without it the border is cut slanted, `bevel` wide. Holes are outlines too.
 */
export function relief(outline, high, paint, { cells = 130, holes = [], back = 1, bend } = {}) {
  const inner = depth(outline)
  const cuts = holes.map(depth)
  const deep = (x, y) => cuts.reduce((d, cut) => Math.min(d, -cut(x, y)), inner(x, y))
  const [xs, ys] = [outline.map((p) => p[0]), outline.map((p) => p[1])]
  const [l, r, b, t] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)]
  const cell = Math.max(r - l, t - b) / cells
  const [nx, ny] = [Math.ceil((r - l) / cell) + 3, Math.ceil((t - b) / cell) + 3]
  const e = cell * 0.35
  const [points, d] = [[], []]
  for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) {
    let [x, y] = [l + (i - 1) * cell, b + (j - 1) * cell]
    let here = deep(x, y)
    // The points just outside go on the border.
    if (here < 0 && here > -cell * 1.45) {
      for (let k = 0; k < 2; k++) {
        const [gx, gy] = [deep(x + e, y) - deep(x - e, y), deep(x, y + e) - deep(x, y - e)]
        const long = Math.hypot(gx, gy) || 1
        x -= (gx / long) * here
        y -= (gy / long) * here
        here = deep(x, y)
      }
      here = 0
    }
    points.push([x, y])
    d.push(here)
  }
  const lift = (x, y) => high(Math.max(deep(x, y), 0), x, y)
  const [place, normal, index] = [[], [], []]
  for (const side of back ? [1, -back] : [1]) {
    const base = place.length / 3
    points.forEach(([x, y], i) => {
      const inPlay = d[i] >= 0
      const z = inPlay ? lift(x, y) : 0
      const f = inPlay ? Math.max(e, 0.002) : 1
      const [dx, dy] = inPlay ? [(lift(x + f, y) - lift(x - f, y)) / (2 * f), (lift(x, y + f) - lift(x, y - f)) / (2 * f)] : [0, 0]
      const bent = bend ? bend(x, y) : 0
      const [bx, by] = bend ? [(bend(x + 0.01, y) - bend(x - 0.01, y)) / 0.02, (bend(x, y + 0.01) - bend(x, y - 0.01)) / 0.02] : [0, 0]
      place.push(x, y, z * side + bent)
      normal.push(...new THREE.Vector3(-(dx * side + bx), -(dy * side + by), 1).normalize().multiplyScalar(Math.sign(side)).toArray())
    })
    for (let j = 0; j + 1 < ny; j++) for (let i = 0; i + 1 < nx; i++) {
      const [a, b_, c, f] = [j * nx + i, j * nx + i + 1, (j + 1) * nx + i, (j + 1) * nx + i + 1]
      for (const face of [[a, b_, f], [a, f, c]]) {
        if (face.some((k) => d[k] < 0) || face.every((k) => d[k] === 0)) continue
        index.push(...face.map((k) => base + k))
      }
    }
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(place, 3))
  geometry.setAttribute('normal', new THREE.Float32BufferAttribute(normal, 3))
  geometry.setIndex(index)
  return mesh(geometry, paint)
}
/** Height of a plate `thick`, with a slanted border `bevel` wide. */
export const slab = (thick, bevel = thick) => (d) => thick * clamp(d / bevel)
/** Height of a cushion: round at the border. */
export const pillow = (thick, wide) => (d) => thick * Math.sqrt(1 - (1 - clamp(d / wide)) ** 2)
/** A border of another matter on the same outline, `wide`, standing on it. */
export function frame(outline, wide, high, paint, options = {}) {
  const inner = depth(outline)
  return relief(outline, (d) => (d > wide ? -0.05 : high * Math.sqrt(1 - (Math.abs(d - wide / 2) / (wide / 2)) ** 2 * 0.9)), paint, { ...options, holes: [...(options.holes ?? []), shrunk(outline, wide * 0.98, inner)] })
}
/** An outline moved inside by `by`. */
export function shrunk(outline, by) {
  const n = outline.length
  let area = 0
  for (let i = 0; i < n; i++) {
    const [[ax, ay], [bx, by_]] = [outline[i], outline[(i + 1) % n]]
    area += ax * by_ - bx * ay
  }
  const side = Math.sign(area)
  return outline.map((p, i) => {
    const [a, b] = [outline[(i + n - 1) % n], outline[(i + 1) % n]]
    const one = [p[0] - a[0], p[1] - a[1]]
    const two = [b[0] - p[0], b[1] - p[1]]
    const [l1, l2] = [Math.hypot(...one) || 1, Math.hypot(...two) || 1]
    const [n1, n2] = [[(-one[1] / l1) * side, (one[0] / l1) * side], [(-two[1] / l2) * side, (two[0] / l2) * side]]
    const m = [n1[0] + n2[0], n1[1] + n2[1]]
    const k = by / Math.max(0.35, (m[0] * m[0] + m[1] * m[1]) / 2)
    return [p[0] + m[0] * k, p[1] + m[1] * k]
  })
}

/** Something turned on a lathe: `profile` is a list of [radius, y]. */
export function turned(profile, paint, { sides = 48, sharp = false } = {}) {
  const points = sharp ? profile : new THREE.SplineCurve(profile.map(([x, y]) => new THREE.Vector2(x, y))).getPoints(profile.length * 6).map((p) => [Math.max(p.x, 0), p.y])
  let geometry = new THREE.LatheGeometry(points.map(([x, y]) => new THREE.Vector2(x, y)), sides)
  if (sharp) { geometry = geometry.toNonIndexed(); geometry.computeVertexNormals() }
  return mesh(geometry, paint)
}

/** A tube through points: `wide(u)` its radius along it, `flat` how thin it is across. */
export function tube(points, wide, paint, { rings = 40, sides = 14, flat = 1, up = [0, 0, 1], ridge = 0 } = {}) {
  const line = way(points.map(([x, y, z = 0]) => [x, y, z]), rings)
  const radius = typeof wide === 'function' ? wide : () => wide
  const [place, index] = [[], []]
  for (const { u, p, t } of line) {
    const along = new THREE.Vector3(...t).normalize()
    const side = new THREE.Vector3(...up).cross(along).normalize()
    const high = along.clone().cross(side)
    const r = Math.max(radius(u), 1e-4)
    for (let j = 0; j < sides; j++) {
      const a = (j / sides) * Math.PI * 2
      const k = r * (1 + ridge * Math.cos(a * 5 + u * 30))
      place.push(...new THREE.Vector3(...p).addScaledVector(side, Math.cos(a) * k).addScaledVector(high, Math.sin(a) * k * flat).toArray())
    }
  }
  for (let i = 0; i < rings; i++) for (let j = 0; j < sides; j++) {
    const [a, b] = [i * sides + j, i * sides + ((j + 1) % sides)]
    index.push(a, b, b + sides, a, b + sides, a + sides)
  }
  for (const end of [0, rings]) for (let j = 1; j + 1 < sides; j++) index.push(end * sides, end * sides + j, end * sides + j + 1)
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(place, 3))
  geometry.setIndex(index)
  geometry.computeVertexNormals()
  return mesh(geometry, paint)
}
export const taper = (wide, end = 0.02, power = 0.8) => (u) => lerp(end, wide, (1 - u) ** power)

export const ball = (r, paint, [x, y, z] = [0, 0, 0], squash = [1, 1, 1]) => mesh(new THREE.SphereGeometry(r, 40, 28).scale(...squash).translate(x, y, z), paint)
export const hoop = (r, thick, paint, { flat = 1, from = 0, to = 360 } = {}) => mesh(new THREE.TorusGeometry(r, thick, 14, 72, (to - from) * RAD).rotateZ(from * RAD).scale(1, 1, flat), paint)
export const block = (w, h, d, paint, bevel = 0.03) => {
  const shape = new THREE.Shape([[-w / 2, -h / 2], [w / 2, -h / 2], [w / 2, h / 2], [-w / 2, h / 2]].map(([x, y]) => new THREE.Vector2(x * (1 - (2 * bevel) / w), y * (1 - (2 * bevel) / h))))
  return mesh(new THREE.ExtrudeGeometry(shape, { depth: d - bevel * 2, bevelSize: bevel, bevelThickness: bevel, bevelSegments: 2 }).translate(0, 0, -d / 2 + bevel), paint)
}

/** A stone with flat faces. */
export function rock(seed, paint, { size = [1, 1, 1], points = 26, rough = 0.25 } = {}) {
  const roll = dice(seed * 7919 + 13)
  const list = []
  for (let i = 0; i < points; i++) {
    const [z, a, r] = [roll(-1, 1), roll(0, Math.PI * 2), 1 - roll(0, rough)]
    const s = Math.sqrt(1 - z * z)
    list.push(new THREE.Vector3(Math.cos(a) * s * r * size[0], Math.sin(a) * s * r * size[1], z * r * size[2]))
  }
  return mesh(new ConvexGeometry(list), paint)
}
/** A crystal standing on y = 0. */
export function crystal(high, wide, paint, { sides = 6, seed = 1, shoulder = 0.7 } = {}) {
  const roll = dice(seed * 331 + 5)
  const list = []
  for (let i = 0; i < sides; i++) {
    const a = ((i + roll(-0.2, 0.2)) / sides) * Math.PI * 2
    for (const [y, r] of [[0, 0.72], [shoulder * roll(0.88, 1.08), 1]]) list.push(new THREE.Vector3(Math.cos(a) * wide * r, y * high, Math.sin(a) * wide * r))
  }
  list.push(new THREE.Vector3(roll(-0.2, 0.2) * wide, high, 0))
  return mesh(new ConvexGeometry(list), paint)
}
/** A cut gem that looks at us. */
export function gem(r, paint, { sides = 8, tall = 1, high = 0.55 } = {}) {
  const list = []
  for (let i = 0; i < sides; i++) {
    const a = ((i + 0.5) / sides) * Math.PI * 2
    list.push(new THREE.Vector3(Math.cos(a) * r, Math.sin(a) * r * tall, 0), new THREE.Vector3(Math.cos(a) * r * 0.6, Math.sin(a) * r * 0.6 * tall, r * high))
  }
  return mesh(new ConvexGeometry(list), paint)
}

/** Sculpts a distance field, see `sculpt.js`. `low` and `high` are the corners of the box around it. */
export function sculpted(field, low, high, step, paint, color) {
  const statue = new Statue()
  statue.sculpt('skin', field, uniform(low, high, step), color ?? (() => [1, 1, 1]))
  const { p, n, c, i } = statue.bags.skin
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(p, 3))
  geometry.setAttribute('normal', new THREE.Float32BufferAttribute(n, 3))
  if (color) {
    const four = new Float32Array((c.length / 3) * 4).fill(1)
    for (let k = 0; k < c.length / 3; k++) four.set(c.slice(k * 3, k * 3 + 3), k * 4)
    geometry.setAttribute('paint', new THREE.BufferAttribute(four, 4))
  }
  geometry.setIndex(i)
  const made = mesh(geometry, paint)
  if (color) made.material.uniforms.painted.value = 1
  return made
}
export const rough = (field, deep, scale, seed = 0) => (x, y, z) => field(x, y, z) + (grainAt(x * scale + seed, y * scale, z * scale) - 0.5) * deep

/** Moves and sizes what is in `scene` so that it fills the square up to `reach`. */
export function fit(scene, reach = 0.95) {
  const held = group([...scene.children])
  scene.add(held)
  // Twice: the nearer it comes, the larger it is seen.
  for (let round = 0; round < 3; round++) {
    scene.updateMatrixWorld(true)
    const [low, high, point] = [new THREE.Vector2(9, 9), new THREE.Vector2(-9, -9), new THREE.Vector3()]
    held.traverse((object) => {
      if (!object.isMesh) return
      const { index } = object.geometry
      const place = object.geometry.getAttribute('position')
      const count = index ? index.count : place.count
      for (let k = 0; k < count; k += count > 9000 ? 5 : 1) {
        object.getVertexPosition(index ? index.getX(k) : k, point).applyMatrix4(object.matrixWorld)
        const seen = new THREE.Vector2(point.x, point.y).multiplyScalar(EYE / (EYE - point.z))
        low.min(seen)
        high.max(seen)
      }
    })
    const scale = (reach * 2) / Math.max(high.x - low.x, high.y - low.y)
    held.scale.multiplyScalar(scale)
    held.position.multiplyScalar(scale)
    held.position.x -= ((low.x + high.x) / 2) * scale
    held.position.y -= ((low.y + high.y) / 2) * scale
  }
}

// ---------------------------------------------------------------- models of the game

const FULL = ['tank', 'fire', 'holy', 'arcane', 'sabre', 'rod', 'longbow']
const files = new Map()
const load = (name) => {
  if (!files.has(name)) files.set(name, new GLTFLoader().loadAsync(`${FULL.includes(name) ? './full' : '../../apps/client/assets/models'}/${name}.glb`))
  return files.get(name)
}
/** A model of the game, `size` tall, with its middle, or that of a bone, at zero. */
export async function model(name, { clip, at = 0, bone, up = 0, size = 1.6, turn = [0, 0, 0], plate = 0, spark = 0, team = 0x3a7ed6 } = {}) {
  const file = await load(name)
  const body = clone(file.scene)
  const found = clip && file.animations.find((other) => other.name === clip)
  if (clip && !found) console.log(`${name}: no ${clip} in ${file.animations.map((other) => other.name).join(' ')}`)
  if (found) {
    const mixer = new THREE.AnimationMixer(body)
    mixer.clipAction(found).play()
    mixer.setTime(at)
  }
  const paint = matter(0xffffff, { dark: 0xffffff, light: 0xffffff, painted: 2, plate, spark, team, grain: 9 })
  body.traverse((object) => {
    const color = object.geometry?.getAttribute('color')
    if (!color) return
    object.geometry.setAttribute('paint', color)
    object.material = paint
    object.frustumCulled = false
  })
  const held = new THREE.Group().add(body)
  held.rotation.set(turn[0] * RAD, turn[1] * RAD, turn[2] * RAD, 'ZYX')
  held.updateMatrixWorld(true)
  const box = new THREE.Box3()
  const point = new THREE.Vector3()
  body.traverse((object) => {
    if (!object.isMesh) return
    const place = object.geometry.getAttribute('position')
    for (let i = 0; i < place.count; i += 3) box.expandByPoint(object.getVertexPosition(i, point).applyMatrix4(object.matrixWorld))
  })
  const middle = box.getCenter(new THREE.Vector3())
  let tall = box.getSize(new THREE.Vector3()).y
  if (bone) {
    const joint = body.getObjectByName(bone)
    if (!joint) console.log(`${name}: no bone ${bone}`)
    else joint.getWorldPosition(middle)
    tall = 1
    middle.y += up
  }
  const scale = size / tall
  const out = new THREE.Group().add(held)
  held.position.copy(middle).multiplyScalar(-scale)
  held.scale.setScalar(scale)
  return out
}
