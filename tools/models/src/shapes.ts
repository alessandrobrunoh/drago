import { Matrix4, Vector3 } from 'three'
import { noise } from './noise.ts'
import { move, spin } from './parts.ts'
import { Piece, type Material } from './sculpture.ts'
import { box, cone, limb, ring, rock, Solid, trail } from './solid.ts'
import { black, BEAM, brass, GREY, rocky, timber, type Rows } from './surfaces.ts'

/** Shapes of buildings and furniture: crooked, with thick edges. */

export type Spot = readonly [number, number, number]

/** What does not move: a piece without bones, and a place where everything goes. */
export class Site {
  readonly piece: Piece
  private readonly base: Matrix4 | undefined

  constructor(piece: Piece, base?: Matrix4) {
    this.piece = piece
    this.base = base
  }

  put(solid: Solid, material: Material, frame?: Matrix4): this {
    const at = this.base && frame ? this.base.clone().multiply(frame) : (frame ?? this.base)
    this.piece.put(solid, material, [], at)
    return this
  }

  /** The same site seen from another place. */
  from(frame: Matrix4): Site {
    return new Site(this.piece, this.base ? this.base.clone().multiply(frame) : frame)
  }
}

export const at = (x: number, y: number, z: number, turn = 0, tilt = 0, roll = 0) => move(x, y, z).multiply(spin(tilt, turn, roll))

/** A frame that goes along y from a point to another, with x as level as it can be. */
export function between(from: Spot, to: Spot): { frame: Matrix4; long: number } {
  const [a, b] = [new Vector3(...from), new Vector3(...to)]
  const up = b.clone().sub(a)
  const long = up.length()
  up.divideScalar(long)
  const side = Math.abs(up.z) > 0.9 ? new Vector3(1, 0, 0) : new Vector3(0, 0, 1)
  const x = up.clone().cross(side).normalize()
  return { frame: new Matrix4().makeBasis(x, up, x.clone().cross(up)).setPosition(a), long }
}

/** A squared trunk from a point to another, never quite straight. */
export function beam(site: Site, from: Spot, to: Spot, wide: number, deep: number, material: Material, seed = 1, round = 0.012): void {
  const { frame, long } = between(from, to)
  const solid = box(wide / 2, long / 2, deep / 2, Math.min(round, wide * 0.4, deep * 0.4)).at(0, long / 2, 0)
    .bend((x, y, z) => {
      const thick = 1 + 0.12 * noise(y * 7, 3, 0, seed)
      return [(x + 0.1 * wide * noise(y * 5, 1, 0, seed)) * thick, y, (z + 0.1 * deep * noise(y * 5, 2, 0, seed)) * thick]
    }, 0.85, 0.01)
  site.put(solid, material, frame)
}

/** A round pole or a rope, straight. */
export function pole(site: Site, from: Spot, to: Spot, ra: number, rb: number, material: Material): void {
  const { frame, long } = between(from, to)
  site.put(limb([0, 0, 0], [0, long, 0], ra, rb), material, frame)
}

/** Something that hangs between two points, lower in the middle. */
export function hang(from: Spot, to: Spot, low: number, r: number, parts = 6): Solid {
  return trail(Array.from({ length: parts + 1 }, (_, i) => {
    const t = i / parts
    return [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t - low * 4 * t * (1 - t), from[2] + (to[2] - from[2]) * t, r] as const
  }), r * 0.6)
}

/** A slope covered with tiles, that goes up along y from zero. The ends of the ridge rise by `sag`. */
export function tiles(half: number, count: number, rows: Rows, thick: number, sag: number): Solid {
  const { wide, tall, seed } = rows
  const long = count * tall
  // Each tile is thrown once: its middle, its half width and how crooked it is.
  const made = Array.from({ length: count }, (_, row) => {
    const shift = (row & 1) * 0.5 + 0.12 * noise(row, 2, 0, seed)
    const row0 = []
    for (let i = Math.floor(-half / wide + shift); i <= Math.floor(half / wide + shift); i++) {
      const [low, high] = [Math.max(-half, (i - shift) * wide), Math.min(half, (i + 1 - shift) * wide)]
      if (high - low < wide * 0.15) continue
      row0.push({ x: (low + high) / 2, w: (high - low) / 2 - 0.004, y: (row + 0.42 + 0.07 * noise(i, row, 5, seed)) * tall, lean: noise(i, row, 6, seed) })
    }
    return row0
  })
  const r = Math.min(0.009, thick * 0.4)
  return new Solid((x, y, z0) => {
    const z = z0 - sag * (x / half) ** 2
    const [ax, ay, az] = [Math.abs(x) - half, Math.abs(y - long / 2) - long / 2, Math.abs(z)]
    // Far from the slope, the tiles do not matter one by one.
    const far = Math.max(ax, ay - tall * 0.2, az - thick * 2.2)
    if (far > 0.02) return far * 0.85
    let best = 9
    const near = Math.floor(y / tall + 0.1)
    for (let row = Math.max(0, near - 1); row <= Math.min(count - 1, near + 1); row++) {
      for (const tile of made[row]!) {
        if (Math.abs(x - tile.x) > wide * 1.3) continue
        const v = y - tile.y
        const u = x - tile.x + v * 0.06 * tile.lean
        // Each one lies on the row below.
        const w = z - thick * (0.75 + 0.25 * tile.lean) + v * (thick * 1.1 / tall)
        const [a, b, c] = [Math.abs(u) - tile.w + r, Math.abs(v) - tall * 0.57 + r, Math.abs(w) - thick * 0.55 + r]
        const [i, j, k] = [Math.max(a, 0), Math.max(b, 0), Math.max(c, 0)]
        best = Math.min(best, Math.sqrt(i * i + j * j + k * k) + Math.min(Math.max(a, b, c), 0) - r)
      }
    }
    // What is under the tiles.
    const under = Math.max(ax + 0.01, ay, Math.abs(z + thick * 0.5) - thick)
    return Math.min(best, under) * 0.85
  }, Math.hypot(half, long / 2) + 0.08, 0, long / 2, 0)
}

/** Straw in thick layers, one on the other, with torn edges. */
export function thatch(half: number, long: number, count: number, thick: number, sag: number, seed: number): Solid {
  const tall = long / count
  return new Solid((x, y, z0) => {
    const z = z0 - sag * (x / half) ** 2
    const far = Math.max(Math.abs(x) - half - 0.012, Math.abs(y - long / 2) - long / 2 - 0.08, Math.abs(z) - thick * 2.3)
    if (far > 0.02) return far * 0.72
    let best = 9
    const near = Math.max(0,Math.min(count - 1, Math.floor(y / tall + 0.25)))
    for (let row = Math.max(0, near - 1); row <= Math.min(count - 1, near + 1); row++) {
      const low = row * tall - tall * 0.25 + 0.03 * noise(x * 13, row, 0, seed) + 0.016 * noise(x * 34, row, 1, seed)
      const high = (row + 1) * tall + 0.03
      const v = Math.max(low - y, y - high)
      const w = Math.abs(z - thick * (0.55 + 0.75 * Math.max(0, 1 - (y - low) / (tall * 1.1)))) - thick * 0.75
      const [a, b, c] = [Math.abs(x) - half - 0.012 * noise(y * 20, row, 2, seed), v, w]
      const r = thick * 0.5
      best = Math.min(best, Math.hypot(Math.max(a + r, 0), Math.max(b + r, 0), Math.max(c + r, 0)) + Math.min(Math.max(a, b, c) + r, 0) - r)
    }
    return best * 0.72
  }, Math.hypot(half, long / 2) + 0.1, 0, long / 2, 0)
}

/** The frame of the slope of a roof, from its eave up to the ridge along z. */
export function slope(side: 1 | -1, x: number, eave: number, ridge: number): { frame: Matrix4; long: number } {
  const long = Math.hypot(x, ridge - eave)
  const up = new Vector3((-side * x) / long, (ridge - eave) / long, 0)
  const out = new Vector3((side * (ridge - eave)) / long, x / long, 0)
  return { frame: new Matrix4().makeBasis(up.clone().cross(out), up, out).setPosition(side * x, eave, 0), long }
}

/** The body of a house: walls, and the gable under a roof with the ridge along z. */
export function gable(half: number, deep: number, low: number, ridge: number, steep: number): Solid {
  const k = 1 / Math.hypot(1, steep)
  return new Solid((x, y, z) =>
    Math.max(Math.abs(z) - deep, Math.abs(x) - half, low - y, (y - ridge + Math.abs(x) * steep) * k),
  Math.hypot(half, (ridge - low) / 2, deep), 0, (ridge + low) / 2, 0)
}

/** An opening with a round top: `w` half wide, `h` tall, from zero up. */
export function arch(w: number, h: number, deep: number): Solid {
  return new Solid((x, y, z) => {
    const over = y - (h - w)
    const side = over > 0 ? Math.hypot(x, over) - w : Math.abs(x) - w
    return Math.max(side, -y, Math.abs(z) - deep)
  }, Math.hypot(w, h / 2, deep), 0, h / 2, 0)
}

/** Stones around an arch, each cut on its own. */
export function archStones(site: Site, w: number, h: number, thick: number, deep: number, material: Material, seed: number, sides = 3, over = 5): void {
  const straight = h - w
  for (const side of [1, -1]) {
    for (let i = 0; i < sides; i++) {
      const tall = straight / sides
      const out = thick * (0.5 + 0.09 * noise(i, side, 0, seed))
      site.put(box(out, tall / 2 - 0.002, deep, 0.012), material, at(side * (w + thick * 0.45), tall * (i + 0.5), 0, 0, 0, 2 * noise(i, side, 1, seed)))
    }
  }
  for (let i = 0; i < over; i++) {
    const angle = ((i + 0.5) / over) * Math.PI
    const isKey = i === (over - 1) / 2
    const far = w + thick * (isKey ? 0.62 : 0.45)
    const wide = ((w + thick * 0.55) * Math.PI) / over / 2 - 0.002
    site.put(box(wide, thick * (isKey ? 0.7 : 0.5), deep * (isKey ? 1.18 : 1), 0.012), material,
      at(Math.cos(angle) * far, straight + Math.sin(angle) * far, 0, 0, 0, (angle * 180) / Math.PI - 90))
  }
}

/** A door of boards with iron on it, that looks along z from zero up. */
export function door(site: Site, w: number, h: number, material: Material): void {
  site.put(arch(w, h, 0.02), material)
  for (const y of [0.2, 0.62]) {
    site.put(box(w * 0.92, 0.014, 0.027, 0.006), black, at(0, h * y, 0))
    for (const x of [-0.7, 0, 0.7]) site.put(rivet(0.011), black, at(x * w, h * y, 0.026))
  }
  site.put(ring(0.02, 0.0062), brass, at(w * 0.55, h * 0.44, 0.031, 0, 90))
}

export const rivet = (r: number) => new Solid((x, y, z) => {
  const near = Math.hypot(x, y, z / 0.75)
  return (near - r) * 0.75
}, r)

/** A window with a cross in it, that looks along z. The point is its middle. */
export function window(site: Site, w: number, h: number, glass: Material, wood: Material = timber(BEAM, 7), shutters?: Material): void {
  site.put(box(w, h, 0.012, 0.004), glass)
  const t = 0.034
  for (const side of [1, -1]) {
    beam(site, [side * w, -h - 0.02, 0.008], [side * w, h + 0.02, 0.008], t, 0.05, wood, side + 20)
    beam(site, [-w - 0.03, side * h, 0.012], [w + 0.03, side * h, 0.012], t, 0.06, wood, side + 30)
  }
  site.put(box(0.0075, h, 0.02, 0.003), wood).put(box(w, 0.0075, 0.02, 0.003), wood, move(0, h * 0.15, 0))
  if (!shutters) return
  for (const side of [1, -1]) {
    const leaf = site.from(at(side * (w + 0.018), 0, 0.02, side * 16)).from(move(side * w * 0.52, 0, 0))
    leaf.put(box(w * 0.5, h * 1.04, 0.012, 0.005), shutters)
    for (const y of [0.6, -0.6]) leaf.put(box(w * 0.5, 0.013, 0.02, 0.005), wood, move(0, y * h, 0))
  }
}

/** A barrel with hoops, from zero up. */
export function barrel(site: Site, r: number, h: number, staves: Material, hoops: Material = black): void {
  const wide = (y: number) => r * (0.84 + 0.16 * Math.sin((y / h) * Math.PI))
  site.put(
    new Solid((x, y, z) => {
      const side = Math.hypot(x, z) - wide(Math.max(0, Math.min(h, y)))
      // The lid is a little lower than the staves.
      const lid = Math.hypot(x, z) < wide(h) - 0.016 ? h - 0.014 : h
      return Math.max(side, -y, y - lid) * 0.85
    }, Math.hypot(r, h / 2), 0, h / 2, 0), staves,
  )
  for (const y of [0.14, 0.36, 0.7, 0.9]) {
    site.put(ring(wide(y * h) - 0.002, 0.0095).bend((x, v, z) => [x, v * 0.62, z], 0.95), hoops, move(0, y * h, 0))
  }
}

/** Boulders around the foot of something. */
export function rubble(site: Site, spots: readonly (readonly [x: number, z: number, r: number])[], seed: number, material: Material = rocky(GREY)): void {
  spots.forEach(([x, z, r], i) => site.put(rock(r, r * 0.75, r * 0.9, seed + i, 13, 0.14, 0.01), material, at(x, r * 0.35, z, i * 77)))
}

/** A dish: a bowl open at the top, from zero up. */
export const dish = (r: number, h: number, thick: number): Solid => cone(0, h, r * 0.42, r).cut(cone(thick, h + 0.01, r * 0.42 - thick, r - thick), 0.004)

export const log = (site: Site, from: Spot, to: Spot, r: number, bark: Material, end: Material): void => {
  const { frame, long } = between(from, to)
  site.put(cone(0, long, r, r * 0.95), bark, frame)
  site.put(cone(-0.004, long + 0.004, r * 0.8, r * 0.77), end, frame)
}
