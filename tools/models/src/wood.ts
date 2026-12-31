import { CatmullRomCurve3, Vector3 } from 'three'
import { AMBER, blend, clamp, paint, rgb, scale, step, tones, type Rgb, type Tones } from './materials.ts'
import { cracks, layers, noise } from './noise.ts'
import type { Material } from './sculpture.ts'
import { Solid } from './solid.ts'

/** Trunks, roots and branches that melt together, and the bark that follows them. */

export type Joint = readonly [x: number, y: number, z: number, r: number]

/** A smooth line through the joints. */
function smooth(joints: readonly Joint[], steps: number): Joint[] {
  const line = new CatmullRomCurve3(joints.map(([x, y, z]) => new Vector3(x, y, z)), false, 'centripetal')
  return Array.from({ length: (joints.length - 1) * steps + 1 }, (_, i) => {
    const at = i / steps
    const from = Math.min(joints.length - 2, Math.floor(at))
    const { x, y, z } = line.getPoint(at / (joints.length - 1))
    return [x, y, z, joints[from]![3] + (joints[from + 1]![3] - joints[from]![3]) * (at - from)] as const
  })
}

/** Where a point is on the wood. */
export interface Grain {
  /** Which way it looks from the middle of the limb. */
  x: number
  y: number
  z: number
  /** From the start of the limb, and how thick this is. */
  along: number
  r: number
}

/** Numbers for each limb, and side of the cubes in which the limbs are searched. */
const SIZE = 9
const CELL = 0.03

export class Wood {
  /** Start, way, squared length, radii and distance along, for each limb. */
  private readonly limbs: Float64Array
  private readonly cells = new Map<number, Float64Array>()
  readonly solid: Solid

  /** `scale` is how many times smaller than the joints it is sculpted. */
  constructor(lines: readonly (readonly Joint[])[], { scale: small = 1, steps = 3, lumps = 0.1, seed = 0 } = {}) {
    const limbs: number[] = []
    const [low, high] = [new Vector3(9, 9, 9), new Vector3(-9, -9, -9)]
    for (const line of lines) {
      const joints = smooth(line, steps).map((joint) => joint.map((a) => a / small) as unknown as Joint)
      let along = 0
      joints.forEach(([x, y, z, r], i) => {
        low.min(new Vector3(x - r, y - r, z - r))
        high.max(new Vector3(x + r, y + r, z + r))
        const to = joints[i + 1]
        if (!to) return
        const [a, b, c] = [to[0] - x, to[1] - y, to[2] - z]
        limbs.push(x, y, z, a, b, c, r, to[3] - r, along)
        along += Math.hypot(a, b, c)
      })
    }
    this.limbs = Float64Array.from(limbs)
    const middle = low.clone().add(high).multiplyScalar(0.5)
    this.solid = new Solid((x, y, z) => {
      const all = this.near(x, y, z)
      let best = 9
      let thick = 0.01
      for (let i = 0; i < all.length; i += SIZE) {
        const [px, py, pz] = [x - all[i]!, y - all[i + 1]!, z - all[i + 2]!]
        const [a, b, c] = [all[i + 3]!, all[i + 4]!, all[i + 5]!]
        const t = Math.max(0, Math.min(1, (px * a + py * b + pz * c) / (a * a + b * b + c * c)))
        const r = all[i + 6]! + all[i + 7]! * t
        const d = Math.sqrt((px - a * t) ** 2 + (py - b * t) ** 2 + (pz - c * t) ** 2) - r
        // Thick limbs melt more than twigs.
        const k = Math.min(r, thick) * 0.9 + 0.004
        const h = Math.max(k - Math.abs(best - d), 0) / k
        if (d < best) thick = r
        best = Math.min(best, d) - h * h * k * 0.25
      }
      return best > 0.06 ? best - 0.012 : best - lumps * Math.min(0.1, thick) * noise(x * 13, y * 8, z * 13, seed)
    }, low.distanceTo(high) / 2 + 0.02, middle.x, middle.y, middle.z)
  }

  /** The limbs that count around a point: a tree has a hundred, a point needs five. */
  private near(x: number, y: number, z: number): Float64Array {
    const [i, j, k] = [Math.floor(x / CELL), Math.floor(y / CELL), Math.floor(z / CELL)]
    const key = i + 512 + 1024 * (j + 512 + 1024 * (k + 512))
    let cell = this.cells.get(key)
    if (!cell) {
      const [a, b, c] = [(i + 0.5) * CELL, (j + 0.5) * CELL, (k + 0.5) * CELL]
      const all = this.limbs
      const far: number[] = []
      for (let at = 0; at < all.length; at += SIZE) {
        const [px, py, pz, wx, wy, wz] = [a - all[at]!, b - all[at + 1]!, c - all[at + 2]!, all[at + 3]!, all[at + 4]!, all[at + 5]!]
        const t = Math.max(0, Math.min(1, (px * wx + py * wy + pz * wz) / (wx * wx + wy * wy + wz * wz)))
        far.push(Math.hypot(px - wx * t, py - wy * t, pz - wz * t) - all[at + 6]! - all[at + 7]! * t)
      }
      // Half a cell on each side, and the room in which two limbs melt.
      const reach = Math.min(...far) + CELL * 2 + 0.1
      cell = Float64Array.from(far.flatMap((d, at) => (d < reach ? [...all.subarray(at * SIZE, at * SIZE + SIZE)] : [])))
      this.cells.set(key, cell)
    }
    return cell
  }

  grain(x: number, y: number, z: number): Grain {
    const all = this.near(x, y, z)
    let [best, at, share] = [9, 0, 0]
    for (let i = 0; i < all.length; i += SIZE) {
      const [px, py, pz] = [x - all[i]!, y - all[i + 1]!, z - all[i + 2]!]
      const [a, b, c] = [all[i + 3]!, all[i + 4]!, all[i + 5]!]
      const t = Math.max(0, Math.min(1, (px * a + py * b + pz * c) / (a * a + b * b + c * c)))
      const d = Math.hypot(px - a * t, py - b * t, pz - c * t) - all[i + 6]! - all[i + 7]! * t
      if (d < best) [best, at, share] = [d, i, t]
    }
    const [i, j, k] = [
      x - all[at]! - all[at + 3]! * share, y - all[at + 1]! - all[at + 4]! * share, z - all[at + 2]! - all[at + 5]! * share,
    ]
    const long = Math.hypot(i, j, k) || 1
    return {
      x: i / long, y: j / long, z: k / long,
      along: all[at + 8]! + share * Math.hypot(all[at + 3]!, all[at + 4]!, all[at + 5]!),
      r: all[at + 6]! + all[at + 7]! * share,
    }
  }
}

export const OAK_BARK = tones(0x2a1524, 0x7a4630, 0xd8985a)
export const PINE_BARK = tones(0x27121f, 0x6e382b, 0xc27a4c)
export const WHITE_BARK = tones(0x5e5474, 0xcfc6c4, 0xfffbe6)
export const BURNT_BARK = tones(0x140e1c, 0x3c303a, 0x927a74)

export interface Bark {
  /** Turns of the plates around the limb, for each metre. */
  twist?: number
  /** Plates around a limb as thick as one unit. */
  plates?: number
  /** Between these heights the shade of the crown gets darker. */
  under?: readonly [low: number, high: number]
  moss?: number
  /** Light in the cracks, where a fire is still alive. */
  isLit?: boolean
  seed?: number
}

const MOSS: readonly [Rgb, Rgb] = [rgb(0x254b34), rgb(0x7a9838)]

/** Long plates of bark, one beside the other. */
export function bark(wood: Wood, colors: Tones, { twist = 0, plates = 17, under, moss = 0, isLit = false, seed = 0 }: Bark = {}): Material {
  /** 0 in the cracks between the plates. */
  const split = (x: number, y: number, z: number) => {
    const g = wood.grain(x, y, z)
    const k = Math.max(0.55, Math.min(1.9, g.r * plates))
    const turn = g.along * twist
    const [a, c] = [g.x * Math.cos(turn) - g.z * Math.sin(turn), g.x * Math.sin(turn) + g.z * Math.cos(turn)]
    const wave = noise(a * 2, g.along * 9, c * 2, seed + 3) * 0.35
    return cracks(a * k + wave, g.along * 5.5 + g.y * k * 0.5, c * k, seed + 20)
  }
  /** In few places, and hardly ever on the thin branches. */
  const alive = (x: number, y: number, z: number) => step(0.2, 0.55, noise(x * 5, y * 4, z * 5, seed + 60) - Math.max(0, y - 0.6) * 0.5)
  return {
    relief: (x, y, z) => 0.0015 - 0.0062 * (1 - step(0.03, 0.2, split(x, y, z))) + 0.0014 * noise(x * 60, y * 18, z * 60, seed),
    paint(place) {
      const { x, y, z, up, edge, tall } = place
      const crack = split(x, y, z)
      let color = paint(colors, place, 1.1)
      color = blend(color, colors[2], step(0.3, 0.62, crack) * 0.24)
      color = blend(color, scale(colors[0], 0.7), (1 - step(0.02, 0.15, crack)) * 0.8)
      if (moss) {
        const patch = step(0.02, 0.2, layers(x * 9, y * 7, z * 9, 2, seed + 71) + up * 0.45 - tall * 0.6 + moss - 0.5)
        color = blend(color, blend(MOSS[0], MOSS[1], clamp(0.3 + up * 0.6 + edge)), patch * 0.8)
      }
      // The crown takes the light away, and what is left is colder.
      if (under) color = blend(color, scale(colors[0], 0.55), step(under[0], under[1], tall) * 0.75)
      if (!isLit) return { color, rough: 0.88, metal: 0 }
      const fire = alive(x, y, z)
      const core = (1 - step(0.035, 0.09, crack)) * fire
      const halo = (1 - step(0.06, 0.34, crack)) * fire
      const light = blend(AMBER[1], AMBER[2], 1 - step(0, 0.05, crack))
      const glow = blend(scale(AMBER[0], halo * 0.3), light, core)
      return { color: blend(blend(color, AMBER[0], halo * 0.4), light, core), rough: 0.9, metal: 0, glow }
    },
  }
}

/** White paper with black marks that go around the limb. */
export function paper(wood: Wood, under: readonly [low: number, high: number], seed = 0): Material {
  const mark = (x: number, y: number, z: number) => {
    const g = wood.grain(x, y, z)
    const row = Math.floor(g.along * 17)
    const shift = noise(row * 3.7, 5, 0, seed)
    // An eye: long around, thin along.
    const across = (g.along * 17 - row - 0.5 - shift * 0.25) * 2
    const around = noise(g.x * 1.3 + row * 5.1, 9, g.z * 1.3, seed + 4) * 1.5 - 0.12
    return around - Math.abs(across) * 0.95
  }
  return {
    relief: (x, y, z) => 0.0012 * noise(x * 30, y * 30, z * 30, seed) - 0.004 * step(-0.02, 0.12, mark(x, y, z)),
    paint(place) {
      const { x, y, z, tall } = place
      let color = paint(WHITE_BARK, place, 0.95)
      const dark = step(-0.04, 0.1, mark(x, y, z))
      color = blend(color, rgb(0xb98a6a), step(-0.3, -0.04, mark(x, y, z)) * 0.35)
      color = blend(color, rgb(0x2a2032), dark * 0.9)
      // Dark and rough where it leaves the ground.
      const foot = 1 - step(0.02, 0.3, tall + noise(x * 16, y * 6, z * 16, seed + 8) * 0.12)
      color = blend(color, paint(OAK_BARK, place), foot * 0.65)
      color = blend(color, scale(WHITE_BARK[0], 0.62), step(under[0], under[1], tall) * 0.6)
      return { color, rough: 0.8, metal: 0 }
    },
  }
}

/** The rings of a trunk that was cut, around y. */
export const rings: Material = {
  relief: (x, _, z) => 0.0016 * Math.sin((Math.hypot(x, z) + noise(x * 6, 1, z * 6, 7) * 0.02) * 260),
  paint(place) {
    const { x, z, edge } = place
    const far = Math.hypot(x, z) + noise(x * 6, 1, z * 6, 7) * 0.02
    const line = 0.5 + 0.5 * Math.sin(far * 260)
    const split = Math.abs(noise(Math.atan2(x, z) * 2.4, 3, 0, 9))
    let color = blend(rgb(0xa86a35), rgb(0xf0c27a), 0.35 + line * 0.4 + edge * 0.4)
    color = blend(color, rgb(0x6b3520), (1 - step(0.02, 0.07, split)) * step(0.03, 0.08, far) * 0.8)
    return { color, rough: 0.8, metal: 0 }
  },
}
