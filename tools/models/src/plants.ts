import { Vector3 } from 'three'
import { blade, crown, flower, leaf, Leaves, tint, type Clump, type Tint } from './foliage.ts'
import { blend, paint, rgb, step, tones } from './materials.ts'
import type { Model } from './models.ts'
import { dice, noise } from './noise.ts'
import { Piece, type Material } from './sculpture.ts'
import { egg, trail, type Solid } from './solid.ts'

/** Small plants, in metres. All but the mushrooms are only leaves. */

const BUSH = tint(0x0a2c33, 0x2b6b34, 0x93b93c)
const BUSH_WARM = tint(0x173330, 0x4d7c2b, 0xb9c447)
const DEEP = tint(0x0b2438, 0x1f5a48, 0x6fae58)
const FERN = tint(0x0e3a30, 0x3a8536, 0xb0d04a)
const GRASS = tint(0x1a4a30, 0x4a8a34, 0xb8d050)
const DRY = tint(0x3a4a2a, 0x8a9438, 0xe6d868)
const BERRY = tint(0x5c0a2a, 0xd42a2e, 0xff9a70)
const RED = tint(0x7a1236, 0xe03848, 0xffa08a)
const BLUE = tint(0x2a2c8a, 0x5a78e6, 0xc0dcff)
const WHITE = tint(0x8a7ab0, 0xeadff0, 0xffffff)
const SUN = tint(0xa04a08, 0xf6b020, 0xfff2a0)

/** Half the turn that spreads things most evenly. */
const GOLDEN = 2.39996
const at = (angle: number, far: number, y = 0) => new Vector3(Math.cos(angle) * far, y, Math.sin(angle) * far)

const plant = (grow: (to: Leaves) => void): Model => ({
  sculpt: () => [],
  leaves() {
    const to = new Leaves()
    grow(to)
    return to
  },
  triangles: 0, far: 0, size: 0, teams: 1,
})

function bush(to: Leaves, clumps: readonly Clump[], colors: Tint, other: Tint, seed: number, triangles: number): void {
  crown(to, { clumps, tint: colors, other, slim: 0.58, lift: 0.62, thick: 2, seed }, triangles, true)
}

/** Berries: four faces each, on the side of the light. */
function berries(to: Leaves, clumps: readonly Clump[], count: number, seed: number): void {
  const next = dice(seed)
  for (let i = 0; i < count; i++) {
    const [x, y, z, r, tall = r] = clumps[i % clumps.length]!
    const angle = i * GOLDEN + next()
    const up = 0.25 + next() * 0.6
    const flat = Math.sqrt(1 - up * up)
    const n = new Vector3(Math.cos(angle) * flat, up, Math.sin(angle) * flat)
    const side = new Vector3(-Math.sin(angle), 0.5, Math.cos(angle)).multiplyScalar(0.05)
    const skin = new Vector3(x + n.x * r * 1.12, y + n.y * tall * 1.12, z + n.z * r * 1.12)
    flower(to, skin, n, 0.11, 0, BERRY, BERRY)
    flower(to, skin.add(side), n, 0.09, 0, BERRY, BERRY)
  }
}

function fern(to: Leaves): void {
  const next = dice(3)
  for (let i = 0; i < 11; i++) {
    const isInner = i >= 7
    const angle = isInner ? ((i - 7) / 4) * 2 * Math.PI + 0.5 : ((i + (next() - 0.5) * 0.4) / 7) * 2 * Math.PI
    const long = (isInner ? 0.38 : 0.5) * (0.88 + next() * 0.2)
    const tall = (isInner ? 0.62 : 0.44) * (0.9 + next() * 0.2)
    const out = at(angle, 1)
    const side = new Vector3(-out.z, 0, out.x)
    // It rises, and falls again on the tip.
    const rib = (t: number) => out.clone().multiplyScalar(0.03 + long * t).setY(tall * Math.sin(Math.min(1, t * 1.05) * 2.25) * (1 - 0.1 * t))
    const steps = isInner ? 7 : 10
    for (let s = 0; s < steps; s++) {
      const t = (s + 0.7) / steps
      const [from, to2] = [rib(t - 0.5 / steps), rib(t + 0.5 / steps)]
      const way = to2.clone().sub(from).normalize()
      const face = side.clone().cross(way).negate()
      if (face.y < 0) face.negate()
      const wide = 0.19 * Math.sin(Math.min(1, 0.22 + t * 0.92) * Math.PI) ** 0.8 + 0.035
      const light = (isInner ? 0.2 : 0.04) + t * 0.42
      for (const k of [1, -1]) {
        leaf(to, {
          from: rib(t - 0.35 / steps), way: side.clone().multiplyScalar(k).addScaledVector(way, 0.62).addScaledVector(face, 0.12), face,
          long: wide, wide: (long / steps) * 1.7, fall: 0.22, light: [light - 0.1, light + 0.05, light + 0.28],
          tint: FERN, normal: face.clone().addScaledVector(new Vector3(0, 1, 0), 0.6).addScaledVector(side, k * 0.25),
        }, true)
      }
    }
    const tip = rib(0.94)
    leaf(to, { from: tip, way: rib(1).sub(rib(0.9)), face: out.clone().setY(1.2), long: 0.09, wide: 0.05, light: [0.5, 0.7, 0.95], tint: FERN, normal: out.clone().setY(1.4) }, true)
  }
}

/** Blades that open like a fountain, tall in the middle. */
function tuft(to: Leaves, count: number, reach: number, tall: number, colors: Tint, seed: number, x = 0, z = 0): void {
  const next = dice(seed)
  for (let i = 0; i < count; i++) {
    const far = Math.sqrt((i + 0.5) / count)
    const angle = i * GOLDEN + (next() - 0.5) * 0.5
    const from = at(angle, far * reach * 0.42)
    blade(to, {
      from: from.add(new Vector3(x, 0, z)), angle: angle + (next() - 0.5) * 0.8, tall: tall * (1.1 - far * 0.45) * (0.8 + next() * 0.35),
      wide: 0.05 + next() * 0.018, bend: 0.25 + far * 0.75, tint: colors, light: (1 - far) * 0.12 + (next() - 0.5) * 0.12,
    })
  }
}

interface Bloom { x: number; z: number; tall: number; r: number }
function bed(to: Leaves, blooms: readonly Bloom[], petals: number, colors: readonly Tint[], heart: Tint, seed: number): void {
  const next = dice(seed)
  tuft(to, 13, 0.55, 0.2, GRASS, seed)
  blooms.forEach(({ x, z, tall, r }, i) => {
    const angle = Math.atan2(z, x)
    const tip = blade(to, { from: new Vector3(x * 0.6, 0, z * 0.6), angle, tall, wide: 0.022, bend: 0.28, tint: GRASS, light: -0.1 })
    const face = new Vector3(Math.cos(angle) * 0.55 + (next() - 0.5) * 0.3, 1, Math.sin(angle) * 0.55 + (next() - 0.5) * 0.3)
    flower(to, tip, face, r, petals, colors[i % colors.length]!, heart, 0.2)
  })
}

const CAP = tones(0x4a0a22, 0xc42a22, 0xff9058)
const STEM = tones(0x6a5570, 0xd8c6a4, 0xfff6dc)
/** Red with white spots, that sit on it like drops. */
const cap = (seed: number, r: number): Material => {
  const spot = (x: number, y: number, z: number) => {
    let best = 9
    const next = dice(seed)
    for (let i = 0; i < 9; i++) {
      const up = 0.95 - i * 0.085
      const flat = Math.sqrt(1 - up * up)
      const angle = i * GOLDEN + next()
      const size = r * (0.13 + next() * 0.1)
      best = Math.min(best, Math.hypot(x - Math.cos(angle) * flat * r, y - up * r * 0.72, z - Math.sin(angle) * flat * r) - size)
    }
    return best
  }
  return {
    relief: (x, y, z) => 0.005 * (1 - step(-0.012, 0.004, spot(x, y, z))),
    paint(place) {
      const { x, y, z } = place
      const color = blend(paint(CAP, { ...place, tall: 0.6 + place.tall }, 1.1), paint(STEM, { ...place, tall: 1 }), 1 - step(-0.006, 0.004, spot(x, y, z)))
      return { color, rough: 0.45, metal: 0 }
    },
  }
}
const flesh: Material = {
  relief: (x, y, z) => 0.0015 * noise(x * 40, y * 8, z * 40, 3),
  paint: (place) => ({ color: blend(paint(STEM, { ...place, tall: 0.5 + place.tall }), rgb(0x6a4a50), step(0.2, -0.6, place.up) * 0.4), rough: 0.7, metal: 0 }),
}

/** Three times as large as in the game. */
function mushrooms(): Piece[] {
  const piece = new Piece(0.0095)
  for (const [x, z, tall, r, lean, seed] of [
    [-0.06, -0.04, 0.68, 0.33, -6, 1], [0.36, 0.2, 0.42, 0.23, 12, 2], [-0.38, 0.3, 0.3, 0.18, -14, 3], [0.16, 0.46, 0.2, 0.125, 8, 4], [0.3, -0.34, 0.24, 0.14, 12, 5],
  ] as const) {
    const turn = (solid: Solid) => solid.turn(lean * 0.6, 0, -lean).at(x, 0, z)
    piece.put(turn(trail([[0, -0.04, 0, r * 0.36], [0, tall * 0.3, 0, r * 0.25], [0, tall * 0.95, 0, r * 0.22]], 0.03)), flesh, 'plant')
    const top = egg(r, r * 0.72, r).cut(egg(r * 1.05, r * 0.42, r * 1.05).at(0, -r * 0.34, 0), 0.02)
    const material = cap(seed, r)
    // The spots are drawn around the middle of the cap.
    const moved: Material = {
      relief: (a, b, c) => material.relief!(a - x, b - tall, c - z),
      paint: (place) => material.paint({ ...place, x: place.x - x, y: place.y - tall, z: place.z - z }),
    }
    piece.put(top.turn(lean * 0.6, 0, -lean).at(x, tall, z), moved, 'plant')
    piece.put(egg(r * 0.86, r * 0.12, r * 0.86).turn(lean * 0.6, 0, -lean).at(x, tall + r * 0.08, z), flesh, 'plant')
  }
  return [piece]
}

const ROUND: readonly Clump[] = [[-0.13, 0.3, 0.09, 0.26, 0.24], [0.17, 0.28, 0.05, 0.24, 0.22], [0.02, 0.48, -0.05, 0.24, 0.22], [0.0, 0.25, -0.2, 0.22, 0.19]]
const WIDE: readonly Clump[] = [[-0.2, 0.27, 0.0, 0.22, 0.21], [0.18, 0.33, -0.05, 0.25, 0.24], [0.0, 0.28, 0.2, 0.23, 0.21], [-0.03, 0.4, -0.1, 0.23, 0.21]]

export const PLANTS: Record<string, Model> = {
  'bush-1': plant((to) => bush(to, ROUND, BUSH, BUSH_WARM, 1, 500)),
  'bush-2': plant((to) => {
    bush(to, WIDE, DEEP, DEEP, 2, 430)
    berries(to, WIDE, 7, 4)
  }),
  fern: plant(fern),
  'grass-1': plant((to) => tuft(to, 26, 0.45, 0.33, GRASS, 1)),
  'grass-2': plant((to) => {
    tuft(to, 14, 0.32, 0.38, DRY, 2, -0.07, 0.04)
    tuft(to, 10, 0.3, 0.25, GRASS, 5, 0.13, -0.08)
  }),
  'flowers-1': plant((to) => bed(to, [
    { x: 0, z: 0.02, tall: 0.38, r: 0.105 }, { x: 0.3, z: 0.12, tall: 0.3, r: 0.09 }, { x: -0.26, z: 0.2, tall: 0.31, r: 0.095 },
    { x: -0.18, z: -0.26, tall: 0.28, r: 0.09 }, { x: 0.2, z: -0.26, tall: 0.34, r: 0.095 }, { x: 0.04, z: 0.36, tall: 0.24, r: 0.08 },
  ], 6, [RED, WHITE, RED], SUN, 1)),
  'flowers-2': plant((to) => bed(to, [
    { x: 0.04, z: 0, tall: 0.36, r: 0.1 }, { x: 0.28, z: 0.2, tall: 0.28, r: 0.085 }, { x: -0.3, z: 0.08, tall: 0.33, r: 0.095 },
    { x: -0.1, z: 0.32, tall: 0.26, r: 0.085 }, { x: 0.24, z: -0.24, tall: 0.31, r: 0.09 }, { x: -0.16, z: -0.3, tall: 0.24, r: 0.08 },
  ], 5, [BLUE, BLUE, SUN], SUN, 2)),
  mushrooms: { sculpt: mushrooms, triangles: 480, far: 0, size: 256, teams: 1, scale: 0.42, isGrounded: true, shell: 0.045 },
}
