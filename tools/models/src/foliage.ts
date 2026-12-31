import { Color, IcosahedronGeometry, SRGBColorSpace, Vector3 } from 'three'
import { dice, noise } from './noise.ts'

/**
 * Leaves, grass and petals: many small sheets with a colour on each vertex and no
 * pictures. They are made at their true size, in metres. Each sheet shows one
 * side only: a normal that follows the clump and not the sheet keeps the light
 * soft, and a sheet with two sides would turn it.
 */

export type Rgb = readonly [number, number, number]
/** Shadow, body and light of the leaves, in sRGB. */
export type Tint = readonly [shadow: Rgb, body: Rgb, light: Rgb]

const { abs, cos, hypot, max, min, sin, sqrt, PI } = Math
const clamp = (x: number) => max(0, min(1, x))
const rgb = (hex: number): Rgb => [(hex >> 16) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255]
export const tint = (shadow: number, body: number, light: number): Tint => [rgb(shadow), rgb(body), rgb(light)]
const blend = (a: Rgb, b: Rgb, t: number): Rgb => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]

/** From 0, the shadow, to 1, the full light. */
export function shade([shadow, body, light]: Tint, t: number): Rgb {
  const k = clamp(t) * 2
  return k < 1 ? blend(shadow, body, k) : blend(body, light, k - 1)
}

const UP = new Vector3(0, 1, 0)
const v = (x: number, y: number, z: number) => new Vector3(x, y, z)
/** `a * i + b * j + c * k + from`. */
const mix = (from: Vector3, a: Vector3, i: number, b: Vector3, j: number, c?: Vector3, k = 0) => {
  const to = from.clone().addScaledVector(a, i).addScaledVector(b, j)
  return c ? to.addScaledVector(c, k) : to
}

/** A corner of a sheet: where it is, where the light meets it, its colour. */
export type Corner = readonly [at: Vector3, normal: Vector3, color: Rgb]

/** The triangles of a plant. */
export class Leaves {
  readonly position: number[] = []
  readonly normal: number[] = []
  /** Linear, as glTF asks. */
  readonly color: number[] = []
  readonly index: number[] = []

  get triangles(): number {
    return this.index.length / 3
  }

  /** `faces` are numbers of corners, three by three, against the clock. */
  add(corners: readonly Corner[], faces: readonly number[], isDouble = false): void {
    const first = this.position.length / 3
    const paint = new Color()
    for (const [at, normal, color] of corners) {
      this.position.push(at.x, at.y, at.z)
      const n = normal.clone().normalize()
      this.normal.push(n.x, n.y, n.z)
      paint.setRGB(clamp(color[0]), clamp(color[1]), clamp(color[2]), SRGBColorSpace)
      this.color.push(paint.r, paint.g, paint.b)
    }
    for (let i = 0; i < faces.length; i += 3) {
      const [a, b, c] = [first + faces[i]!, first + faces[i + 1]!, first + faces[i + 2]!]
      this.index.push(a, b, c)
      // The back has the same normals: it takes the light like the front.
      if (isDouble) this.index.push(a, c, b)
    }
  }
}

export interface Sheet {
  /** Where it starts, which way it goes, and which way it looks. */
  from: Vector3
  way: Vector3
  face: Vector3
  long: number
  wide: number
  /** How much the tip falls, and how much the middle rises, as a share of the length. */
  fall?: number
  rise?: number
  /** Light at the start, in the middle and on the tip. */
  light: readonly [number, number, number]
  tint: Tint
  /** The normal of the clump. */
  normal: Vector3
  isDouble?: boolean
}

/** A bent leaf: two triangles, or four with a rib in the middle. */
export function leaf(to: Leaves, sheet: Sheet, isPlain = false): void {
  const { from, long, wide, fall = 0.18, rise = 0.1, light, tint: colors, normal, isDouble } = sheet
  const way = sheet.way.clone().normalize()
  const side = way.clone().cross(sheet.face).normalize()
  const face = side.clone().cross(way)
  // Each half looks a little to its own side: the rib can be seen.
  const lean = (by: number) => normal.clone().addScaledVector(side, by)
  const tip = mix(from, way, long, face, -fall * long)
  const [low, middle, high] = light.map((t) => shade(colors, t)) as [Rgb, Rgb, Rgb]
  const at = 0.46 * long
  const left = mix(from, way, at, side, -wide / 2)
  const right = mix(from, way, at, side, wide / 2)
  if (isPlain) {
    to.add([[from, normal, low], [right, lean(0.2), middle], [tip, normal, high], [left, lean(-0.2), middle]], [0, 1, 3, 1, 2, 3], isDouble)
    return
  }
  const rib = mix(from, way, at * 1.1, face, rise * long)
  const ridge = shade(colors, light[1] + 0.1)
  to.add(
    [[from, normal, low], [right, lean(0.35), middle], [tip, normal, high], [left, lean(-0.35), middle], [rib, normal, ridge]],
    [0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4], isDouble,
  )
}

/** A ball of leaves: centre, half width, and half height if it is not the same. */
export type Clump = readonly [x: number, y: number, z: number, r: number, tall?: number]

export interface Crown {
  clumps: readonly Clump[]
  tint: Tint
  /** Another colour that some clumps lean to. */
  other?: Tint
  /** Width of a leaf as a share of its length. */
  slim?: number
  /** How much the leaves stand away from the clump, in radians. */
  lift?: number
  /** How much the leaves cover each other. */
  thick?: number
  seed: number
}

/** Share of the half width where the dark heart of a clump ends. */
const HEART = 0.84

/** A crown with about as many triangles as asked. The same clumps with fewer triangles get larger leaves. */
export function crown(to: Leaves, { clumps, tint: colors, other = colors, slim = 0.62, lift = 0.5, thick = 1.9, seed }: Crown, triangles: number, isFar = false): void {
  const next = dice(seed)
  const [low, high] = [
    min(...clumps.map(([, y, , r, tall = r]) => y - tall)),
    max(...clumps.map(([, y, , r, tall = r]) => y + tall)),
  ]
  const middle = clumps.reduce((sum, [x, y, z]) => sum.add(v(x, y, z)), v(0, 0, 0)).divideScalar(clumps.length)

  /** From the nearest of the other clumps, as a share of its size: negative inside. */
  const apart = (at: Vector3, but: number, size = 1) => {
    let best = 9
    clumps.forEach(([x, y, z, r, tall = r], i) => {
      if (i !== but) best = min(best, hypot((at.x - x) / r, (at.y - y) / tall, (at.z - z) / r) - size)
    })
    return best
  }
  const tintOf = clumps.map(() => {
    const t = next() * 0.75
    return colors.map((color, i) => blend(color, other[i]!, t)) as unknown as Tint
  })
  /** Dark below and in the folds, light on top. */
  const lightAt = (at: Vector3, n: Vector3, but: number) => {
    const fold = 1 - clamp(apart(at, but) / 0.35)
    return 0.02 + 0.3 * clamp((at.y - low) / (high - low)) + 0.44 * clamp(0.3 + n.y * 0.75) - 0.42 * fold
  }

  const start = to.triangles
  clumps.forEach(([x, y, z, r, tall = r], i) => {
    const heart = new IcosahedronGeometry(1, isFar || r < 0.3 ? 0 : 1).attributes.position!
    for (let a = 0; a < heart.count; a += 3) {
      const ways = [0, 1, 2].map((b) => v(heart.getX(a + b), heart.getY(a + b), heart.getZ(a + b)))
      const corners = ways.map((n): Corner => {
        const size = HEART * (1 + 0.1 * noise(n.x * 2, n.y * 2, n.z * 2, seed + i))
        const at = v(x + n.x * r * size, y + n.y * tall * size, z + n.z * r * size)
        return [at, n, shade(tintOf[i]!, lightAt(at, n, i) - 0.16)]
      })
      // What is inside another heart is never seen.
      if (corners.every(([at]) => apart(at, i, HEART * 0.9) < 0)) continue
      to.add(corners, [0, 1, 2])
    }
  })

  // The places first, then the size of the leaves that covers them.
  interface Spot { at: Vector3; n: Vector3; clump: number }
  const each = isFar ? 2 : 4
  const count = max(1, Math.floor((triangles - (to.triangles - start)) / each))
  const surface = clumps.map(([, , , r, tall = r]) => 4 * PI * ((2 * (r * tall) ** 1.6 + r ** 3.2) / 3) ** (1 / 1.6))
  const spots = (dense: number) => {
    const roll = dice(seed + 7)
    const found: Spot[] = []
    clumps.forEach(([x, y, z, r, tall = r], clump) => {
      const all = Math.round(surface[clump]! * dense)
      for (let k = 0; k < all; k++) {
        const up = 1 - (2 * (k + 0.5)) / all + (roll() - 0.5) * 0.12
        const flat = sqrt(max(0, 1 - up * up))
        const angle = k * 2.39996 + (roll() - 0.5) * 0.7
        const n = v(cos(angle) * flat, clamp((up + 1) / 2) * 2 - 1, sin(angle) * flat)
        // Few leaves below: the game looks from above.
        const isKept = roll() < clamp(1.25 + n.y * 1.5) * 0.8 + 0.2
        const at = v(x + n.x * r, y + n.y * tall, z + n.z * r)
        if (isKept && apart(at, clump) > -0.12) found.push({ at, n: v(n.x / r, n.y / tall, n.z / r).normalize(), clump })
      }
    })
    return found
  }
  const whole = surface.reduce((sum, a) => sum + a, 0)
  let dense = count / whole
  let found = spots(dense)
  for (let turn = 0; turn < 6; turn++) {
    dense *= count / max(1, found.length)
    found = spots(dense)
  }
  found = found.slice(0, count)
  // Large leaves stand out more: they cover each other less.
  const long = sqrt((thick * (isFar ? 1.6 : 2)) / (dense * slim))

  for (const { at, n, clump } of found) {
    // Like the tiles of a roof: each hangs over the next one below.
    const down = UP.clone().multiplyScalar(-1).addScaledVector(n, n.y)
    if (down.length() < 0.15) down.set(next() - 0.5, 0, next() - 0.5)
    down.normalize().applyAxisAngle(n, (next() - 0.5) * 2)
    const up = lift * (0.6 + next() * 0.8)
    const way = down.clone().multiplyScalar(cos(up)).addScaledVector(n, sin(up))
    const size = long * (0.78 + next() * 0.44)
    const light = lightAt(at, n, clump) + (next() - 0.5) * 0.16
    leaf(to, {
      from: mix(at, way, -size * 0.35, n, -size * 0.1),
      way, face: n, long: size, wide: size * slim,
      light: [light - 0.2, light + 0.02, light + 0.24],
      tint: tintOf[clump]!,
      normal: n.clone().multiplyScalar(0.75).add(at.clone().sub(middle).normalize().multiplyScalar(0.3)).addScaledVector(UP, 0.2),
    }, isFar)
  }
}

/** A round of branches of a pine: height of the tips, half width, height of the branch on the trunk. */
export type Tier = readonly [low: number, r: number, high: number]

export interface Pine {
  tiers: readonly Tier[]
  /** Where the trunk is at each height. */
  trunk: (y: number) => readonly [x: number, z: number]
  tint: Tint
  seed: number
}

/** Branches that hang in rounds, one over the other, with teeth on their sides. */
export function pine(to: Leaves, { tiers, trunk, tint: colors, seed }: Pine, triangles: number, isFar = false): void {
  const next = dice(seed)
  const start = to.triangles
  const around = isFar ? 6 : 10
  const [bottom, top] = [tiers[0]![0], tiers.at(-1)![2]]
  // A dark skirt under each round, so that the sky does not pass.
  tiers.forEach(([low, r, high]) => {
    const [cx, cz] = trunk(low)
    const peak: Corner = [v(...at3(trunk(high), high)), UP, shade(colors, 0.12)]
    const edge = Array.from({ length: around }, (_, i): Corner => {
      const angle = (i / around) * 2 * PI
      const n = v(cos(angle), 0.5, sin(angle))
      return [v(cx + cos(angle) * r * 0.62, low + (high - low) * 0.12, cz + sin(angle) * r * 0.62), n, shade(colors, 0.04)]
    })
    to.add([peak, ...edge], edge.flatMap((_, i) => [0, 1 + ((i + 1) % around), 1 + i]))
  })

  const steps = isFar ? 2 : 4
  const each = steps * 4 - 2
  const count = (triangles - (to.triangles - start)) / each
  const whole = tiers.reduce((sum, [, r]) => sum + r + 0.12, 0)
  tiers.forEach(([low, r, high], tier) => {
    const fronds = Math.round((count * (r + 0.12)) / whole)
    const share = tier / max(1, tiers.length - 1)
    for (let i = 0; i < fronds; i++) {
      // Two layers: the one above is shorter and lighter.
      const isOver = i % 2 === 1
      const angle = ((i + (next() - 0.5) * 0.7) / fronds) * 2 * PI + tier * 1.3
      const reach = r * (isOver ? 0.74 : 1) * (0.8 + next() * 0.3)
      const [out, side] = [v(cos(angle), 0, sin(angle)), v(-sin(angle), 0, cos(angle))]
      const peak = low + (high - low) * (isOver ? 0.86 : 0.7)
      const foot = low + (isOver ? (high - low) * 0.26 : 0) + (next() - 0.5) * 0.1
      const wide = ((2 * PI * reach) / fronds) * (isFar ? 2.1 : 1.9) + 0.05
      const light = 0.2 + 0.28 * share + (isOver ? 0.17 : 0) + (next() - 0.5) * 0.12
      const [cx, cz] = trunk((peak + foot) / 2)
      const normal = (bend: number) => out.clone().addScaledVector(UP, 0.75).addScaledVector(side, bend)
      const corners: Corner[] = []
      const faces: number[] = []
      // The rib falls and then rises again on the tip.
      const rib = (t: number) => {
        const y = peak + (foot - peak) * sin(t * PI * 0.56) + 0.12 * r * t ** 4
        return v(cx + out.x * reach * (0.12 + 0.88 * t), y, cz + out.z * reach * (0.12 + 0.88 * t))
      }
      for (let s = 0; s < steps; s++) {
        const [t, u] = [s / steps, (s + 1) / steps]
        // Large before the end, then a point.
        const half = (wide / 2) * (isFar ? [1.25, 0.95][s]! : [0.7, 1.1, 1.25, 0.72][s]!)
        const [near, far] = [rib(t), rib(u)]
        const tone = (k: number) => shade(colors, light + k)
        // Each step is a tooth on both sides, that points outwards and down.
        const drop = 0.3 * half + 0.02
        const at = corners.length
        corners.push(
          [near, normal(0), tone(-0.3 + 0.5 * t ** 1.5)],
          [far, normal(0), tone(-0.3 + 0.5 * u ** 1.5 + (s === steps - 1 ? 0.16 : 0))],
          [mix(near.clone().lerp(far, 0.6), side, half, UP, -drop), normal(0.5), tone(-0.12 + 0.5 * u ** 1.5)],
          [mix(near.clone().lerp(far, 0.6), side, -half, UP, -drop), normal(-0.5), tone(-0.2 + 0.5 * u ** 1.5)],
        )
        faces.push(at, at + 1, at + 3, at, at + 2, at + 1)
        // Closes the gap between a tooth and the one before.
        if (s) faces.push(at, at + 3, at - 1, at, at - 2, at + 2)
      }
      to.add(corners, faces)
    }
  })
  // The tip of the tree.
  const [tx, tz] = trunk(top)
  const tall = (top - bottom) * 0.045
  for (let i = 0; i < 6; i++) {
    const angle = (i / 6) * 2 * PI
    const n = v(cos(angle), 0.6, sin(angle))
    leaf(to, {
      from: v(tx, top + tall * 0.6, tz), way: v(cos(angle) * 0.36, -1, sin(angle) * 0.36), face: n, long: tall * 3.4, wide: tall * 0.85, fall: 0,
      light: [0.9, 0.62, 0.7], tint: colors, normal: n,
    }, true)
  }
}
const at3 = ([x, z]: readonly [number, number], y: number) => [x, y, z] as const

export interface Blade {
  from: Vector3
  /** Towards which side it bends, in radians. */
  angle: number
  tall: number
  wide: number
  /** How far the tip goes, as a share of the height. */
  bend: number
  tint: Tint
  light?: number
}

/** A blade of grass, or a stem: seen from both sides. */
export function blade(to: Leaves, { from, angle, tall, wide, bend, tint: colors, light = 0 }: Blade): Vector3 {
  const out = v(cos(angle), 0, sin(angle))
  const side = v(-sin(angle), 0, cos(angle))
  const normal = (k: number) => UP.clone().multiplyScalar(1).addScaledVector(out, 0.35).addScaledVector(side, k)
  const at = (t: number, half: number) => mix(from, out, bend * tall * t * t, UP, tall * (t - 0.28 * bend * t * t), side, half)
  const [low, middle, high] = [shade(colors, light + 0.08), shade(colors, light + 0.45), shade(colors, light + 0.92)]
  const tip = at(1, 0)
  to.add([
    [at(0, -wide * 0.36), normal(-0.3), low], [at(0, wide * 0.36), normal(0.3), low],
    [at(0.5, -wide / 2), normal(-0.3), middle], [at(0.5, wide / 2), normal(0.3), middle],
    [tip, normal(0), high],
  ], [0, 1, 3, 0, 3, 2, 2, 3, 4], true)
  return tip
}

/** A flower that looks towards `face`: petals around a round heart. */
export function flower(to: Leaves, at: Vector3, face: Vector3, r: number, petals: number, colors: Tint, heart: Tint, cup = 0.25): void {
  const n = face.clone().normalize()
  const a = (abs(n.y) > 0.9 ? v(1, 0, 0) : UP.clone()).cross(n).normalize()
  const b = n.clone().cross(a)
  for (let i = 0; i < petals; i++) {
    const angle = (i / petals) * 2 * PI
    const way = a.clone().multiplyScalar(cos(angle)).addScaledVector(b, sin(angle)).addScaledVector(n, cup)
    leaf(to, {
      from: at, way, face: n, long: r, wide: (r * 5.6) / petals, fall: 0.2, light: [0.12, 0.6, 0.95],
      tint: colors, normal: n.clone().addScaledVector(UP, 0.5).addScaledVector(way, 0.2), isDouble: false,
    }, true)
  }
  const ringOf = Array.from({ length: 5 }, (_, i): Corner => {
    const angle = (i / 5) * 2 * PI
    return [mix(at, a, cos(angle) * r * 0.32, b, sin(angle) * r * 0.32, n, r * 0.12), n, shade(heart, 0.35)]
  })
  to.add([[mix(at, n, r * 0.3, a, 0), n, shade(heart, 1)], ...ringOf], ringOf.flatMap((_, i) => [0, 1 + i, 1 + ((i + 1) % 5)]))
}
