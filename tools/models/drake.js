/**
 * The ivory and red drake of `docs/designs/reference.png`, in one still pose.
 *
 * The flesh is a distance field of bones and muscles melted together and turned into one
 * skin; the armour, the horns and the claws are meshes laid on that skin. Everything is
 * painted on the vertices: `color` is RGBA, where alpha is the kind of paint of `look.js`.
 *
 * It looks at +Z, stands on y = 0 and is 5 long.
 */
import * as THREE from 'three'

const LENGTH = 5
const V = (x, y, z) => new THREE.Vector3(x, y, z)
const { clamp, lerp, smoothstep } = THREE.MathUtils
/** `Math.hypot` is many times slower, and here it is called millions of times. */
const len = (x, y, z = 0) => Math.sqrt(x * x + y * y + z * z)

// ---------------------------------------------------------------- paint

const tint = (hex) => new THREE.Color(hex).toArray()
const IVORY = tint(0xd9c3a4)
const CREAM = tint(0xf4e0bf)
const BONE = tint(0xb79a86)
const MAUVE = tint(0x8a6468)
const HIDE = tint(0x6b434a)
const DUSK = tint(0x3a222e)
const RED = tint(0xb8302a)
const BLOOD = tint(0x6e1a22)
const CORAL = tint(0xe0633c)
const GUM = tint(0x7c2430)
const PITCH = tint(0x1c0f16)
const EMBER = tint(0xff8a24)
const FLAME = tint(0xffd873)

const mix = (a, b, t) => [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
const dim = (a, k) => [a[0] * k, a[1] * k, a[2] * k]
/** Colours one after the other: `[at, colour]`. */
const ramp = (stops, t) => {
  for (let i = 1; i < stops.length; i++) {
    const [from, a] = stops[i - 1]
    const [to, b] = stops[i]
    if (t <= to) return mix(a, b, smoothstep(t, from, to))
  }
  return stops.at(-1)[1]
}

const hash = (x, y, z) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(z, 2147483647 - 1640531526)
  h = Math.imul(h ^ (h >>> 13), 1274126177)
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296
}

const noise = (x, y, z) => {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  const ease = (t) => t * t * (3 - 2 * t)
  const [u, v, w] = [ease(x - i), ease(y - j), ease(z - k)]
  const row = (b, c) => lerp(hash(i, j + b, k + c), hash(i + 1, j + b, k + c), u)
  return lerp(lerp(row(0, 0), row(1, 0), v), lerp(row(0, 1), row(1, 1), v), w)
}

/** How far the nearest border between two scales is (0 on it), and which scale this is. */
const scales = (x, y, z) => {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)]
  let [near, next, id] = [9, 9, 0]
  for (let a = -1; a < 2; a++) {
    for (let b = -1; b < 2; b++) {
      for (let c = -1; c < 2; c++) {
        const [l, m, n] = [i + a, j + b, k + c]
        const one = hash(l, m, n)
        const d = len(l + 0.15 + 0.7 * one - x, m + 0.15 + 0.7 * hash(m, n, l) - y, n + 0.15 + 0.7 * hash(n, l, m) - z)
        if (d < near) [next, near, id] = [near, d, one]
        else if (d < next) next = d
      }
    }
  }
  return [next - near, id]
}

// ---------------------------------------------------------------- distance fields

const melt = (a, b, k) => {
  const h = Math.max(k - Math.abs(a - b), 0) / k
  return Math.min(a, b) - h * h * k * 0.25
}
const carve = (a, b, k) => -melt(-a, b, k)

/** A limb: a cone with round ends. */
const bone = (a, b, r1, r2) => {
  const [bx, by, bz] = [b.x - a.x, b.y - a.y, b.z - a.z]
  const l2 = bx * bx + by * by + bz * bz
  const rr = r1 - r2
  const a2 = l2 - rr * rr
  const il2 = 1 / l2
  return (x, y, z) => {
    const [px, py, pz] = [x - a.x, y - a.y, z - a.z]
    const t = px * bx + py * by + pz * bz
    const s = t - l2
    const x2 = (px * l2 - bx * t) ** 2 + (py * l2 - by * t) ** 2 + (pz * l2 - bz * t) ** 2
    const y2 = t * t * l2
    const z2 = s * s * l2
    const k = Math.sign(rr) * rr * rr * x2
    if (Math.sign(s) * a2 * z2 > k) return Math.sqrt(x2 + z2) * il2 - r2
    if (Math.sign(t) * a2 * y2 < k) return Math.sqrt(x2 + y2) * il2 - r1
    return (Math.sqrt(x2 * a2 * il2) + t * rr) * il2 - r1
  }
}

const egg = (c, rx, ry, rz, turn) => {
  const m = turn ? new THREE.Matrix4().makeRotationFromQuaternion(turn.clone().invert()).elements : null
  const least = Math.min(rx, ry, rz)
  return (x, y, z) => {
    let [px, py, pz] = [x - c.x, y - c.y, z - c.z]
    if (m) [px, py, pz] = [m[0] * px + m[4] * py + m[8] * pz, m[1] * px + m[5] * py + m[9] * pz, m[2] * px + m[6] * py + m[10] * pz]
    const k0 = len(px / rx, py / ry, pz / rz)
    const k1 = len(px / (rx * rx), py / (ry * ry), pz / (rz * rz))
    return k1 < 1e-5 ? -least : (k0 * (k0 - 1)) / k1
  }
}

/** A spindle that swells between two tendons. */
const muscle = (a, b, r, thin = 1) => {
  const way = b.clone().sub(a)
  const half = way.length() / 2
  const turn = new THREE.Quaternion().setFromUnitVectors(V(0, 0, 1), way.normalize())
  return egg(a.clone().lerp(b, 0.5), r * thin, r, half * 1.12, turn)
}

/** Parts melted one after the other: `[field, how much it melts]`. */
const flesh = (parts) => (x, y, z) => {
  let d = parts[0][0](x, y, z)
  for (let i = 1; i < parts.length; i++) d = melt(d, parts[i][0](x, y, z), parts[i][1])
  return d
}

/** The same, but far from its middle only the distance from there is measured. */
const bounded = (parts, c, r) => {
  const all = flesh(parts)
  return (x, y, z) => {
    const far = len(x - c.x, y - c.y, z - c.z) - r
    return far > 0.14 ? far : all(x, y, z)
  }
}

// ---------------------------------------------------------------- skeleton

/** From the neck to the tip of the tail, with the radius of the tail. */
const TAIL = [
  [V(0, 1.27, -0.82), 0.31],
  [V(0, 1.17, -1.28), 0.25],
  [V(0.03, 1.2, -1.7), 0.2],
  [V(0.1, 1.42, -2.06), 0.155],
  [V(0.16, 1.79, -2.28), 0.11],
  [V(0.17, 2.2, -2.36), 0.064],
  [V(0.1, 2.62, -2.26), 0.012],
]
const SPINE = new THREE.CatmullRomCurve3([
  V(0, 1.27, 1.56), V(0, 1.36, 1.15), V(0, 1.38, 0.65), V(0, 1.3, 0.12), V(0, 1.27, -0.4), ...TAIL.map(([p]) => p),
])
SPINE.arcLengthDivisions = 400

const NECK_CUT = 1.5
const HEAD = V(0, 1.27, 1.56)
/** How much bigger the head is than its own measures. */
const BIG = 1.16
const NOD = 0.27
const [NC, NS] = [Math.cos(NOD), Math.sin(NOD)]
const headOut = (p) => V(p.x * BIG, HEAD.y + (p.y * NC - p.z * NS) * BIG, HEAD.z + (p.y * NS + p.z * NC) * BIG)
const headIn = (x, y, z) => {
  const [v, w] = [(y - HEAD.y) / BIG, (z - HEAD.z) / BIG]
  return [x / BIG, v * NC + w * NS, w * NC - v * NS]
}

const GAPE = 0.23
const [GC, GS] = [Math.cos(GAPE), Math.sin(GAPE)]
const JAW = V(0, -0.13, 0.02)
const jawOut = (p) => V(p.x, JAW.y + p.y * GC - p.z * GS, JAW.z + p.y * GS + p.z * GC)
const jawIn = (x, y, z) => [x, (y - JAW.y) * GC + (z - JAW.z) * GS, (z - JAW.z) * GC - (y - JAW.y) * GS]

/** A leg is where its joints are; `out` is the side, `step` how far forward it is. */
const foreleg = (out, step) => ({
  out,
  fore: true,
  root: V(out * 0.4, 1.32, 0.72),
  knee: V(out * 0.7, 0.84, 0.56 + step * 0.45),
  ankle: V(out * 0.7, 0.34, 0.84 + step),
  palm: V(out * 0.72, 0.13, 0.94 + step),
  yaw: out * 0.2,
  toes: [[-0.62, 0.9], [-0.18, 1.08], [0.24, 1.05], [0.72, 0.88]],
  reach: 1.12,
})
const hindleg = (out, step) => ({
  out,
  fore: false,
  root: V(out * 0.3, 1.2, -0.62),
  knee: V(out * 0.6, 0.76, -0.24 + step * 0.7),
  ankle: V(out * 0.54, 0.4, -0.84 + step),
  palm: V(out * 0.58, 0.115, -0.62 + step),
  yaw: out * 0.24,
  toes: [[-0.5, 0.9], [0, 1.05], [0.5, 0.92]],
  reach: 1,
})
const LEGS = [foreleg(1, 0.26), foreleg(-1, -0.14), hindleg(1, -0.2), hindleg(-1, 0.16)]

const toeAt = (leg, [turn, long], along, y) => {
  const yaw = leg.yaw + turn * leg.out
  const far = along * long * leg.reach
  return V(leg.palm.x + Math.sin(yaw) * far, y, leg.palm.z + Math.cos(yaw) * far)
}

const legField = (leg) => {
  const { out, root, knee, ankle, palm, fore } = leg
  const at = (p, x, y, z) => V(p.x + out * x, p.y + y, p.z + z)
  const parts = fore
    ? [
        [bone(root, knee, 0.25, 0.17), 0.1],
        [muscle(at(root, 0.06, 0.14, 0.05), at(knee, 0.02, 0.16, 0.04), 0.25, 0.85), 0.05],
        [muscle(at(root, 0.03, 0.02, -0.26), at(knee, 0, 0.02, -0.07), 0.15), 0.05],
        [muscle(at(root, 0.02, -0.12, 0.2), at(knee, -0.03, 0.02, 0.1), 0.11), 0.05],
        [bone(knee, ankle, 0.168, 0.122), 0.06],
        [muscle(at(knee, 0.07, 0.07, 0.03), knee.clone().lerp(ankle, 0.78), 0.135), 0.04],
        [muscle(at(knee, -0.06, 0, 0.02), knee.clone().lerp(ankle, 0.85), 0.1), 0.04],
        [egg(at(knee, 0.02, 0.01, -0.12), 0.075, 0.09, 0.09), 0.06],
        [bone(ankle, palm, 0.128, 0.125), 0.05],
      ]
    : [
        [bone(root, knee, 0.27, 0.15), 0.1],
        [muscle(at(root, 0.12, 0.08, 0.1), at(knee, 0.02, 0.04, 0.03), 0.22, 0.75), 0.06],
        [muscle(at(root, 0.12, 0.02, -0.2), knee.clone().lerp(ankle, 0.35), 0.2, 0.75), 0.06],
        [egg(at(knee, 0.01, 0, 0.05), 0.11, 0.125, 0.1), 0.05],
        [bone(knee, ankle, 0.135, 0.078), 0.06],
        [muscle(at(knee, 0.02, -0.02, -0.12), knee.clone().lerp(ankle, 0.85), 0.12), 0.05],
        [egg(at(ankle, 0, 0.03, -0.05), 0.058, 0.07, 0.06), 0.05],
        [bone(ankle, palm, 0.08, 0.09), 0.05],
      ]
  parts.push([egg(V(palm.x, 0.12, palm.z + 0.02), 0.155 * leg.reach, 0.105, 0.17 * leg.reach), 0.06])
  for (const toe of leg.toes) {
    const [heel, knuckle, tip] = [toeAt(leg, toe, 0.04, 0.14), toeAt(leg, toe, 0.2, 0.15), toeAt(leg, toe, 0.33, 0.07)]
    parts.push([bone(heel, knuckle, 0.07, 0.064), 0.035], [bone(knuckle, tip, 0.064, 0.05), 0.015])
    parts.push([egg(toeAt(leg, toe, 0.27, 0.035), 0.055, 0.045, 0.06), 0.02])
  }
  // The inner toe, which stays off the ground.
  if (fore) parts.push([bone(at(palm, -0.09, 0.08, -0.03), at(palm, -0.2, 0.05, 0.05), 0.055, 0.04), 0.03])
  const all = bounded(parts, root.clone().lerp(palm, 0.5), root.distanceTo(palm) / 2 + 0.42)
  return all
}

const legFields = LEGS.map(legField)

const torso = flesh([
  [egg(V(0, 1.24, 0.36), 0.44, 0.47, 0.7), 0],
  [egg(V(0, 1.1, 0.84), 0.36, 0.37, 0.38), 0.16],
  [egg(V(0, 1.52, 0.6), 0.3, 0.25, 0.52), 0.18],
  [egg(V(0, 1.24, -0.26), 0.33, 0.35, 0.56), 0.16],
  [egg(V(0, 1.28, -0.68), 0.34, 0.33, 0.42), 0.14],
  [bone(V(0, 1.36, 0.95), V(0, 1.25, 1.6), 0.35, 0.235), 0.14],
  // The cords of the neck and the loose skin of the throat.
  [muscle(V(0.27, 1.2, 0.85), V(0.17, 1.26, 1.66), 0.115), 0.05],
  [muscle(V(-0.27, 1.2, 0.85), V(-0.17, 1.26, 1.66), 0.115), 0.05],
  [muscle(V(0, 0.82, 0.88), V(0, 1.02, 1.6), 0.09), 0.09],
  // The chest, in two halves.
  [egg(V(0.19, 0.98, 0.98), 0.19, 0.21, 0.17), 0.06],
  [egg(V(-0.19, 0.98, 0.98), 0.19, 0.21, 0.17), 0.06],
  // The shoulder blades.
  [egg(V(0.31, 1.47, 0.62), 0.14, 0.24, 0.25), 0.08],
  [egg(V(-0.31, 1.47, 0.62), 0.14, 0.24, 0.25), 0.08],
])
const tail = flesh(TAIL.slice(1).map(([p, r], i) => [bone(TAIL[i][0], p, TAIL[i][1], r), 0.07]))

/** Everything but the head. */
const body = (x, y, z) => {
  let d = z > -0.3 ? torso(x, y, z) : z < -1.5 ? tail(x, y, z) : melt(torso(x, y, z), tail(x, y, z), 0.12)
  // The ribs show where nothing covers them.
  const rib = smoothstep(z, -0.35, 0) * smoothstep(-z, -0.55, -0.2) * smoothstep(-y, -1.3, -1.1)
  if (rib > 0 && Math.abs(d) < 0.2) d -= rib * 0.012 * Math.sin((z + (1.2 - y) * 0.35) * 46)
  for (const leg of legFields) d = melt(d, leg(x, y, z), 0.12)
  return Math.max(d, -y)
}

/** A long box with round edges whose sides change along z. */
const trunk = (from, to, r, sides) => (x, y, z) => {
  const [wide, top, low] = sides(clamp((z - from) / (to - from), 0, 1))
  const qx = Math.abs(x) - wide + r
  const qy = Math.abs(y - (top + low) / 2) - (top - low) / 2 + r
  const qz = Math.abs(z - (from + to) / 2) - (to - from) / 2 + r
  return len(Math.max(qx, 0), Math.max(qy, 0), Math.max(qz, 0)) + Math.min(Math.max(qx, qy, qz), 0) - r
}
const muzzleWide = (t) => lerp(0.205, 0.105, t ** 0.8) + 0.018 * Math.sin(t * 9)
const muzzle = trunk(0.02, 0.86, 0.045, (t) => [muzzleWide(t), lerp(0.19, 0.055, t ** 0.75), -0.085 - 0.02 * Math.sin(t * 7)])
const jawWide = (t) => lerp(0.185, 0.075, t ** 0.9)
const jaw = trunk(-0.05, 0.75, 0.035, (t) => [jawWide(t), 0.012 * Math.sin(t * 8), lerp(-0.14, -0.085, t)])

const EYE = V(0.164, 0.078, 0.368)
/** The lids: an almond that frowns. */
const LIDS = [
  [V(0.163, 0.056, 0.455), V(0.2, 0.108, 0.375)],
  [V(0.2, 0.108, 0.375), V(0.2, 0.112, 0.29)],
  [V(0.163, 0.056, 0.455), V(0.196, 0.036, 0.38)],
  [V(0.196, 0.036, 0.38), V(0.2, 0.09, 0.285)],
].map(([a, b]) => bone(a, b, 0.012, 0.014))
const skullParts = [
  [egg(V(0, 0.03, 0.05), 0.265, 0.215, 0.33), 0.08],
  // Cheeks: where the jaw is closed from.
  [egg(V(0.19, -0.075, 0.06), 0.115, 0.17, 0.2), 0.05],
  // The brow and the bone under the eye.
  [bone(V(0.09, 0.115, 0.56), V(0.215, 0.165, 0.2), 0.022, 0.062), 0.06],
  [bone(V(0.15, 0.012, 0.5), V(0.25, 0.01, 0.16), 0.03, 0.055), 0.03],
  // The nose and the hooked tip of the mouth.
  [egg(V(0.045, 0.02, 0.8), 0.06, 0.05, 0.08), 0.03],
  [egg(V(0, -0.07, 0.83), 0.075, 0.075, 0.06), 0.03],
]
const skull = (x, y, z) => {
  const [lx, ly, lz] = headIn(x, y, z)
  const far = len(lx, ly + 0.05, lz - 0.35) - 0.75
  if (far > 0.15) return far * BIG
  const ax = Math.abs(lx)
  let d = muzzle(ax, ly, lz)
  for (const [part, k] of skullParts) d = melt(d, part(ax, ly, lz), k)
  d = melt(d, jaw(...jawIn(lx, ly, lz)), 0.022)
  const [jx, jy, jz] = jawIn(ax, ly, lz)
  d = melt(d, len(jx, (jy + 0.09) * 1.1, jz - 0.7) - 0.072, 0.03)
  d = carve(d, len(ax - 0.226, ly - 0.082, (lz - 0.375) * 0.7) - 0.046, 0.025)
  for (const lid of LIDS) d = melt(d, lid(ax, ly, lz), 0.02)
  d = carve(d, len((ax - 0.075) * 1.3, ly - 0.025, (lz - 0.862) * 0.8) - 0.022, 0.015)
  // The furrows of the snout.
  if (Math.abs(d) < 0.1 && ly > 0) d += 0.003 * smoothstep(lz, 0.45, 0.55) * smoothstep(-lz, -0.8, -0.72) * Math.sin(lz * 95 + ax * 25)
  return d * BIG
}
const whole = (x, y, z) => {
  const d = body(x, y, z)
  return z > 1 ? melt(d, skull(x, y, z), 0.09) : d
}

const slope = (field, x, y, z, e = 0.004) => {
  // Four corners of a cube are enough.
  const a = field(x + e, y - e, z - e)
  const b = field(x - e, y - e, z + e)
  const c = field(x - e, y + e, z - e)
  const d = field(x + e, y + e, z + e)
  const n = [a - b - c + d, c + d - a - b, b + d - a - c]
  const l = len(...n) || 1
  return [n[0] / l, n[1] / l, n[2] / l]
}

// ---------------------------------------------------------------- meshes

/** Gathers faces; vertices that are not shared make hard edges. */
class Sculpt {
  at = []
  paint = []
  faces = []

  point(p, color, kind = 1) {
    this.at.push(p.x, p.y, p.z)
    this.paint.push(...color, kind)
    return this.at.length / 3 - 1
  }

  /** A sheet of rows of points; `out` says, for a point, which way is outside. */
  sheet(rows, colors, out, { ring = false, kind = 1 } = {}) {
    const ids = rows.map((row, i) => row.map((p, j) => this.point(p, colors[i][j], kind)))
    const [wide, faces] = [rows[0].length, []]
    let side = 0
    const [a, b, n] = [V(), V(), V()]
    for (let i = 0; i + 1 < rows.length; i++) {
      for (let j = 0; j + (ring ? 0 : 1) < wide; j++) {
        const k = (j + 1) % wide
        faces.push([ids[i][j], ids[i][k], ids[i + 1][k]], [ids[i][j], ids[i + 1][k], ids[i + 1][j]])
        a.subVectors(rows[i + 1][k], rows[i][j])
        b.subVectors(rows[i + 1][j], rows[i][k])
        side -= n.crossVectors(a, b).dot(out(i, j))
      }
    }
    // The first triangle runs j then i: its normal is opposite to a x b.
    for (const [p, q, r] of faces) side > 0 ? this.faces.push(p, r, q) : this.faces.push(p, q, r)
  }

  mesh(name, material) {
    const geometry = new THREE.BufferGeometry()
    geometry.setAttribute('position', new THREE.Float32BufferAttribute(this.at, 3))
    geometry.setAttribute('color', new THREE.Float32BufferAttribute(this.paint, 4))
    geometry.setIndex(this.faces)
    geometry.computeVertexNormals()
    const mesh = new THREE.Mesh(geometry, material)
    mesh.name = name
    mesh.castShadow = mesh.receiveShadow = true
    return mesh
  }
}

/** The skin of a field inside a box: surface nets, measured only near the surface. */
const skin = (field, low, high, cell, color, relief) => {
  const BLOCK = 4
  const size = ['x', 'y', 'z'].map((k) => Math.ceil((high[k] - low[k]) / cell / BLOCK) * BLOCK)
  const [nx, ny, nz] = size
  const value = new Float32Array(nx * ny * nz)
  const index = (i, j, k) => i + nx * (j + ny * k)
  const reach = cell * BLOCK * 0.87 * 1.7
  for (let k = 0; k < nz; k += BLOCK) {
    for (let j = 0; j < ny; j += BLOCK) {
      for (let i = 0; i < nx; i += BLOCK) {
        const half = BLOCK / 2
        const middle = field(low.x + (i + half) * cell, low.y + (j + half) * cell, low.z + (k + half) * cell)
        const near = Math.abs(middle) < reach
        for (let c = k; c < k + BLOCK; c++) {
          for (let b = j; b < j + BLOCK; b++) {
            for (let a = i; a < i + BLOCK; a++) {
              value[index(a, b, c)] = near ? field(low.x + a * cell, low.y + b * cell, low.z + c * cell) : middle
            }
          }
        }
      }
    }
  }
  const sculpt = new Sculpt()
  const ids = new Int32Array(nx * ny * nz).fill(-1)
  const steps = [1, nx, nx * ny]
  const EDGES = []
  for (let a = 0; a < 8; a++) for (let bit = 0; bit < 3; bit++) if (!(a & (1 << bit))) EDGES.push([a, a | (1 << bit), bit])
  const shift = Array.from({ length: 8 }, (_, a) => (a & 1) * steps[0] + ((a >> 1) & 1) * steps[1] + ((a >> 2) & 1) * steps[2])
  const p = V()
  for (let k = 0; k < nz - 1; k++) {
    for (let j = 0; j < ny - 1; j++) {
      for (let i = 0; i < nx - 1; i++) {
        const here = index(i, j, k)
        let inside = 0
        for (let a = 0; a < 8; a++) if (value[here + shift[a]] < 0) inside++
        if (!inside || inside === 8) continue
        const sum = [0, 0, 0]
        let count = 0
        for (const [a, b, bit] of EDGES) {
          const [u, v] = [value[here + shift[a]], value[here + shift[b]]]
          if (u < 0 === v < 0) continue
          for (let axis = 0; axis < 3; axis++) sum[axis] += (a >> axis) & 1
          sum[bit] += u / (u - v)
          count++
        }
        p.set(low.x + (i + sum[0] / count) * cell, low.y + (j + sum[1] / count) * cell, low.z + (k + sum[2] / count) * cell)
        let n = slope(field, p.x, p.y, p.z)
        const off = clamp(field(p.x, p.y, p.z), -cell / 2, cell / 2)
        p.set(p.x - n[0] * off, p.y - n[1] * off, p.z - n[2] * off)
        n = slope(field, p.x, p.y, p.z)
        const paint = color(p, n)
        const lift = relief(p, n)
        p.set(p.x + n[0] * lift, Math.max(0, p.y + n[1] * lift), p.z + n[2] * lift)
        ids[here] = sculpt.point(p, paint)
      }
    }
  }
  for (let k = 1; k < nz - 1; k++) {
    for (let j = 1; j < ny - 1; j++) {
      for (let i = 1; i < nx - 1; i++) {
        const here = index(i, j, k)
        for (let axis = 0; axis < 3; axis++) {
          const [u, v] = [value[here], value[here + steps[axis]]]
          if (u < 0 === v < 0) continue
          const [s, t] = [steps[(axis + 1) % 3], steps[(axis + 2) % 3]]
          const quad = [ids[here - s - t], ids[here - t], ids[here], ids[here - s]]
          if (quad.includes(-1)) continue
          const [a, b, c, d] = u < 0 ? quad : quad.reverse()
          sculpt.faces.push(a, b, c, a, c, d)
        }
      }
    }
  }
  return sculpt
}

/** How open the place is: 1 in the open, 0 in the deepest fold. */
const open = (p, n) => {
  let shut = 0
  for (const [h, weight] of [[0.04, 5], [0.1, 2.6], [0.22, 1.1]]) {
    shut += Math.max(0, h - whole(p.x + n[0] * h, p.y + n[1] * h, p.z + n[2] * h)) * weight
  }
  return clamp(1 - shut, 0, 1)
}

const spots = SPINE.getSpacedPoints(80)
const alongSpine = (p) => {
  let [best, at] = [9, 0]
  spots.forEach((spot, i) => {
    const d = spot.distanceToSquared(p)
    if (d < best) [best, at] = [d, i / 80]
  })
  return at
}

const SCALE = 13
const bodyPaint = (p, n) => {
  const along = alongSpine(p)
  const isTail = smoothstep(-p.z, 0.85, 1.15) * smoothstep(p.y, 0.62, 0.85)
  const back = n[1] * 0.5 + 0.5
  const outer = smoothstep(n[0] * Math.sign(p.x), -0.35, 0.7)
  const patch = noise(p.x * 3.1 + 4, p.y * 3.1, p.z * 3.1)
  // The front is pale, the belly and the hind legs are in dusk.
  let color = mix(HIDE, MAUVE, clamp(back * 0.9 + patch * 0.35 - 0.1, 0, 1))
  const pale = smoothstep(p.z, -0.35, 0.5) * outer * smoothstep(p.y, 0.3, 0.62)
  color = mix(color, BONE, clamp(pale * 0.95 + (patch - 0.5) * 0.4, 0, 0.95))
  color = mix(color, IVORY, pale * smoothstep(back, 0.45, 0.9) * 0.75)
  color = mix(color, BONE, smoothstep(-p.z, -0.2, 0.4) * outer * smoothstep(back, 0.5, 0.95) * 0.5)
  color = mix(color, dim(HIDE, 0.72), smoothstep(-n[1], 0.25, 0.85) * smoothstep(p.y, 0.4, 0.7))
  if (isTail) {
    let flesh = mix(dim(BLOOD, 0.85), MAUVE, smoothstep(back, 0.2, 0.7))
    flesh = mix(flesh, RED, smoothstep(along, 0.62, 0.9) * 0.85)
    flesh = mix(flesh, CORAL, smoothstep(along, 0.9, 1) * 0.6)
    color = mix(color, flesh, isTail)
  }
  // Red hands, as if dipped in blood, with an uneven border.
  const dip = smoothstep(-p.y - (patch - 0.5) * 0.25, -0.44, -0.2) * (1 - isTail)
  color = mix(color, mix(BLOOD, RED, clamp(back + 0.1, 0, 1)), dip * 0.92)
  color = mix(color, CORAL, dip * smoothstep(n[1], 0.55, 1) * 0.4)
  const [border, id] = scales(p.x * SCALE, p.y * SCALE, p.z * SCALE)
  color = dim(color, (0.72 + 0.28 * smoothstep(border, 0.02, 0.24)) * (0.88 + 0.24 * id))
  color = dim(color, 0.86 + 0.28 * noise(p.x * 9, p.y * 3, p.z * 9))
  return mix(mix(color, DUSK, 0.82), color, open(p, n))
}
const bodyRelief = (p) => {
  const [border] = scales(p.x * SCALE, p.y * SCALE, p.z * SCALE)
  const quiet = smoothstep(p.y, 0.05, 0.3)
  return (smoothstep(border, 0, 0.3) - 0.6) * 0.0045 * quiet + (noise(p.x * 7, p.y * 22, p.z * 7) - 0.5) * 0.008 * quiet
}

const headPaint = (p, n) => {
  const [lx, ly, lz] = headIn(p.x, p.y, p.z)
  const ny = n[1] * NC + n[2] * NS
  const [jx, jy, jz] = jawIn(lx, ly, lz)
  const jawUp = n[1] * Math.cos(NOD + GAPE) + n[2] * Math.sin(NOD + GAPE)
  const ax = Math.abs(lx)
  const patch = noise(p.x * 6, p.y * 6, p.z * 6)
  const neck = smoothstep(-lz, -0.02, 0.14)
  let color = mix(mix(MAUVE, BONE, 0.55), IVORY, clamp(smoothstep(ny, -0.25, 0.55) + (patch - 0.5) * 0.5, 0, 1))
  color = mix(color, CREAM, smoothstep(ny, 0.55, 1) * 0.55)
  color = mix(color, mix(BONE, CORAL, 0.35), smoothstep(lz, 0.6, 0.85) * smoothstep(-ny, -0.5, 0.2) * 0.6)
  color = mix(color, mix(HIDE, MAUVE, 0.4), smoothstep(-ny, 0.2, 0.8) * 0.85)
  // The dark ring that makes the eye burn.
  const socket = len(ax - 0.2, ly - 0.085, (lz - 0.37) * 0.72)
  color = mix(color, mix(BLOOD, PITCH, 0.6), (1 - smoothstep(socket, 0.03, 0.075)) * 0.85)
  color = mix(color, PITCH, 1 - smoothstep(len(ax - 0.075, ly - 0.025, lz - 0.86), 0.022, 0.04))
  // The mouth: palate, floor and lips.
  if (lz > 0.06) {
    const between = smoothstep(jy, -0.03, 0.005) * smoothstep(-ly, 0.055, 0.085)
    const inward = Math.max(smoothstep(-ny, 0.2, 0.7), smoothstep(jawUp, 0.3, 0.75), smoothstep(-lz, -0.3, -0.18))
    color = mix(color, mix(PITCH, GUM, smoothstep(lz, 0.12, 0.6)), between * inward)
    const lip = Math.max(1 - smoothstep(Math.abs(ly + 0.088), 0.008, 0.028), 1 - smoothstep(Math.abs(jy), 0.006, 0.024) * 1)
    color = mix(color, BLOOD, lip * smoothstep(ax, 0.04, 0.09) * smoothstep(lz, 0.2, 0.32) * 0.65)
  }
  const [border, id] = scales(p.x * 21, p.y * 21, p.z * 21)
  color = dim(color, (0.8 + 0.2 * smoothstep(border, 0.02, 0.2)) * (0.92 + 0.16 * id))
  const shut = mix(mix(color, DUSK, 0.8), color, open(p, n))
  return neck > 0 ? mix(shut, bodyPaint(p, n), neck) : shut
}
const headRelief = (p, n) => {
  const [, , lz] = headIn(p.x, p.y, p.z)
  const [border] = scales(p.x * 21, p.y * 21, p.z * 21)
  const neck = smoothstep(-lz, -0.02, 0.14)
  return lerp((smoothstep(border, 0, 0.25) - 0.6) * 0.002, bodyRelief(p, n), neck)
}

// ---------------------------------------------------------------- what lies on the skin

/** A line inside the body, from which its surface is looked for all around. */
const axis = (curve, field, far, side = V(1, 0, 0)) => {
  const frame = (s) => {
    const o = curve.getPointAt(clamp(s, 0, 1))
    const t = curve.getTangentAt(clamp(s, 0, 1))
    const up = V().crossVectors(side, t).normalize()
    return { o, t, up, right: V().crossVectors(t, up) }
  }
  const ray = (s, turn) => {
    const { o, t, up, right } = frame(s)
    const way = up.multiplyScalar(Math.cos(turn)).addScaledVector(right, Math.sin(turn))
    return { o, t, way }
  }
  const depth = ({ o, way }) => {
    // From the inside, or a plate would stop on a leg that is only near.
    let at = 0.01
    for (let i = 0; i < 60 && at < far; i++) {
      const d = field(o.x + way.x * at, o.y + way.y * at, o.z + way.z * at)
      if (d > -0.0015) break
      at -= d * 0.85
    }
    return Math.min(at, far)
  }
  return { ray, depth, length: curve.getLength() }
}

/**
 * A plate of armour. It begins under the one before it, rises towards its free edge and
 * ends in a chipped point. `s` and `turn` are its limits on the axis.
 */
const plate = (sculpt, cracks, line, { s, turn, point = 0.35, lift = 0.05, seed = 0, color, bend = 0, rough = 1, first = false }) => {
  // Close to the border the rows are closer: that is the bevel.
  const us = [0, 0.12, 0.28, 0.45, 0.62, 0.78, 0.9, 0.965, 1]
  const vs = [-1, -0.94, -0.8, -0.55, -0.28, 0, 0.28, 0.55, 0.8, 0.94, 1]
  const chip = vs.map((v, j) => (Math.abs(v) > 0.93 ? 0 : (hash(seed, j, 7) - 0.62) * 0.17 * rough))
  const rays = us.map((u) =>
    vs.map((v, j) => {
      const end = 1 + point * (1 - Math.abs(v) ** 1.25) - point * 0.5 + chip[j]
      const narrow = lerp(1, 0.86, u * u)
      const at = lerp(s[0], s[1], u * lerp(1, end, u)) + bend * v * u * (s[1] - s[0])
      return line.ray(at, (turn[0] + turn[1]) / 2 + (v * narrow * (turn[1] - turn[0])) / 2)
    }),
  )
  const found = rays.map((row) => row.map(line.depth))
  // Where a ray slips into a limb it goes too far: the plate stays on the body.
  const usual = found.flat().sort((a, b) => a - b)[Math.floor((us.length * vs.length) / 2)]
  const depths = found.map((row) => row.map((d) => Math.min(d, usual * 1.2)))
  // Bone does not follow every muscle under it: it stays stiff.
  let stiff = depths
  for (let pass = 0; pass < 6; pass++) {
    stiff = stiff.map((row, i) =>
      row.map((d, j) => {
        const near = [stiff[i - 1]?.[j], stiff[i + 1]?.[j], row[j - 1], row[j + 1]].filter((x) => x !== undefined)
        return lerp(d, near.reduce((a, b) => a + b) / near.length, 0.6)
      }),
    )
  }
  const height = (i, j) => {
    const [u, v] = [us[i], Math.abs(vs[j])]
    const bevel = Math.max(smoothstep(u, 0.9, 1), smoothstep(v, 0.8, 1))
    const ridge = Math.max(0, 1 - v * 2.4) * 0.22
    const rise = first ? smoothstep(u, 0, 0.3) * 1.15 - 0.15 : 1
    return rise * lift * (0.22 + 0.78 * u ** 0.8 + ridge * u + 0.2 * (1 - v * v)) - lift * 0.42 * bevel
  }
  const rows = rays.map((row, i) =>
    row.map(({ o, way }, j) => o.clone().addScaledVector(way, Math.max(stiff[i][j], depths[i][j]) + height(i, j))),
  )
  const out = (i, j) => rays[i][j].way
  const tone = 0.9 + 0.2 * hash(seed, 3, 1)
  const paint = rows.map((row, i) =>
    row.map((p, j) => {
      const [u, v] = [us[i], Math.abs(vs[j])]
      let c = color(u, vs[j], p)
      const worn = Math.max(smoothstep(u, 0.86, 0.97), smoothstep(v, 0.78, 0.94))
      c = mix(c, CREAM, worn * 0.42)
      c = mix(dim(mix(c, HIDE, 0.6), 0.55), c, first ? 1 : smoothstep(u, 0.04, 0.62))
      return dim(c, tone * (0.84 + 0.32 * noise(p.x * 11, p.y * 4, p.z * 11)))
    }),
  )
  sculpt.sheet(rows, paint, out)
  // The thickness of the border, dark as what is under it.
  const border = []
  for (let i = 0; i < us.length; i++) border.push([i, 0])
  for (let j = 1; j < vs.length; j++) border.push([us.length - 1, j])
  for (let i = us.length - 2; i >= 0; i--) border.push([i, vs.length - 1])
  const rim = border.map(([i, j]) => rows[i][j])
  const root = border.map(([i, j]) => rays[i][j].o.clone().addScaledVector(rays[i][j].way, depths[i][j] - 0.02))
  const middle = rows[4][5]
  sculpt.sheet(
    [rim, root],
    [rim.map((_, k) => mix(dim(paint[border[k][0]][border[k][1]], 0.6), BLOOD, 0.35)), root.map(() => PITCH)],
    (_, k) => rim[k].clone().sub(middle),
  )
  // Cracks that run in from the free edge.
  const place = (u, v) => {
    const find = (list, x) => {
      const i = clamp(list.findIndex((y) => y > x) - 1, 0, list.length - 2)
      return [i, (x - list[i]) / (list[i + 1] - list[i])]
    }
    const [[i, a], [j, b]] = [find(us, u), find(vs, v)]
    const low = rows[i][j].clone().lerp(rows[i][j + 1], b)
    return low.lerp(rows[i + 1][j].clone().lerp(rows[i + 1][j + 1], b), a).addScaledVector(rays[i][j].way, 0.0035)
  }
  if (!cracks) return
  for (let n = 0; n < 2; n++) {
    if (hash(seed, n, 11) < 0.35) continue
    let v = (hash(seed, n, 12) - 0.5) * 1.3
    const path = []
    const deep = 0.3 + 0.4 * hash(seed, n, 13)
    for (let k = 0; k <= 5; k++) {
      path.push(place(0.97 - (deep * k) / 5, clamp(v, -0.9, 0.9)))
      v += (hash(seed, n, 20 + k) - 0.5) * 0.3
    }
    ribbon(cracks, path, () => rays[6][5].way, 0.0065, () => mix(DUSK, HIDE, 0.35))
  }
}

/** A thin stripe that lies on something. */
const ribbon = (sculpt, path, up, wide, color, kind = 1) => {
  const rows = path.map((p, i) => {
    const t = i / (path.length - 1)
    const way = path[Math.min(i + 1, path.length - 1)].clone().sub(path[Math.max(i - 1, 0)])
    const side = way.cross(up(i)).normalize().multiplyScalar((wide / 2) * Math.max(0.08, 1 - t ** 1.5) * (0.8 + 0.4 * hash(i, 5, 9)))
    return [p.clone().sub(side), p.clone().add(side)]
  })
  sculpt.sheet(rows, rows.map((_, i) => [0, 1].map(() => color(i / (path.length - 1)))), (i) => up(i), { kind })
}

const HORN = [[0, dim(BONE, 0.55)], [0.12, BONE], [0.4, IVORY], [0.72, CORAL], [1, CREAM]]
const FIN = [[0, dim(BLOOD, 0.7)], [0.2, RED], [0.62, CORAL], [1, CREAM]]
const CLAW = [[0, dim(BLOOD, 0.8)], [0.25, mix(BONE, RED, 0.4)], [0.7, IVORY], [1, CREAM]]
const TOOTH = [[0, mix(BONE, GUM, 0.5)], [0.3, IVORY], [1, CREAM]]

/**
 * A horn, a claw or a fin: from `at` towards `way`, bent towards `bend`. `keel` is the
 * direction in which it is wider, by `flat` times.
 */
const horn = (sculpt, { at, way, long, r, bend = V(), keel = V(0, 0, 1), flat = 1, colors = HORN, rings = 0, taper = 0.85, floor = false }) => {
  const [steps, round] = [rings ? 20 : 10, flat > 1.5 ? 12 : 10]
  const dir = way.clone().normalize()
  const spine = new THREE.QuadraticBezierCurve3(
    at.clone().addScaledVector(dir, -r * 0.6),
    at.clone().addScaledVector(dir, long * 0.55),
    at.clone().addScaledVector(dir, long * 0.9).addScaledVector(bend, long),
  )
  const [rows, paint, ways] = [[], [], []]
  for (let i = 0; i <= steps; i++) {
    const t = i / steps
    const o = spine.getPoint(t)
    const go = spine.getTangent(t)
    const u = keel.clone().addScaledVector(go, -keel.dot(go)).normalize()
    const v = V().crossVectors(go, u)
    const ring = rings ? 1 + 0.075 * Math.sin(t * rings * Math.PI * 2) * (1 - t) : 1
    const thick = r * Math.max((1 - t) ** taper, 0.012) * ring
    const [row, tones, outs] = [[], [], []]
    for (let j = 0; j < round; j++) {
      const a = (j / round) * Math.PI * 2
      // A ridge at the front and at the back: a section like an almond.
      const edge = Math.abs(Math.cos(a)) ** 6
      const w = u.clone().multiplyScalar(Math.cos(a) * flat * (1 + 0.1 * edge)).addScaledVector(v, Math.sin(a) * (1 - 0.12 * edge))
      const p = o.clone().addScaledVector(w, thick)
      if (floor) p.y = Math.max(p.y, 0.002)
      row.push(p)
      outs.push(w)
      const groove = rings ? 0.86 + 0.14 * Math.sin(t * rings * Math.PI * 2 + 0.6) * (1 - t) : 1
      const streak = 0.84 + 0.3 * noise(j * 1.7 + at.x * 9, t * 3, at.z * 9)
      tones.push(dim(mix(ramp(colors, t), CREAM, edge * 0.28 * smoothstep(t, 0.1, 0.4)), groove * streak))
    }
    rows.push(row)
    paint.push(tones)
    ways.push(outs)
  }
  sculpt.sheet(rows, paint, (i, j) => ways[i][j], { ring: true })
}

const ball = (sculpt, c, r, color, kind = 1) => {
  const [rows, paint] = [[], []]
  for (let i = 0; i <= 24; i++) {
    const [row, tones] = [[], []]
    for (let j = 0; j < 32; j++) {
      const [a, b] = [(i / 24) * Math.PI, (j / 32) * Math.PI * 2]
      const n = V(Math.cos(a), Math.sin(a) * Math.cos(b), Math.sin(a) * Math.sin(b))
      row.push(c.clone().addScaledVector(n, r))
      tones.push(color(n))
    }
    rows.push(row)
    paint.push(tones)
  }
  sculpt.sheet(rows, paint, (i, j) => rows[i][j].clone().sub(c), { ring: true, kind })
}

// ---------------------------------------------------------------- the coat

const dressBody = (plates, cracks, horns, embers) => {
  const line = axis(SPINE, body, 1)
  const surface = (s, turn, lift = 0) => {
    const ray = line.ray(s, turn)
    return { ...ray, p: ray.o.clone().addScaledVector(ray.way, line.depth(ray) + lift) }
  }
  const coat = (s, low) => (u, v) => {
    const redness = smoothstep(s, 0.42, 0.8)
    let c = mix(IVORY, CREAM, smoothstep(u, 0.3, 0.9) * 0.4 * (1 - low))
    c = mix(c, BONE, low * 0.55 + 0.25 * Math.abs(v))
    c = mix(c, RED, clamp(redness * (0.4 + 0.75 * (1 - u)), 0, 0.95))
    return mix(c, CORAL, redness * smoothstep(u, 0.45, 0.95) * 0.5)
  }
  const starts = []
  for (let s = 0.02, step = 0.052; s < 0.95; s += step, step = s < 0.45 ? 0.054 : step * 0.955) starts.push([s, step])
  // From the tail forward, although the order does not matter: each covers the next.
  starts.forEach(([s, step], i) => {
    const isTail = smoothstep(s, 0.46, 0.58)
    const isNeck = 1 - smoothstep(s, 0.06, 0.16)
    const lift = lerp(lerp(0.052, 0.024, isTail), 0.036, isNeck) * (s > 0.8 ? 0.65 : 1)
    const span = [s - step * 0.25, s + step * 1.22]
    plate(plates, cracks, line, { s: span, turn: [-0.5, 0.5].map((t) => t * lerp(1, 1.35, isTail)), lift: lift * 1.12, seed: i * 10 + 1, point: 0.5, color: coat(s, 0) })
    for (const side of [1, -1]) {
      const seed = i * 10 + (side > 0 ? 2 : 3)
      const upper = [lerp(0.4, 0.55, isTail), lerp(1.12, 1.5, isTail)].map((t) => t * side)
      const wave = step * 0.3
      plate(plates, cracks, line, { s: span.map((x) => x + wave), turn: upper, lift, seed, point: 0.6, color: coat(s, 0.25), bend: 0.25 * side })
      // The big plates that hang on the shoulder and on the ribs.
      if (s < 0.47) {
        plate(plates, cracks, line, { s: span.map((x) => x + wave * 1.7), turn: [1.0 * side, lerp(1.7, 1.42, smoothstep(s, 0.22, 0.42)) * side], lift: lift * 0.9, seed: seed + 4, point: 0.7, color: coat(s, 0.65), bend: 0.4 * side })
      }
    }
  })

  // The crest: one huge fin on the shoulders, then smaller and smaller ones.
  const crest = [
    [0.035, 0.15], [0.08, 0.2], [0.13, 0.27], [0.19, 0.5], [0.25, 0.33], [0.305, 0.23], [0.355, 0.2], [0.405, 0.24],
    [0.455, 0.2], [0.505, 0.23], [0.555, 0.17], [0.605, 0.19], [0.655, 0.14], [0.705, 0.14], [0.755, 0.1], [0.81, 0.085], [0.865, 0.06],
  ]
  crest.forEach(([s, long], i) => {
    const { p, t, way } = surface(s, (i % 2 ? 0.07 : -0.05), 0.02)
    horn(horns, { at: p, way: way.clone().addScaledVector(t, 0.55), bend: t.clone().multiplyScalar(0.24), long, r: long * 0.17, flat: 2.1, keel: t, colors: s < 0.12 ? HORN : FIN, taper: 0.8 })
  })
  for (const side of [1, -1]) {
    // The red blades of the flanks.
    for (const [s, turn, long] of [[0.255, 0.86, 0.46], [0.33, 0.8, 0.34], [0.405, 0.86, 0.27], [0.475, 0.9, 0.22], [0.545, 0.95, 0.18], [0.615, 1, 0.15], [0.685, 1, 0.11]]) {
      const { p, t, way } = surface(s, turn * side, 0.012)
      horn(horns, { at: p, way: t.clone().multiplyScalar(1.15).add(way), bend: way.clone().multiplyScalar(0.18), long, r: long * 0.13, flat: 2.5, keel: t.clone().add(V(0, 0.8, 0)), colors: FIN, taper: 0.75 })
    }
    // The collar behind the head.
    for (const [s, turn, long] of [[0.045, 0.62, 0.24], [0.05, 1.2, 0.2], [0.11, 0.72, 0.2], [0.115, 1.35, 0.17]]) {
      const { p, t, way } = surface(s, turn * side, 0.015)
      horn(horns, { at: p, way: way.clone().addScaledVector(t, 0.75), bend: V(0, 0.2, 0), long, r: long * 0.17, flat: 1.35, keel: t, rings: 4 })
    }
    // Fire under the skin of the tail.
    for (const [s, turn] of [[0.57, 1.72], [0.64, 1.62], [0.71, 1.75], [0.78, 1.65], [0.85, 1.72]]) {
      const [path, ways] = [[], []]
      for (let k = 0; k <= 5; k++) {
        const spot = surface(s + k * 0.0075, (turn + (hash(k, Math.round(s * 100), 4) - 0.5) * 0.16 - k * 0.07) * side, 0.013)
        path.push(spot.p)
        ways.push(spot.way)
      }
      ribbon(embers, path, (k) => ways[k], 0.028 * (1.4 - s), (t) => mix(FLAME, EMBER, smoothstep(t, 0, 0.6)), 0.5)
    }
  }
}

const dressLeg = (leg, field, plates, cracks, horns, embers) => {
  const { out, fore, knee, ankle, root } = leg
  const side = V(1, 0, 0)
  // The upper surface of a leg is the one that looks forward.
  const limb = (a, b) => {
    const line = axis(new THREE.LineCurve3(a, b), field, 0.42, side)
    // Which turn looks outside, and which forward.
    const outside = Math.sign(line.ray(0.5, Math.PI / 2).way.x) === out ? Math.PI / 2 : -Math.PI / 2
    const ahead = line.ray(0.5, 0).way.z > 0 ? 0 : Math.PI
    const toward = (t) => (ahead ? Math.PI - t * Math.sign(outside) : t * Math.sign(outside))
    return { line, toward }
  }
  const shell = (pale) => (u, v) => mix(mix(IVORY, BONE, 0.3 + 0.35 * Math.abs(v)), mix(HIDE, RED, 0.45), clamp(1 - pale + 0.2 * (1 - u), 0, 1))
  const lower = limb(knee, ankle)
  const upper = limb(root, knee)
  const [thighs, shins] = fore
    ? [[[0.04, 0.38], [0.27, 0.6], [0.48, 0.8], [0.68, 0.98]], [[0.02, 0.32], [0.26, 0.55], [0.48, 0.76]]]
    : [[[0.14, 0.44], [0.34, 0.65], [0.55, 0.88]], [[0.0, 0.32], [0.26, 0.56], [0.48, 0.76]]]
  const pale = fore ? 0.95 : 0.55
  thighs.forEach((s, i) => {
    const turn = [upper.toward(0.1 + i * 0.08), upper.toward(2.35 - i * 0.12)]
    plate(plates, cracks, upper.line, { s, turn, lift: 0.046 - i * 0.005, first: i === 0, seed: 700 + i + out * 20 + (fore ? 0 : 50), point: 0.5, color: shell(pale) })
  })
  shins.forEach((s, i) => {
    const turn = [lower.toward(-0.45), lower.toward(1.35 - i * 0.12)]
    plate(plates, cracks, lower.line, { s, turn, lift: 0.024, seed: 800 + i + out * 20 + (fore ? 0 : 50), point: 0.55, color: shell(pale - i * 0.2) })
  })
  const stand = (limbed, s, turn, lift = 0) => {
    const ray = limbed.line.ray(s, limbed.toward(turn))
    return { ...ray, p: ray.o.clone().addScaledVector(ray.way, limbed.line.depth(ray) + lift) }
  }
  // Spurs behind the elbow, or on the heel.
  for (const [s, turn, long] of fore ? [[0.06, 2.7, 0.2], [0.3, 2.6, 0.13], [0.5, 2.55, 0.09]] : [[0.88, 2.9, 0.15], [0.6, 2.8, 0.09]]) {
    const { p, t, way } = stand(lower, s, turn)
    horn(horns, { at: p, way: way.clone().addScaledVector(t, -0.6), bend: V(0, 0.18, 0), long, r: long * 0.19, flat: 1.5, keel: t, colors: FIN })
  }
  // Fire in the cracks of the forearm.
  if (fore) {
    for (const [s, turn, seed] of [[0.6, 1.55, 1], [0.72, 0.5, 2], [0.36, 1.75, 3]]) {
      const [path, ways] = [[], []]
      for (let k = 0; k <= 5; k++) {
        const spot = stand(lower, s + k * 0.028, turn + (hash(seed, k, 2) - 0.5) * 0.22, 0.012)
        path.push(spot.p)
        ways.push(spot.way)
      }
      ribbon(embers, path, (k) => ways[k], 0.03, (t) => mix(FLAME, EMBER, smoothstep(t, 0, 0.5)), 0.5)
    }
  }
  for (const toe of leg.toes) {
    const [knuckle, tip] = [toeAt(leg, toe, 0.2, 0.15), toeAt(leg, toe, 0.345, 0.075)]
    const go = tip.clone().sub(knuckle).setY(0).normalize()
    const long = (fore ? 0.23 : 0.18) * toe[1]
    horn(horns, { at: tip, way: go.clone().add(V(0, 0.16, 0)), bend: V(0, -0.36, 0), long, r: fore ? 0.046 : 0.04, flat: 1.25, keel: V(0, 1, 0), colors: CLAW, floor: true, taper: 0.7 })
    // A small scute on each knuckle.
    horn(horns, { at: knuckle.clone().add(V(0, 0.05, 0)), way: go.clone().multiplyScalar(-0.7).add(V(0, 0.8, 0)), long: 0.06, r: 0.028, flat: 1.4, keel: go, colors: FIN })
  }
  if (fore) {
    const at = V(leg.palm.x - out * 0.21, 0.175, leg.palm.z + 0.06)
    horn(horns, { at, way: V(-out * 0.6, 0, 0.7), bend: V(0, -0.35, 0.1), long: 0.13, r: 0.036, colors: CLAW, keel: V(0, 1, 0), floor: true })
  }
}

const dressHead = (plates, cracks, horns, teeth, embers) => {
  const field = whole
  const turned = (v) => headOut(v).sub(HEAD)
  const line = axis(new THREE.LineCurve3(headOut(V(0, 0.0, 0.86)), headOut(V(0, 0.0, -0.12))), field, 0.42)
  const bony = (u, v) => mix(mix(IVORY, CREAM, 0.45 * u), BONE, 0.3 * Math.abs(v))
  // The bridge of the nose, the forehead, the crown.
  const caps = [[0.08, 0.32, 0.75], [0.25, 0.5, 0.72], [0.43, 0.72, 0.62], [0.64, 0.98, 0.6]]
  caps.forEach(([a, b, wide], i) => plate(plates, cracks, line, { s: [a, b], turn: [-wide, wide], lift: 0.022 + i * 0.005, point: 0.4, rough: 0.35, first: i === 0, seed: 900 + i, color: bony }))
  for (const side of [1, -1]) {
    plate(plates, cracks, line, { s: [0.66, 0.98], turn: [0.55 * side, 1.25 * side], lift: 0.026, point: 0.6, seed: 910 + side, color: bony })
    plate(plates, cracks, line, { s: [0.7, 1], turn: [1.2 * side, 1.95 * side], lift: 0.026, point: 0.6, seed: 915 + side, color: (u, v) => mix(bony(u, v), BONE, 0.45) })

    const put = (p, way, bend, more) =>
      horn(horns, { at: headOut(V(p[0] * side, p[1], p[2])), way: turned(V(way[0] * side, way[1], way[2])), bend: turned(V(bend[0] * side, bend[1], bend[2])).divideScalar(BIG), ...more, long: more.long * BIG, r: more.r * BIG })
    // The two tall horns, the ones behind them, those of brow, cheek and jaw.
    put([0.135, 0.205, 0.1], [0.28, 0.75, -0.75], [0.02, 0.42, 0.1], { long: 0.44, r: 0.066, rings: 7, flat: 1.15 })
    put([0.21, 0.13, -0.04], [0.6, 0.4, -0.9], [0.05, 0.36, 0], { long: 0.33, r: 0.052, rings: 6, flat: 1.15 })
    put([0.185, 0.2, 0.31], [0.35, 0.7, -0.6], [0, 0.2, -0.1], { long: 0.15, r: 0.034, flat: 1.4 })
    put([0.1, 0.165, 0.5], [0.25, 0.8, -0.55], [0, 0.1, -0.15], { long: 0.085, r: 0.022, flat: 1.4 })
    put([0.285, -0.03, 0.08], [0.85, 0.05, -0.75], [0, 0.2, -0.1], { long: 0.23, r: 0.043, rings: 4 })
    put([0.265, -0.16, 0.03], [0.8, -0.3, -0.75], [0, 0.18, -0.1], { long: 0.17, r: 0.034 })
    const chin = (x, z, long) => {
      const p = jawOut(V(x * side, -0.1, z))
      horn(horns, { at: headOut(p), way: turned(V(side * 0.5, -0.75, -0.55)), bend: turned(V(0, 0, -0.25)), long, r: long * 0.2, flat: 1.4, colors: FIN })
    }
    chin(0.13, 0.28, 0.1)
    chin(0.1, 0.48, 0.085)
    chin(0.05, 0.69, 0.09)

    // The teeth: the long ones are at the front.
    const up = [[0.24, 0.04], [0.31, 0.055], [0.38, 0.045], [0.45, 0.065], [0.52, 0.05], [0.59, 0.07], [0.67, 0.12], [0.745, 0.06]]
    for (const [z, long] of up) {
      const t = (z - 0.02) / 0.84
      const at = headOut(V((muzzleWide(t) - 0.024) * side, -0.092 - 0.02 * Math.sin(t * 7), z))
      horn(teeth, { at, way: turned(V(0.1 * side, -1, 0.05)), bend: turned(V(-0.05 * side, 0, -0.18)), long, r: 0.012 + long * 0.11, colors: TOOTH, flat: 1.25 })
    }
    horn(teeth, { at: headOut(V(0.035 * side, -0.13, 0.845)), way: turned(V(0, -1, 0.1)), bend: turned(V(0, 0, -0.15)), long: 0.06, r: 0.016, colors: TOOTH })
    for (const [z, long] of [[0.26, 0.04], [0.34, 0.05], [0.42, 0.045], [0.5, 0.06], [0.58, 0.055], [0.66, 0.11], [0.715, 0.05]]) {
      const t = (z + 0.05) / 0.8
      const at = headOut(jawOut(V((jawWide(t) - 0.022) * side, -0.004, z)))
      horn(teeth, { at, way: turned(V(0.12 * side, 1, 0.25)), bend: turned(V(-0.05 * side, 0, -0.15)), long, r: 0.011 + long * 0.11, colors: TOOTH, flat: 1.2 })
    }

    // The eye: embers around a slit.
    const eye = headOut(V(EYE.x * side, EYE.y, EYE.z))
    const look = turned(V(0.86 * side, 0.05, 0.5)).normalize()
    const tall = turned(V(0, 1, 0))
    ball(embers, eye, 0.046 * BIG, (n) => {
      const [front, high] = [n.dot(look), n.dot(tall)]
      const across = n.clone().addScaledVector(look, -front).addScaledVector(tall, -high).length()
      if (front > 0 && across < 0.24 * (1 - (high / 0.85) ** 2)) return PITCH
      return ramp([[0, BLOOD], [0.55, RED], [0.82, tint(0xff4a1c)], [1, FLAME]], front)
    }, 0.5)
  }
  // The horn on the nose.
  horn(horns, { at: headOut(V(0, 0.085, 0.72)), way: turned(V(0, 0.9, -0.35)), bend: turned(V(0, 0.05, -0.3)), long: 0.17, r: 0.034, flat: 1.7, colors: FIN })
  horn(horns, { at: headOut(V(0, 0.125, 0.56)), way: turned(V(0, 0.8, -0.6)), bend: turned(V(0, 0, -0.2)), long: 0.09, r: 0.024, flat: 1.7, colors: FIN })

  // The tongue, a groove along its middle.
  const [rows, tones] = [[], []]
  for (let i = 0; i <= 14; i++) {
    const t = i / 14
    const wide = 0.075 * Math.sqrt(Math.max(1 - t ** 4, 0.004)) * lerp(1, 0.7, t)
    const middle = V(0, 0.012 + 0.022 * Math.sin(t * 2.6), 0.08 + t * 0.52)
    const [row, paint] = [[], []]
    for (let j = 0; j < 12; j++) {
      const a = (j / 12) * Math.PI * 2
      const groove = Math.max(0, Math.sin(a)) ** 8 * 0.35
      row.push(headOut(jawOut(V(Math.cos(a) * wide, middle.y + Math.sin(a) * wide * 0.32 * (1 - groove), middle.z))))
      paint.push(dim(mix(GUM, CORAL, 0.22 * t), (0.75 + 0.35 * Math.sin(a)) * lerp(0.15, 0.85, t)))
    }
    rows.push(row)
    tones.push(paint)
  }
  teeth.sheet(rows, tones, (i, j) => rows[i][j].clone().sub(rows[i][(j + 6) % 12]), { ring: true })
}

// ---------------------------------------------------------------- shading

/**
 * The light of the scene, seen by a painter: strokes on the colour and on the relief,
 * violet shadows and a warm border.
 */
const painted = ({ roughness, stroke, grain }) => {
  const material = new THREE.MeshStandardMaterial({ vertexColors: true, roughness, metalness: 0 })
  material.onBeforeCompile = (shader) => {
    shader.uniforms.strokeDepth = { value: stroke }
    shader.uniforms.strokeGrain = { value: grain }
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', '#include <common>\nvarying vec3 vRest;')
      .replace('#include <begin_vertex>', '#include <begin_vertex>\nvRest = position;')
    shader.fragmentShader = shader.fragmentShader
      .replace(
        '#include <common>',
        `#include <common>
        varying vec3 vRest;
        uniform float strokeDepth;
        uniform float strokeGrain;
        float drakeHash(vec3 p) {
          p = fract(p * 0.3183099 + 0.1);
          p *= 17.0;
          return fract(p.x * p.y * p.z * (p.x + p.y + p.z));
        }
        float drakeNoise(vec3 x) {
          vec3 i = floor(x);
          vec3 f = fract(x);
          f = f * f * (3.0 - 2.0 * f);
          return mix(
            mix(mix(drakeHash(i), drakeHash(i + vec3(1, 0, 0)), f.x), mix(drakeHash(i + vec3(0, 1, 0)), drakeHash(i + vec3(1, 1, 0)), f.x), f.y),
            mix(mix(drakeHash(i + vec3(0, 0, 1)), drakeHash(i + vec3(1, 0, 1)), f.x), mix(drakeHash(i + vec3(0, 1, 1)), drakeHash(i + vec3(1, 1, 1)), f.x), f.y),
            f.z);
        }
        float drakeStroke(vec3 p) {
          // Long marks that lean, bent by a slower noise.
          vec3 q = p * strokeGrain + 8.0;
          q += 1.6 * drakeNoise(q * 0.35);
          vec3 lean = vec3(q.x + q.y * 0.45, q.y * 0.32 - q.z * 0.12, q.z + q.y * 0.3);
          return drakeNoise(lean) * 0.65 + drakeNoise(lean * 2.7 + 5.0) * 0.35 - 0.5;
        }`,
      )
      .replace(
        '#include <color_fragment>',
        `#include <color_fragment>
        float mark = drakeStroke(vRest);
        diffuseColor.rgb *= 1.0 + mark * strokeDepth;
        diffuseColor.rgb = mix(diffuseColor.rgb, diffuseColor.rgb * vec3(1.1, 0.96, 0.86), smoothstep(0.0, 0.35, mark));`,
      )
      .replace(
        '#include <normal_fragment_maps>',
        `#include <normal_fragment_maps>
        vec3 markX = dFdx(-vViewPosition);
        vec3 markY = dFdy(-vViewPosition);
        vec3 r1 = cross(markY, normal);
        vec3 r2 = cross(normal, markX);
        float det = dot(markX, r1);
        vec3 tilt = sign(det) * (dFdx(mark) * r1 + dFdy(mark) * r2);
        normal = normalize(max(abs(det), 1e-9) * normal - tilt * 0.007 * strokeDepth);`,
      )
      .replace(
        '#include <opaque_fragment>',
        `float edge = pow(1.0 - clamp(dot(normal, normalize(vViewPosition)), 0.0, 1.0), 3.5);
        float bright = dot(outgoingLight, vec3(0.3, 0.55, 0.15));
        outgoingLight = mix(outgoingLight * vec3(0.93, 0.88, 1.16), outgoingLight * vec3(1.05, 1.0, 0.93), smoothstep(0.03, 0.4, bright));
        outgoingLight += edge * diffuseColor.rgb * vec3(0.5, 0.34, 0.3) * (0.25 + bright);
        #include <opaque_fragment>`,
      )
  }
  material.customProgramCacheKey = () => 'drake-paint'
  return material
}

/** The drake: a group with one mesh for each matter. */
export function drake() {
  const hide = painted({ roughness: 0.8, stroke: 0.5, grain: 15 })
  const shell = painted({ roughness: 0.6, stroke: 0.42, grain: 12 })
  const keratin = painted({ roughness: 0.46, stroke: 0.4, grain: 22 })
  const enamel = painted({ roughness: 0.32, stroke: 0.2, grain: 30 })
  const glow = new THREE.MeshBasicMaterial({ vertexColors: true, toneMapped: false })

  const [plates, cracks, horns, teeth, embers] = Array.from({ length: 5 }, () => new Sculpt())
  dressBody(plates, cracks, horns, embers)
  LEGS.forEach((leg, i) => dressLeg(leg, legFields[i], plates, cracks, horns, embers))
  dressHead(plates, cracks, horns, teeth, embers)

  // The head is finer than the rest: the two skins are the same where they meet.
  const seam = 0.022
  const group = new THREE.Group()
  group.name = 'drake'
  group.add(
    skin(whole, V(-1.2, -0.06, -2.65), V(1.2, 2.8, NECK_CUT + seam), 0.022, bodyPaint, bodyRelief).mesh('body', hide),
    skin(whole, V(-0.46, 0.35, NECK_CUT - seam), V(0.46, 1.75, 2.72), 0.0115, headPaint, headRelief).mesh('head', hide),
    plates.mesh('plates', shell),
    cracks.mesh('cracks', hide),
    horns.mesh('horns', keratin),
    teeth.mesh('teeth', enamel),
    embers.mesh('embers', glow),
  )
  group.getObjectByName('embers').castShadow = false

  // Exactly 5 long, in the middle, with the feet on the ground.
  const box = new THREE.Box3().setFromObject(group, true)
  const size = LENGTH / (box.max.z - box.min.z)
  const place = new THREE.Matrix4()
    .makeScale(size, size, size)
    .multiply(new THREE.Matrix4().makeTranslation(0, -box.min.y, -(box.min.z + box.max.z) / 2))
  for (const { geometry } of group.children) {
    geometry.applyMatrix4(place)
    geometry.computeBoundingBox()
    geometry.computeBoundingSphere()
  }
  return group
}
