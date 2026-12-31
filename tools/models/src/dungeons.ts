import { CatmullRomCurve3, Vector3 } from 'three'
import { blend, rgb, scale, step, type Tones } from './materials.ts'
import type { Model } from './models.ts'
import { dice, noise } from './noise.ts'
import { feather, folds, gem, tube } from './parts.ts'
import { Piece, type Material } from './sculpture.ts'
import { at, barrel, beam, between, dish, hang, pole, rivet, rubble, Site } from './shapes.ts'
import { ball, box, cone, egg, limb, ring, rock, Solid, trail } from './solid.ts'
import {
  black, boards, bone, brass, bronze, damask, DAMASK, DARK_STONE, flesh, FLESH, glossy, GREEN, HOT, joined, LEAF, LINEN, lit, made, marble,
  masonry, MEAT, NIGHT, OAK, PALE, rocky, rope, SEA_WOOD, SILK, soft, timber, VIOLET, WAX, WET, WINE,
} from './surfaces.ts'

/**
 * Walls and furniture of the three dungeons, from `1` to `9` as in their maps.
 * Two metres of the game are one here, so a tile goes from -0.25 to 0.25.
 */

/** Where the pieces of a wall meet, and a little more to leave no line. */
const MEET = 0.254

type Point = readonly [number, number, number, number]
/** A curve through three points, from thick to thin. */
const bent = (a: Point, b: readonly [number, number, number], c: Point, parts = 6): Solid => trail(
  Array.from({ length: parts + 1 }, (_, i) => {
    const t = i / parts
    const mix = (k: 0 | 1 | 2) => a[k] * (1 - t) ** 2 + 2 * b[k] * t * (1 - t) + c[k] * t * t
    return [mix(0), mix(1), mix(2), a[3] + (c[3] - a[3]) * t] as const
  }), 0.012)

/** A soft curve that goes through all its points. */
function curved(points: readonly Point[], parts = 3): Solid {
  const curve = new CatmullRomCurve3(points.map(([x, y, z]) => new Vector3(x, y, z)))
  const count = (points.length - 1) * parts
  return trail(Array.from({ length: count + 1 }, (_, i) => {
    const { x, y, z } = curve.getPoint(i / count)
    const near = Math.min(points.length - 2, Math.floor(i / parts))
    const [a, b] = [points[near]![3], points[near + 1]![3]]
    return [x, y, z, a + (b - a) * (i / parts - near)] as const
  }), 0.006)
}

/** A wall along x from the middle to the side: `half` is its thickness and `top` its height on each point. */
const curtain = (half: (x: number, y: number) => number, top: (x: number) => number, slope = 0.8): Solid => new Solid(
  (x, y, z) => {
    const [a, b] = [Math.abs(z) - half(x, y), y - top(x)]
    const r = 0.03
    const d = Math.hypot(Math.max(a + r, 0), Math.max(b + r, 0)) + Math.min(Math.max(a, b) + r, 0) - r
    return Math.max(d * slope, -y, x - MEET, -x - 0.02)
  }, 0.62, 0.12, 0.5, 0)

// The dead dragon: flesh, bones, and embers that do not go out.

const red = flesh(FLESH)
const meat = flesh(MEAT)
const pale = flesh(PALE)
const burning = flesh(MEAT, { burn: 0.62 })
const silk = made({
  colors: SILK,
  rough: 0.55,
  relief: (x, y, z) => 0.0035 * Math.sin(y * 95 + x * 30 + 4 * noise(x * 6, y * 6, z * 6, 5)),
  over: (color, { x, y, z }) => blend(color, SILK[0], step(-0.3, -0.95, Math.sin(y * 95 + x * 30 + 4 * noise(x * 6, y * 6, z * 6, 5))) * 0.5),
})
/** Swollen flesh around the foot of what comes out of it. */
function collar(site: Site, wide: number, seed: number): void {
  site.put(egg(wide * 0.92, 0.07, wide * 0.92).between(0, 1, 0.01), pale)
  for (let i = 0; i < 7; i++) {
    const [angle, out] = [i * 0.9 + noise(i, 0, 0, seed) * 0.3, wide * 0.72]
    const r = wide * (0.4 + 0.09 * noise(i, 1, 0, seed))
    site.put(egg(r * 1.15, r * 0.75, r).between(-0.01, 1, 0.01), i % 2 ? red : meat, at(Math.sin(angle) * out, 0.012, Math.cos(angle) * out, (angle * 180) / Math.PI))
  }
}

function dragonPost(): Piece[] {
  const site = new Site(new Piece(0.008))
  site.put(cone(0, 0.93, 0.152, 0.128).grow(-0.012).grow(0.012), red)
  // A rib on each corner: from any side somebody sees at least one.
  for (let i = 0; i < 4; i++) {
    site.put(bent([0, -0.02, 0.17, 0.037], [0, 0.6, 0.205], [0, 1.06, 0.075, 0.02]), bone, at(0, 0, 0, 45 + i * 90))
    site.put(egg(0.062, 0.05, 0.05), meat, at(0, 0.03, 0.165, 45 + i * 90).premultiply(at(0, 0, 0)))
  }
  site.put(egg(0.13, 0.075, 0.13).at(0, 0.95, 0), pale).put(ball(0.05).at(0, 1.0, 0), bone)
  return [site.piece]
}
function dragonArm(): Piece[] {
  const site = new Site(new Piece(0.008))
  // Muscles between two ribs: it hangs in the middle, where the tiles meet.
  const wall = curtain(
    (x, y) => 0.118 + 0.02 * Math.cos(x * 12.57) * Math.cos(y * 7) + 0.015 * Math.cos(y * 21), (x) => 0.9 + 0.035 * Math.cos(x * 12.57), 0.75,
  )
  site.put(wall, joined(flesh(FLESH, { burn: 0.2 }), MEET))
  for (const z of [1, -1]) {
    site.put(bent([0.125, -0.02, z * 0.142, 0.032], [0.125, 0.55, z * 0.165], [0.125, 0.99, z * 0.075, 0.02]), bone)
    // Cords of muscle that go on in the next tile.
    for (const [y, r] of [[0.23, 0.026], [0.52, 0.021], [0.76, 0.026]] as const) {
      const { frame } = between([0, y, z * 0.125], [1, y, z * 0.125])
      const cord = new Solid((a, b, c) => Math.max(Math.hypot(a + 0.012 * Math.cos(b * 25.1), c) - r, b - MEET, -b) * 0.9, 0.2, 0, MEET / 2, 0)
      site.put(cord, joined(meat, MEET, 'y'), frame)
    }
    site.put(egg(0.05, 0.036, 0.034).at(0.125, 0.02, z * 0.135), meat)
  }
  const { frame } = between([0, 0.93, 0], [1, 0.93, 0])
  site.put(new Solid((a, b, c) => Math.max(Math.hypot(a - 0.035 * Math.cos(b * 12.57) + 0.02, c * 0.62) - 0.052, b - MEET, -b) * 0.8, 0.2, 0, MEET / 2, 0), joined(pale, MEET, 'y'), frame)
  return [site.piece]
}

/** A rib as wide as its tile, that bends over who hides behind it. */
function rib(): Piece[] {
  const site = new Site(new Piece(0.0078))
  collar(site, 0.18, 1)
  site.put(bent([-0.04, 0, 0, 0.088], [-0.15, 0.75, 0], [0.13, 1.12, 0, 0.028], 8), bone)
  site.put(bent([-0.04, 0.0, 0, 0.102], [-0.07, 0.15, 0], [-0.085, 0.28, 0, 0.088], 3), red)
  for (let i = 0; i < 6; i++) {
    const a = i * 1.05
    const up = 0.1 + 0.07 * noise(i, 3, 0, 3)
    site.put(trail([[-0.075 + Math.sin(a) * 0.085, 0.2, Math.cos(a) * 0.085, 0.031], [-0.085 + Math.sin(a) * 0.086, 0.29 + up * 0.5, Math.cos(a) * 0.086, 0.021], [-0.09 + Math.sin(a) * 0.083, 0.31 + up, Math.cos(a) * 0.083, 0.006]], 0.012), i % 2 ? meat : red)
  }
  return [site.piece]
}

/** Broken bones that came through the flesh. */
function fangs(): Piece[] {
  const site = new Site(new Piece(0.0076))
  collar(site, 0.17, 2)
  for (const [x, z, lx, lz, tall, r] of [
    [0.02, 0.0, 0.02, 0.0, 0.88, 0.064], [-0.085, -0.05, -0.1, -0.05, 0.72, 0.052], [0.08, -0.07, 0.1, -0.06, 0.62, 0.047],
    [0.1, 0.06, 0.14, 0.08, 0.42, 0.041], [-0.07, 0.09, -0.12, 0.11, 0.36, 0.037], [0.0, 0.12, 0.02, 0.15, 0.25, 0.031],
  ] as const) {
    site.put(bent([x, 0.02, z, r], [x, tall * 0.6, z], [x + lx, tall, z + lz, 0.006]), bone)
    site.put(egg(r + 0.024, 0.042, r + 0.024).at(x, 0.055, z), meat)
  }
  return [site.piece]
}

/** What burns in there: red on the border, yellow where it is hottest. */
const womb: Material = {
  paint({ x, y, z, up, edge }) {
    const heat = 0.42 + 0.5 * noise(x * 24, y * 24, z * 24, 77) + up * 0.18 - edge * 0.3
    const color = blend(blend(rgb(0xa81c08), HOT[1], step(0.1, 0.55, heat)), HOT[2], step(0.6, 1, heat) * 0.8)
    return { color, rough: 0.35, metal: 0, glow: scale(color, 0.42) }
  },
}
/** Somebody is about to come out of it. */
function cocoon(): Piece[] {
  const site = new Site(new Piece(0.0078))
  collar(site, 0.165, 3)
  const body = trail([
    [0, 0.08, 0, 0.09], [0.012, 0.26, 0, 0.152], [0.02, 0.46, 0, 0.158], [0.015, 0.63, 0, 0.112], [0.02, 0.78, 0, 0.056], [0.05, 0.9, 0, 0.032], [0.11, 0.955, 0, 0.02], [0.155, 0.925, 0, 0.009],
  ], 0.04)
  // Its thin side looks at who plays: the light and a shape curled up in it.
  const window = egg(0.098, 0.15, 0.07)
  const place = at(0.02, 0.38, 0, 45).multiply(at(0, 0, 0.13))
  site.put(body.cut(window.place(place), 0.025), silk)
  site.put(egg(0.1, 0.15, 0.036), womb, at(0.02, 0.38, 0, 45).multiply(at(0, 0, 0.098)))
  const inside = site.from(at(0.02, 0.38, 0, 45)).from(at(0, 0, 0.128))
  inside.put(trail([[0.03, 0.055, 0, 0.036], [-0.02, 0.02, 0, 0.034], [-0.03, -0.04, 0, 0.03], [0.012, -0.085, 0, 0.022], [0.045, -0.05, 0.006, 0.011]], 0.02), meat)
  for (const [y, r, lean] of [[0.2, 0.146, 9], [0.56, 0.143, -10], [0.66, 0.108, 8]] as const) site.put(ring(r, 0.0125), silk, at(0.013, y, 0, 0, lean, lean))
  for (let i = 0; i < 6; i++) {
    const a = i * 1.05 + 0.3
    pole(site, [Math.sin(a) * 0.12, 0.27 + 0.05 * noise(i, 0, 0, 7), Math.cos(a) * 0.12], [Math.sin(a) * 0.235, 0.012, Math.cos(a) * 0.235], 0.0125, 0.009, silk)
  }
  return [site.piece]
}

/** A piece of the windpipe with its branches, among the lungs. */
function windpipe(): Piece[] {
  const site = new Site(new Piece(0.0078))
  collar(site, 0.15, 4)
  const trunk = [[0.03, 0, 0, 0.09], [0.0, 0.2, 0, 0.08], [-0.02, 0.38, 0, 0.072], [0, 0.56, 0, 0.066]] as const
  site.put(trail(trunk, 0.02), red)
  for (let i = 0; i < 7; i++) {
    const t = 0.1 + i * 0.066
    const x = 0.03 - 0.05 * Math.sin(Math.min(1, t / 0.42) * 1.57) + Math.max(0, t - 0.4) * 0.12
    site.put(ring(0.083 - 0.03 * t, 0.0165), bone, at(x, t, 0, 0, 0, 4))
  }
  const tips = [[0.17, 0.86, 0.06], [-0.18, 0.76, 0.05], [-0.02, 1.0, -0.08], [0.06, 0.72, 0.17]] as const
  tips.forEach(([x, y, z], i) => {
    site.put(bent([0, 0.52, 0, 0.05], [x * 0.95, y * 0.72, z], [x, y, z, 0.027], 4), red)
    const next = dice(50 + i)
    for (let k = 0; k < 8; k++) {
      const [a, up] = [k * 2.4, 1 - (2 * (k + 0.5)) / 8]
      const flat = Math.sqrt(1 - up * up) * 0.056
      const r = 0.036 + 0.014 * next()
      const isHot = (k + i) % 5 === 1
      site.put(ball(r).at(x + Math.sin(a) * flat, y + 0.02 + up * 0.052, z + Math.cos(a) * flat), isHot ? womb : k % 2 ? meat : red)
    }
  })
  return [site.piece]
}

/** Eggs of larvae, some of them already open. */
function eggs(): Piece[] {
  const site = new Site(new Piece(0.0072))
  collar(site, 0.18, 5)
  for (const [i, [x, z, r, lean]] of ([
    [-0.01, -0.02, 0.1, 0], [-0.13, 0.04, 0.078, 14], [0.125, -0.05, 0.085, -13], [0.05, 0.13, 0.078, -4], [-0.085, -0.135, 0.07, 9], [-0.06, 0.155, 0.057, 6], [0.165, 0.09, 0.055, -14],
  ] as const).entries()) {
    const nest = site.from(at(x, 0.045, z, i * 40, 0, lean))
    const shell = egg(r * 0.86, r * 1.22, r * 0.86).at(0, r * 0.95, 0)
    if (i === 2 || i === 5) {
      // An empty shell.
      const teeth = new Solid((a, y, c) => (y - r * (1.42 + 0.17 * Math.sin(Math.atan2(a, c) * 7))) * -0.6, 1, 0, r, 0)
      nest.put(shell.cut(egg(r * 0.7, r * 1.08, r * 0.7).at(0, r * 1.0, 0)).cut(teeth), silk).put(egg(r * 0.68, r * 0.8, r * 0.68).at(0, r * 0.75, 0), meat)
      continue
    }
    nest.put(shell, silk)
    // The light of what sleeps in there, on the side of who plays.
    const seen = nest.from(at(0, r * 1.0, 0, 45 - i * 40, 0))
    seen.put(egg(r * 0.56, r * 0.72, r * 0.2).at(0, 0, r * 0.72), womb)
    seen.put(trail([[r * 0.25, r * 0.28, r * 0.86, r * 0.15], [-r * 0.14, r * 0.05, r * 0.91, r * 0.14], [r * 0.08, -r * 0.3, r * 0.86, r * 0.08]], 0.01), meat)
  }
  return [site.piece]
}

/** A thin leaf of skin from zero up, with a wavy rim, that bends towards +z. */
const leaf = (wide: number, tall: number, bend: number, seed: number): Solid => new Solid((x, y, z) => {
  const t = Math.max(0, y / tall)
  const half = wide * (0.3 + 0.85 * Math.sqrt(Math.min(1, t)))
  const rim = tall * (1 - 0.32 * (x / wide) ** 2 + 0.06 * Math.sin((x / wide) * 9 + seed))
  const ruffle = 0.021 * t * t * Math.sin((x / wide) * 7.5 + seed * 2)
  // The sides close towards who looks, as in a shell.
  const middle = bend * t * t + 0.42 * (x * x) / wide + ruffle
  const [a, b] = [Math.max(Math.abs(x) - half, y - rim) * 0.8, Math.abs(z - middle) * 0.72]
  return Math.max(Math.hypot(Math.max(0, a + 0.0105), b) - 0.0105, -y - 0.02)
}, Math.hypot(wide * 1.3, tall * 0.6) + Math.abs(bend), 0, tall / 2, bend / 2)

/** Loose membranes that part in front of who walks through them. */
function membranes(): Piece[] {
  const site = new Site(new Piece(0.0072))
  // Darker where they are rooted, almost pink on the rim, with ribs that open like a fan.
  const skin: Material = {
    relief: (x, y) => 0.0035 * Math.cos((x / (0.05 + Math.max(0, y) * 0.34)) * 11),
    paint(place) {
      const look = pale.paint(place)
      const rib = Math.cos((place.x / (0.05 + Math.max(0, place.y) * 0.34)) * 11)
      let color = blend(MEAT[1], look.color, step(-0.02, 0.24, place.y))
      color = blend(color, MEAT[0], step(-0.2, -0.95, rib) * 0.5)
      return { ...look, color: blend(color, PALE[2], place.edge * 0.5) }
    },
  }
  for (const [i, [x, z, turn, lean, w, tall, bend]] of ([
    [-0.02, -0.12, 10, -7, 0.13, 0.46, -0.06], [-0.13, -0.04, -65, 14, 0.105, 0.36, 0.05], [0.13, -0.05, 70, 14, 0.105, 0.38, 0.05],
    [0.01, 0.0, 40, 4, 0.1, 0.32, 0.05], [-0.09, 0.11, -30, 18, 0.09, 0.24, 0.05], [0.1, 0.1, 50, 18, 0.09, 0.26, 0.05],
  ] as const).entries()) {
    site.put(leaf(w, tall, bend, i), skin, at(x, 0.01, z, turn, lean))
    site.put(egg(w * 0.62, 0.042, w * 0.42), i % 2 ? red : meat, at(x, 0.008, z, turn))
  }
  return [site.piece]
}

/** Hairs that swept the throat, with a spark at the tip of a few of them. */
function hairs(): Piece[] {
  const site = new Site(new Piece(0.0068))
  site.put(egg(0.2, 0.034, 0.19).between(0, 1, 0.006), meat)
  const next = dice(61)
  for (let i = 0; i < 11; i++) {
    const [a, out] = [i * 2.4, 0.056 * Math.sqrt(i)]
    const [x, z] = [Math.sin(a) * out, Math.cos(a) * out]
    const tall = 0.42 - out * 0.9 + 0.08 * next()
    const [ex, ez] = [x * 1.75 + 0.03 * next(), z * 1.75]
    site.put(bent([x, 0, z, 0.019], [x * 0.8, tall * 0.8, z * 0.8], [ex, tall, ez, 0.0085], 4), i % 3 ? red : pale)
    site.put(ball(i % 3 === 0 ? 0.03 : 0.019).at(ex, tall, ez), i % 3 === 0 ? womb : meat)
    site.put(egg(0.032, 0.02, 0.032).at(x, 0.034, z), red)
  }
  return [site.piece]
}

/** A long bone with its knobs, from a point of the ground to another. */
function longBone(site: Site, from: readonly [number, number, number], to: readonly [number, number, number], r: number): void {
  const { frame, long } = between(from, to)
  site.put(new Solid((x, y, z) => Math.hypot(x, z) - r * (0.72 + 0.5 * Math.min(1, (2 * y / long - 1) ** 4)), long / 2 + r * 2, 0, long / 2, 0).between(0, long), bone, frame)
  for (const y of [0, long]) for (const x of [r * 0.72, -r * 0.72]) site.put(ball(r * 1.06).at(x, y, 0), bone, frame)
}

/** What is left of who was here before. People walk over it. */
function bones(): Piece[] {
  const site = new Site(new Piece(0.006))
  longBone(site, [-0.2, 0.017, 0.08], [0.02, 0.022, -0.13], 0.0165)
  longBone(site, [-0.06, 0.018, 0.19], [0.17, 0.018, 0.13], 0.0155)
  longBone(site, [-0.17, 0.016, -0.12], [-0.09, 0.05, 0.02], 0.013)
  const skull = site.from(at(0.1, 0.05, -0.03, 38, 0, 12))
  skull.put(
    egg(0.063, 0.058, 0.07).add(box(0.036, 0.022, 0.03, 0.012).at(0, -0.036, 0.045), 0.02)
      .cut(ball(0.019).at(0.024, -0.002, 0.066), 0.006).cut(ball(0.019).at(-0.024, -0.002, 0.066), 0.006).cut(gem(0.009, 0.014, 0.02).at(0, -0.024, 0.072), 0.003), bone,
  )
  for (const s of [1, -1]) skull.put(ball(0.0155).at(s * 0.024, -0.002, 0.051), soft(NIGHT))
  // A few ribs.
  for (let i = 0; i < 4; i++) site.put(bent([-0.16 + i * 0.045, 0.01, 0.16 - i * 0.02, 0.0105], [-0.2 + i * 0.045, 0.12 - i * 0.012, 0.09 - i * 0.02], [-0.13 + i * 0.045, 0.075 - i * 0.012, 0.03 - i * 0.02, 0.005], 5), bone)
  return [site.piece]
}

/** The round border of something spread on the ground: below zero inside. */
const spill = (x: number, z: number, r: number, seed: number): number => {
  const a = Math.atan2(x, z)
  return Math.hypot(x, z) - r * (1 + 0.15 * Math.sin(a * 3 + seed) + 0.09 * Math.sin(a * 5 + seed * 2) + 0.04 * Math.sin(a * 11))
}
const flat = (r: number, seed: number, tall: number): Solid =>
  new Solid((x, y, z) => Math.max(Math.hypot(Math.max(0, spill(x, z, r, seed) * 0.6 + tall), Math.max(0, Math.abs(y))) - tall, -y), r * 1.35)

/** Embers that do not go out, in a hollow of the flesh. */
function emberPool(): Piece[] {
  const site = new Site(new Piece(0.0066))
  const fire: Material = {
    paint(place) {
      const { x, z } = place
      const deep = -spill(x, z, 0.165, 2)
      const crust = step(0.1, 0.42, noise(x * 17, 1, z * 17, 71) + 0.45 * noise(x * 40, 1, z * 40, 72))
      const hot = blend(blend(HOT[0], HOT[1], step(0.01, 0.07, deep)), HOT[2], step(0.07, 0.15, deep) * 0.7)
      const color = blend(hot, rgb(0x2c0a18), crust * 0.85)
      return { color, rough: 0.55, metal: 0, glow: scale(hot, 0.5 * (1 - crust)) }
    },
  }
  site.put(flat(0.175, 2, 0.012), fire)
  for (let i = 0; i < 17; i++) {
    const a = (i / 17) * Math.PI * 2
    const out = 0.178 * (1 + 0.15 * Math.sin(a * 3 + 2) + 0.09 * Math.sin(a * 5 + 4))
    const r = 0.031 + 0.007 * noise(i, 0, 0, 73)
    site.put(egg(r * 1.35, r * 0.72, r).at(0, 0, 0), i % 3 ? red : burning, at(Math.sin(a) * out, 0.006, Math.cos(a) * out, (a * 180) / Math.PI))
  }
  for (const [x, z, r] of [[0.075, 0.03, 0.036], [0.045, 0.075, 0.026], [0.1, 0.085, 0.019], [-0.1, -0.05, 0.024]] as const) site.put(rock(r, r * 0.6, r, 74, 10, 0.1).at(x, 0.012, z), rocky(NIGHT))
  return [site.piece]
}

// The lighthouse: wet stone, wood of ships, and what the moths leave.

const wet = rocky(WET, undefined, 0.42)
const wetDark = rocky(DARK_STONE, undefined, 0.5)
const oldWood = timber(SEA_WOOD, 41)
const moth: Tones = [rgb(0x3b3050), rgb(0x8d82a0), rgb(0xf0e6e2)]

function towerPost(): Piece[] {
  const site = new Site(new Piece(0.008))
  // Four trunks of a ship around a pillar of stone.
  const seaweed = masonry({ colors: WET, w: 0.17, h: 0.125, seed: 201, moss: 0.4, rough: 0.45 })
  site.put(box(0.128, 0.465, 0.128, 0.016).at(0, 0.465, 0), seaweed)
  for (const x of [1, -1]) for (const z of [1, -1]) beam(site, [x * 0.121, 0, z * 0.121], [x * 0.119, 0.95, z * 0.119], 0.062, 0.062, oldWood, 210 + x + z * 3)
  for (const y of [0.17, 0.74]) site.put(box(0.159, 0.022, 0.159, 0.009).at(0, y, 0), bronze)
  site.put(box(0.166, 0.03, 0.166, 0.013).at(0, 0.955, 0), wet).put(box(0.115, 0.022, 0.115, 0.012).at(0, 0.995, 0), wetDark)
  return [site.piece]
}
function towerArm(): Piece[] {
  const site = new Site(new Piece(0.008))
  // Courses of 0.125: they go on in the next tile at the same height.
  const stones = masonry({ colors: WET, w: 0.19, h: 0.125, seed: 203, moss: 0.4, rough: 0.45 })
  site.put(curtain((_, y) => 0.124 + 0.012 * Math.max(0, 1 - y * 5), () => 0.9, 0.95), joined(stones, MEET))
  for (const [x, y, z] of [[0.12, 0.312, 1], [0.17, 0.688, 1], [0.1, 0.562, -1], [0.17, 0.188, -1]] as const) {
    site.put(box(0.066, 0.054, 0.02, 0.012), y > 0.5 ? wetDark : wet, at(x, y, z * 0.124, 0, 0, 1.5 * noise(x * 90, 0, 0, 5)))
  }
  const rail = (y: number, tall: number, deep: number, material: Material) => {
    const { frame } = between([0, y, 0], [1, y, 0])
    site.put(box(tall, 0.4, deep, 0.012).at(0, 0.4, 0).keep(box(1, MEET, 1)), joined(material, MEET, 'y'), frame)
  }
  rail(0.915, 0.032, 0.142, oldWood)
  rail(0.045, 0.045, 0.143, wetDark)
  for (const z of [1, -1]) {
    const { frame } = between([0, 0.8, z * 0.131], [1, 0.8, z * 0.131])
    site.put(limb([0, -0.1, 0], [0, 0.4, 0], 0.0185, 0.0185).between(0, MEET), joined(rope(), MEET, 'y'), frame)
    site.put(ring(0.026, 0.0085), bronze, at(0.125, 0.8, z * 0.133, 0, 0, 90))
  }
  return [site.piece]
}

function chain(site: Site, points: readonly (readonly [number, number, number])[], r: number, material: Material): void {
  points.slice(1).forEach((to, i) => {
    const { frame, long } = between(points[i]!, to)
    const link = new Solid((x, y, z) => {
      const v = Math.max(0, Math.abs(y) - long * 0.24)
      return Math.hypot(Math.hypot(x, v) - r, z) - r * 0.45
    }, long)
    site.put(link, material, frame.multiply(at(0, long / 2, 0, i % 2 ? 90 : 0)))
  })
}

/** A round pillar of wet stone, with a chain around it. */
function lightColumn(): Piece[] {
  const site = new Site(new Piece(0.0078))
  const drum = masonry({ colors: WET, w: 0.17, h: 0.16, seed: 221, moss: 0.35, rough: 0.42, round: 0.15 })
  site.put(box(0.205, 0.035, 0.205, 0.016).at(0, 0.035, 0), wetDark).put(cone(0.06, 0.12, 0.19, 0.168), wet)
  site.put(cone(0.1, 0.98, 0.152, 0.138), drum)
  site.put(cone(0.96, 1.02, 0.15, 0.19), wet).put(box(0.2, 0.034, 0.2, 0.016).at(0, 1.05, 0), wetDark)
  const loop = Array.from({ length: 17 }, (_, i) => {
    const a = i * 0.66 - 0.6
    return [Math.sin(a) * 0.158, 0.86 - i * 0.031, Math.cos(a) * 0.158] as const
  })
  chain(site, loop, 0.0305, bronze)
  rubble(site, [[0.18, 0.18, 0.05], [-0.19, 0.15, 0.04]], 225, wet)
  return [site.piece]
}

function barrels(): Piece[] {
  const site = new Site(new Piece(0.0076))
  const staves = boards(SEA_WOOD, 0.04, 43)
  barrel(site.from(at(-0.095, 0, -0.105, 20)), 0.122, 0.33, staves, bronze)
  barrel(site.from(at(0.13, 0, -0.03, 70, 0, 2)), 0.105, 0.27, boards(OAK, 0.036, 44), black)
  // One is on its side, empty.
  const fallen = site.from(at(-0.06, 0.092, 0.155, 62, 0, 0)).from(at(0, 0, 0, 0, 90)).from(at(0, -0.1, 0))
  barrel(fallen, 0.09, 0.21, staves, black)
  fallen.put(cone(0.2, 0.214, 0.068, 0.068), soft(NIGHT))
  site.put(hang([0.14, 0.27, 0.05], [0.2, 0.02, 0.15], 0.02, 0.0125), rope())
  return [site.piece]
}

/** One of the great lenses of the lamp: rings of glass in a bronze frame. */
function lens(): Piece[] {
  const site = new Site(new Piece(0.0076))
  const stand = site.from(at(0, 0, 0, 45))
  stand.put(box(0.21, 0.032, 0.115, 0.014).at(0, 0.032, 0), bronze).put(box(0.15, 0.032, 0.085, 0.014).at(0, 0.085, 0), oldWood)
  for (const s of [1, -1]) stand.put(trail([[s * 0.14, 0.09, 0, 0.032], [s * 0.232, 0.24, 0, 0.026], [s * 0.255, 0.47, 0, 0.022]], 0.02), bronze)
  const disk = stand.from(at(0, 0.5, 0, 0, -6)).from(at(0, 0, 0, 0, 90))
  const pane = new Solid((x, y, z) => {
    const r = Math.hypot(x, z)
    // Round waves of glass, thick in the middle and thinner than the frame on the border.
    const wave = 0.5 + 0.5 * Math.cos((r / 0.056) * Math.PI * 2)
    const thick = r < 0.028 ? 0.044 - r * r * 12 : (0.021 + 0.013 * wave) * (1 - 0.5 * step(0.17, 0.215, r))
    return Math.max((Math.abs(y) - thick) * 0.6, r - 0.235)
  }, 0.24)
  const glass: Tones = [rgb(0x18384e), rgb(0x4c8f9c), rgb(0xdcfaee)]
  // A piece is missing.
  const broken = rock(0.085, 0.2, 0.075, 231, 9, 0.2).at(-0.17, 0, -0.13)
  disk.put(pane.cut(broken), made({
    colors: glass,
    rough: 0.12,
    contrast: 1.1,
    over: (color, { x, z }) => {
      const wave = Math.cos((Math.hypot(x, z) / 0.056) * Math.PI * 2)
      // Two stripes of sky across all the rings.
      const gleam = step(0.55, 0.8, Math.sin((x * 0.6 + z) * 17 + 0.9))
      return blend(blend(blend(color, glass[0], step(-0.3, -1, wave) * 0.6), glass[2], step(0.5, 1, wave) * 0.35), glass[2], gleam * 0.4)
    },
  }))
  disk.put(ring(0.24, 0.0275), bronze)
  for (let i = 0; i < 8; i++) disk.put(ball(0.0235).at(Math.sin(i * 0.785 + 0.39) * 0.262, 0, Math.cos(i * 0.785 + 0.39) * 0.262), brass)
  for (const s of [1, -1]) stand.put(ball(0.04).at(s * 0.262, 0.5, 0), brass)
  for (const [x, z, r] of [[-0.13, 0.17, 0.036], [-0.05, 0.21, 0.025], [-0.19, 0.1, 0.022]] as const) site.put(gem(r, r * 0.7, r * 0.6).at(x, 0.014, z), glossy(glass))
  return [site.piece]
}

/** What the great moths came out of, one still closed. */
function mothCocoons(): Piece[] {
  const site = new Site(new Piece(0.0078))
  // Threads that cross each other all around, from 0 between them to 1 on them.
  const thread = (x: number, y: number, z: number) => {
    const shift = 1.1 * noise(x * 5, y * 5, z * 5, 241)
    return 0.5 + 0.5 * Math.max(Math.sin((y + x * 0.55 - z * 0.3) * 125 + shift), Math.sin((y - x * 0.5 + z * 0.6) * 95 - shift) * 0.9)
  }
  const wool = made({
    colors: [rgb(0x5e4658), rgb(0xc4aa8a), rgb(0xfff0c8)],
    rough: 0.75,
    relief: (x, y, z) => 0.005 * thread(x, y, z),
    over(color, { x, y, z }) {
      const t = thread(x, y, z)
      return blend(blend(color, rgb(0x6a4a5a), step(0.6, 0.15, t) * 0.5), rgb(0xfff4d8), step(0.85, 1, t) * 0.4)
    },
  })
  const nest = (x: number, z: number, r: number, tall: number, turn: number, isOpen: boolean, seed: number) => {
    const one = site.from(at(x, 0, z, turn, 0, 3 * noise(seed, 0, 0, 5)))
    let body = trail([[0, 0.04, 0, r * 0.75], [0, tall * 0.3, 0, r], [0, tall * 0.55, 0, r * 0.86], [0, tall * 0.8, 0, r * 0.5], [0.012, tall, 0, r * 0.13]], 0.05)
    // Swollen where more thread was turned, up to the tip.
    for (const [i, [y, out]] of ([[0.2, 0.93], [0.6, 0.86], [0.74, 0.62], [0.86, 0.38]] as const).entries()) {
      body = body.add(ring(r * out, 0.016).turn(7 * noise(i, seed, 0, 6), 0, 9 * noise(i, seed, 1, 6)).at(0, tall * y, 0), 0.022)
    }
    if (isOpen) {
      const mouth = egg(r * 0.52, tall * 0.2, r).at(0, tall * 0.42, r * 0.95)
      body = body.cut(mouth, 0.02)
      one.put(egg(r * 0.6, tall * 0.22, r * 0.4).at(0, tall * 0.42, r * 0.28), soft(NIGHT))
      for (const s of [1, -1]) one.put(trail([[s * r * 0.52, tall * 0.32, r * 0.78, 0.0125], [s * r * 0.66, tall * 0.42, r * 0.92, 0.02], [s * r * 0.45, tall * 0.55, r * 0.86, 0.0125]], 0.01), wool)
    }
    one.put(body, wool)
  }
  nest(-0.04, -0.05, 0.142, 0.98, 45, true, 1)
  nest(0.135, 0.075, 0.09, 0.62, 0, false, 2)
  nest(-0.13, 0.135, 0.078, 0.46, 0, false, 3)
  // Strings that hold them to each other and to the ground.
  for (const [from, to] of [
    [[0.0, 0.72, -0.02], [0.13, 0.5, 0.07]], [[-0.06, 0.62, 0.03], [-0.13, 0.36, 0.13]], [[0.04, 0.8, -0.05], [0.2, 0.012, -0.14]], [[0.15, 0.4, 0.11], [0.08, 0.012, 0.22]],
  ] as const) site.put(hang(from, to, 0.03, 0.0105), wool)
  site.put(flat(0.2, 4, 0.014), wool)
  return [site.piece]
}

/** What holds a brazier: its own plinth comes out of the middle of this one. */
function lightPlinth(): Piece[] {
  const site = new Site(new Piece(0.0076))
  const round = (r: number, low: number, high: number, seed: number) => site.put(
    cone(low, high, r, r * 0.97).grow(-0.01).grow(0.01), masonry({ colors: WET, w: 0.15, h: 0.2, seed, moss: 0.4, rough: 0.42, round: r }),
  )
  round(0.243, 0, 0.055, 251)
  round(0.218, 0.05, 0.105, 252)
  site.put(ring(0.213, 0.0125).at(0, 0.098, 0), bronze)
  site.put(cone(0.09, 0.116, 0.19, 0.186), wetDark)
  for (let i = 0; i < 4; i++) site.put(rock(0.034, 0.026, 0.034, 255 + i, 11, 0.12), wetDark, at(0, 0.06, 0, 45 + i * 90).multiply(at(0, 0, 0.222)))
  return [site.piece]
}

/** A heap of nets with its floats. */
function nets(): Piece[] {
  const site = new Site(new Piece(0.0076))
  const heap = new Solid((x, y, z) => {
    const r = Math.hypot(x, z)
    const hill = 0.19 * Math.exp(-((r / 0.13) ** 2)) + 0.05 * Math.max(0, 1 - r / 0.23) + 0.025 * noise(x * 12, 0, z * 12, 261)
    return Math.max((y - hill) * 0.6, spill(x, z, 0.21, 5) * 0.7, -y)
  }, 0.3)
  const knots = (x: number, z: number) => {
    const [a, b] = [(x + z) * 24 + noise(x * 9, 0, z * 9, 262), (x - z) * 24 + noise(x * 9, 1, z * 9, 263)]
    return Math.min(Math.abs(a - Math.round(a)), Math.abs(b - Math.round(b)))
  }
  const cord: Tones = [rgb(0x2a2a35), rgb(0x8f8260), rgb(0xe6d6a0)]
  site.put(heap, made({
    colors: cord,
    relief: (x, _, z) => 0.0065 * step(0.24, 0.08, knots(x, z)),
    over: (color, { x, z }) => blend(blend(color, rgb(0x232a3a), step(0.1, 0.24, knots(x, z)) * 0.85), cord[2], step(0.09, 0.02, knots(x, z)) * 0.2),
  }))
  const floats: Material[] = [glossy([rgb(0x5a1020), rgb(0xc8402c), rgb(0xffa070)], 0.4), glossy(GREEN, 0.2), glossy([rgb(0x6a4a28), rgb(0xd8b060), rgb(0xfff0b0)], 0.5)]
  for (const [i, [x, y, z, r]] of ([[0.12, 0.075, 0.1, 0.045], [-0.1, 0.12, 0.09, 0.042], [0.03, 0.2, -0.0, 0.048], [-0.15, 0.05, -0.08, 0.04], [0.17, 0.045, -0.06, 0.04], [0.0, 0.05, 0.19, 0.036]] as const).entries()) {
    site.put(ball(r).at(x, y, z), floats[i % 3]!).put(ring(r * 0.98, 0.0085), rope(), at(x, y, z, i * 50, 30, i * 40))
  }
  site.put(curved([[-0.21, 0.018, 0.05, 0.0175], [-0.15, 0.028, 0.17, 0.0175], [-0.02, 0.018, 0.22, 0.0175], [0.13, 0.02, 0.195, 0.0175], [0.215, 0.018, 0.1, 0.0175]]), rope())
  return [site.piece]
}

/** A coil of rope with its hook. */
function coil(): Piece[] {
  const site = new Site(new Piece(0.0072))
  const hemp = made({
    colors: [rgb(0x4a2c1c), rgb(0xb08a55), rgb(0xf6d79a)],
    rough: 0.9,
    relief: (x, y, z) => 0.0035 * Math.sin(Math.atan2(x, z) * 46 + y * 90),
    over: (color, { x, y, z }) => blend(color, rgb(0x3a2018), step(-0.2, -0.9, Math.sin(Math.atan2(x, z) * 46 + y * 90)) * 0.75),
  })
  for (const [i, [y, r]] of ([[0.028, 0.18], [0.03, 0.128], [0.078, 0.165], [0.08, 0.115], [0.126, 0.15], [0.17, 0.138]] as const).entries()) {
    site.put(ring(r, 0.0295), hemp, at(0.008 * noise(i, 0, 0, 7), y, 0.008 * noise(i, 1, 0, 7), i * 60, 2 * noise(i, 2, 0, 7), 2 * noise(i, 3, 0, 7)))
  }
  site.put(curved([[0.1, 0.185, 0.09, 0.027], [0.165, 0.165, 0.125, 0.026], [0.205, 0.09, 0.145, 0.025], [0.205, 0.03, 0.18, 0.024]]), rope())
  site.put(curved([[0.2, 0.034, 0.2, 0.021], [0.12, 0.034, 0.23, 0.021], [0.045, 0.034, 0.222, 0.021], [0.015, 0.034, 0.175, 0.019], [0.045, 0.034, 0.14, 0.013], [0.075, 0.034, 0.15, 0.005]]), bronze)
  return [site.piece]
}

/** Black water, with the light on one side. */
function puddle(): Piece[] {
  const site = new Site(new Piece(0.0068))
  const water: Material = {
    paint(place) {
      const { x, z } = place
      const deep = -spill(x, z, 0.19, 7)
      // Two rings where a drop fell, and the sky on the side that looks away.
      const far = Math.hypot(x - 0.045, z + 0.03) + 0.004 * noise(x * 20, 0, z * 20, 271)
      const ripple = Math.max(step(0.006, 0.002, Math.abs(far - 0.035)), step(0.005, 0.001, Math.abs(far - 0.075)) * 0.5)
      const sky = step(0.0, 0.5, noise(x * 6 + z * 6, 3, x * 3 - z * 3, 272) - (x + z) * 1.6)
      let color = blend(rgb(0x070817), rgb(0x2a3a48), sky * 0.6)
      color = blend(color, rgb(0xa9c4cf), ripple * 0.5 + step(0.014, 0.003, deep) * 0.35)
      return { color, rough: 0.07, metal: 0 }
    },
  }
  site.put(flat(0.2, 7, 0.0085), water)
  for (const [x, z, r] of [[0.2, 0.06, 0.028], [-0.18, -0.13, 0.034], [-0.21, 0.09, 0.022], [0.09, -0.2, 0.025]] as const) site.put(rock(r, r * 0.55, r * 0.8, 273, 11, 0.12).at(x, 0.008, z), wet)
  return [site.piece]
}

/** What the moths leave: dust, and scraps of wings. */
function dust(): Piece[] {
  const site = new Site(new Piece(0.0062))
  site.put(flat(0.18, 9, 0.016), made({
    colors: [rgb(0x4c4258), rgb(0x9c90a4), rgb(0xe8dcd8)],
    rough: 1,
    relief: (x, y, z) => 0.003 * noise(x * 30, y, z * 30, 281),
    over: (color, { x, z }) => blend(color, rgb(0xf0cf7a), step(0.3, 0.7, noise(x * 75, 0, z * 75, 282)) * 0.5),
  }))
  // The eye that the great moth has on each wing.
  const wing: Material = {
    paint(place) {
      const { x, y, edge } = place
      const eye = Math.hypot(x * 1.1, y - 0.11)
      let color = blend(moth[1], moth[2], step(-0.3, 0.5, noise(x * 22, y * 9, 0, 283)) * 0.6 + edge * 0.3)
      color = blend(color, moth[0], step(0.6, 0.95, Math.sin(y * 120 + Math.abs(x) * 60)) * 0.45)
      color = blend(color, rgb(0x2a1838), step(0.034, 0.029, eye))
      color = blend(color, rgb(0xe8691c), step(0.026, 0.022, eye))
      color = blend(color, rgb(0x1a1020), step(0.0125, 0.0095, eye))
      return { color, rough: 0.9, metal: 0 }
    },
  }
  for (const [x, z, turn, w, long] of [[-0.03, 0.06, 40, 0.062, 0.19], [0.04, -0.03, 200, 0.055, 0.17], [-0.09, -0.06, 300, 0.043, 0.13], [0.09, 0.11, 95, 0.036, 0.11]] as const) {
    site.put(feather(w, long, 0.0085), wing, at(x, 0.025, z, turn, 84))
  }
  return [site.piece]
}

// The palace of the masks: marble, gold, wine and nobody who sits.

const white = marble()
const wineCloth = damask(WINE, 0.12)
const paper = damask(DAMASK, 0.17)
const velvet = soft(WINE, 0.75)
const violet = soft(VIOLET, 0.75)
const linen = soft(LINEN)
const wax = soft(WAX, 0.5)
const mask = glossy([rgb(0x8d80a8), rgb(0xf0e8e4), rgb(0xffffff)], 0.3)

function flameless(site: Site, tall: number, r: number): void {
  site.put(cone(0, tall, r, r * 0.92).add(ball(r * 0.5).at(r * 0.8, tall * 0.72, 0), 0.01).add(egg(r * 0.4, r * 1.1, r * 0.4).at(-r * 0.4, tall * 0.7, r * 0.8), 0.01), wax)
  site.put(limb([0, tall, 0], [0.002, tall + 0.018, 0], 0.0045, 0.0035), soft(NIGHT)).put(egg(r * 0.62, r * 1.5, r * 0.62).at(0.002, tall + 0.014 + r * 1.3, 0), lit(HOT, 0.75))
}

const plum = marble([rgb(0x1c0b28), rgb(0x3e1d3e), rgb(0x85587a)])
function ballPost(): Piece[] {
  const site = new Site(new Piece(0.0078))
  site.put(box(0.162, 0.05, 0.162, 0.014).at(0, 0.05, 0), white)
  site.put(box(0.142, 0.42, 0.142, 0.012).at(0, 0.5, 0), plum)
  for (const turn of [0, 90, 180, 270]) {
    const side = site.from(at(0, 0, 0, turn))
    // A frame of gold with a mask in it.
    side.put(box(0.108, 0.31, 0.02, 0.008).cut(box(0.084, 0.286, 0.1)).at(0, 0.5, 0.142), brass)
    side.put(gem(0.05, 0.075, 0.022).at(0, 0.5, 0.145), brass)
  }
  site.put(box(0.158, 0.018, 0.158, 0.008).at(0, 0.118, 0), brass).put(box(0.16, 0.026, 0.16, 0.012).at(0, 0.93, 0), brass)
  site.put(box(0.17, 0.02, 0.17, 0.011).at(0, 0.965, 0), plum).put(cone(0.98, 1.0, 0.09, 0.06), brass).put(egg(0.05, 0.058, 0.05).at(0, 1.035, 0), brass)
  return [site.piece]
}
function ballArm(): Piece[] {
  const site = new Site(new Piece(0.0078))
  site.put(curtain(() => 0.108, () => 0.94, 0.95), joined(paper, MEET))
  const rail = (y: number, tall: number, deep: number, material: Material) => {
    const { frame } = between([0, y, 0], [1, y, 0])
    site.put(box(tall, 0.4, deep, 0.01).at(0, 0.4, 0).keep(box(1, MEET, 1)), joined(material, MEET, 'y'), frame)
  }
  rail(0.045, 0.045, 0.14, white)
  rail(0.105, 0.014, 0.131, brass)
  rail(0.95, 0.024, 0.142, plum)
  rail(0.915, 0.0135, 0.148, brass)
  for (const z of [1, -1]) {
    // A curtain that falls from the cornice, open where the tiles meet.
    const drape = new Solid((x, y, c) => {
      const t = Math.max(0, Math.min(1, (0.9 - y) / 0.5))
      const pull = y > 0.42 ? 0.118 - 0.07 * t * t : 0.048 + 0.045 * Math.min(1, (0.42 - y) / 0.2)
      const fold = 0.0125 * Math.cos((x / Math.max(0.03, pull)) * 9.4)
      const side = Math.abs(x) - pull
      return Math.max(Math.abs(c - fold) - 0.0175, side, Math.abs(y - 0.51) - 0.39) * 0.55
    }, 0.45, 0, 0.51, 0)
    site.put(drape, velvet, at(0.11, 0, z * 0.121))
    site.put(ring(0.05, 0.0135).bend((x, y, c) => [x, y, c * 1.7], 0.6), brass, at(0.11, 0.42, z * 0.121))
    site.put(egg(0.0175, 0.034, 0.0175).at(0.11, 0.36, z * 0.152), brass)
    site.put(box(0.014, 0.35, 0.013, 0.005).at(0.246, 0.52, z * 0.108).keep(box(MEET, 2, 1)), joined(brass, MEET))
  }
  return [site.piece]
}

/** White marble with gold and a garland around it. */
function ballColumn(): Piece[] {
  const site = new Site(new Piece(0.0078))
  site.put(box(0.2, 0.04, 0.2, 0.014).at(0, 0.04, 0), white).put(ring(0.142, 0.032).at(0, 0.1, 0), white).put(ring(0.137, 0.0175).at(0, 0.142, 0), brass)
  const shaft = cone(0.12, 0.98, 0.133, 0.116).bend((x, y, z) => {
    const k = 1 + 0.045 * Math.abs(Math.sin(Math.atan2(x, z) * 6))
    return [x * k, y, z * k]
  }, 0.88, 0.01)
  site.put(shaft, white)
  site.put(ring(0.122, 0.0175).at(0, 0.95, 0), brass).put(cone(0.96, 1.03, 0.122, 0.178), brass).put(box(0.192, 0.026, 0.192, 0.012).at(0, 1.05, 0), white)
  for (let i = 0; i < 4; i++) site.put(ring(0.032, 0.0145).turn(90, 0, 0), brass, at(0, 1.0, 0, 45 + i * 90).multiply(at(0, 0, 0.175)))
  // Leaves and roses that climb around it.
  const green = soft(LEAF)
  for (let i = 0; i < 26; i++) {
    const a = i * 0.42 - 0.8
    const y = 0.24 + i * 0.0255
    const garland = site.from(at(0, y, 0, (a * 180) / Math.PI)).from(at(0, 0, 0.137 - y * 0.012))
    if (i % 4 === 2) garland.put(ball(0.0275), velvet).put(ring(0.0145, 0.0075), wineCloth, at(0, 0, 0.022, 0, 80))
    else garland.put(egg(0.036, 0.021, 0.0165), green, at(0, 0, 0, 0, 0, 25 + 40 * noise(i, 0, 0, 91)))
  }
  return [site.piece]
}

/** Round, with a cloth down to the ground, and what is left of the feast. */
function table(): Piece[] {
  const site = new Site(new Piece(0.0076))
  const top = 0.35
  site.put(folds(cone(0, top, 0.236, 0.205), 0, top * 0.92, 11, 0.075), linen)
  site.put(cone(top - 0.012, top + 0.008, 0.212, 0.212).grow(0.003), linen)
  site.put(folds(tube(top - 0.12, top - 0.004, 0.226, 0.215, 0.012), 0, top, 11, 0.075), wineCloth).put(ring(0.213, 0.009).at(0, top - 0.003, 0), brass)
  const on = site.from(at(0, top + 0.01, 0))
  // A cake on its stand.
  on.put(cone(0, 0.045, 0.034, 0.018), brass).put(cone(0.04, 0.054, 0.098, 0.102), brass)
  on.put(cone(0.052, 0.115, 0.078, 0.075), soft([rgb(0x9a4a5a), rgb(0xf0b8b0), rgb(0xfff0e4)])).put(cone(0.112, 0.16, 0.052, 0.049), linen)
  for (let i = 0; i < 9; i++) on.put(ball(0.0155).at(Math.sin(i * 0.7) * 0.074, 0.117, Math.cos(i * 0.7) * 0.074), linen)
  on.put(ball(0.0215).at(0, 0.176, 0), velvet)
  // Goblets, plates and a candle.
  for (const [x, z] of [[0.13, 0.095], [-0.06, 0.158]] as const) goblet(on.from(at(x, 0, z)), 0.8, velvet)
  on.put(cone(0, 0.0095, 0.04, 0.05), white, at(0.148, 0, -0.03)).put(cone(0, 0.0095, 0.04, 0.05), white, at(-0.142, 0, 0.055))
  on.put(ball(0.019).at(-0.142, 0.022, 0.055), velvet).put(ball(0.017).at(-0.12, 0.02, 0.07), soft(VIOLET))
  on.put(dish(0.034, 0.013, 0.005), brass, at(-0.115, 0, -0.115))
  flameless(on.from(at(-0.115, 0.005, -0.115)), 0.1, 0.018)
  return [site.piece]
}
function goblet(site: Site, size: number, wine: Material): void {
  const s = size
  site.put(cone(0, 0.012 * s, 0.03 * s, 0.022 * s), brass).put(cone(0.008 * s, 0.05 * s, 0.008 * s, 0.009 * s), brass)
  site.put(egg(0.033 * s, 0.045 * s, 0.033 * s).between(-1, 0.018 * s).cut(ball(0.024 * s).at(0, 0.03 * s, 0)).at(0, 0.082 * s, 0), brass)
  site.put(cone(0.078 * s, 0.092 * s, 0.024 * s, 0.026 * s), wine)
}

/** As tall as a person. What it shows is not always who stands there. */
function mirror(): Piece[] {
  const site = new Site(new Piece(0.0078))
  const stand = site.from(at(0, 0, 0, 45))
  const oval = (a: number, b: number, deep: number) => new Solid((x, y, z) => {
    const near = Math.hypot(x / a, y / b)
    return Math.max((near - 1) * Math.min(a, b) * 0.85, Math.abs(z) - deep)
  }, b)
  const glass = stand.from(at(0, 0.56, 0, 0, -5))
  const silver: Tones = [rgb(0x1a2458), rgb(0x5878b8), rgb(0xe4f2ff)]
  glass.put(oval(0.17, 0.37, 0.012), {
    paint({ x, y, edge }) {
      const band = step(0.02, 0.05, Math.sin((x * 0.8 + y * 0.55) * 17)) * step(0.35, 0.2, Math.abs(y + 0.05))
      let color = blend(silver[0], silver[1], step(-0.35, 0.35, y + 0.15 * noise(x * 6, y * 5, 0, 95)))
      color = blend(color, silver[2], band * 0.5 + edge * 0.3)
      // A white face with nothing in its eyes, deep in the glass.
      const [u, v] = [x / 0.062, (y - 0.09) / 0.085]
      const face = Math.hypot(u, v < 0 ? v * 0.8 : v)
      const eyes = Math.hypot((Math.abs(u) - 0.42) / 0.26, (v - 0.12) / 0.17)
      color = blend(color, rgb(0xe8e4f0), step(1.05, 0.9, face) * 0.8)
      color = blend(color, rgb(0x120a26), step(1.1, 0.9, eyes) * step(1, 0.9, face))
      return { color, rough: 0.08, metal: 0.1 }
    },
  })
  glass.put(oval(0.2, 0.402, 0.031).cut(oval(0.165, 0.365, 1)).grow(-0.006).grow(0.006), brass).put(oval(0.185, 0.385, 0.022).at(0, 0, -0.018), soft(DAMASK))
  // Curls, a mask on the top and two feet like claws.
  for (const s of [1, -1]) {
    glass.put(curved([[s * 0.02, 0.425, 0, 0.03], [s * 0.09, 0.405, 0, 0.028], [s * 0.15, 0.345, 0.004, 0.023], [s * 0.2, 0.36, 0.008, 0.02], [s * 0.195, 0.405, 0.008, 0.016], [s * 0.165, 0.4, 0.008, 0.012]]), brass)
    glass.put(curved([[s * 0.19, 0.09, 0, 0.018], [s * 0.235, 0.04, 0, 0.022], [s * 0.235, -0.03, 0, 0.022], [s * 0.19, -0.08, 0, 0.016]]), brass)
    stand.put(curved([[s * 0.13, 0.27, -0.01, 0.027], [s * 0.2, 0.17, 0, 0.027], [s * 0.17, 0.07, 0.03, 0.025], [s * 0.21, 0.026, 0.085, 0.026]]), brass)
    stand.put(trail([[s * 0.17, 0.08, 0, 0.022], [s * 0.18, 0.026, -0.09, 0.022]], 0.02), brass)
  }
  pole(stand, [-0.17, 0.09, 0], [0.17, 0.09, 0], 0.0185, 0.0185, brass)
  face(glass.from(at(0, 0.435, 0.02)), 0.95, mask, soft(NIGHT))
  return [site.piece]
}

/** A mask that looks along z, about 0.12 tall. */
function face(site: Site, size: number, skin: Material, eyes: Material): void {
  const s = size
  const shell = egg(0.047 * s, 0.062 * s, 0.034 * s).add(limb([0, 0.012 * s, 0.03 * s], [0, -0.012 * s, 0.038 * s], 0.006 * s, 0.009 * s), 0.012 * s)
  const holes = [1, -1].map((x) => egg(0.0165 * s, 0.0105 * s, 0.03 * s).turn(0, 0, x * 12).at(x * 0.0205 * s, 0.012 * s, 0.036 * s))
  site.put(shell.cut(holes[0]!, 0.003).cut(holes[1]!, 0.003).cut(box(0.1, 0.1, 0.05).at(0, 0, -0.055)), skin)
  site.put(egg(0.041 * s, 0.054 * s, 0.024 * s), eyes)
  site.put(egg(0.0145 * s, 0.0055 * s, 0.008 * s).at(0, -0.034 * s, 0.0275 * s), soft(WINE))
}

function candelabrum(): Piece[] {
  const site = new Site(new Piece(0.0074))
  site.put(cone(0, 0.035, 0.145, 0.125).grow(0.004), brass).put(cone(0.03, 0.09, 0.09, 0.034), brass)
  for (let i = 0; i < 3; i++) site.put(trail([[0, 0.06, 0.07, 0.03], [0, 0.035, 0.15, 0.028], [0, 0.026, 0.195, 0.03]], 0.02), brass, at(0, 0, 0, i * 120 + 45))
  site.put(cone(0.08, 0.72, 0.0265, 0.0215), brass)
  for (const [y, r] of [[0.13, 0.043], [0.33, 0.04], [0.55, 0.038], [0.7, 0.045]] as const) site.put(egg(r, r * 0.72, r).at(0, y, 0), brass)
  const cup = (x: number, y: number, z: number, tall: number) => {
    const holder = site.from(at(x, y, z))
    holder.put(dish(0.044, 0.026, 0.008), brass).put(ball(0.0215).at(0, -0.004, 0), brass)
    flameless(holder.from(at(0, 0.008, 0)), tall, 0.0195)
  }
  for (let i = 0; i < 5; i++) {
    const a = i * 1.2566 + 0.785
    const [x, z] = [Math.sin(a), Math.cos(a)]
    site.put(curved([[0, 0.6, 0, 0.022], [x * 0.08, 0.545, z * 0.08, 0.021], [x * 0.165, 0.59, z * 0.165, 0.019], [x * 0.185, 0.7, z * 0.185, 0.017]]), brass)
    site.put(ball(0.0185).at(x * 0.11, 0.515, z * 0.11), glossy(WINE))
    cup(x * 0.185, 0.71, z * 0.185, 0.085 + 0.02 * noise(i, 0, 0, 97))
  }
  cup(0, 0.77, 0, 0.12)
  return [site.piece]
}

/** Empty: whoever sat there is dancing. */
function armchair(): Piece[] {
  const site = new Site(new Piece(0.0076))
  const seat = site.from(at(0, 0, 0, 45))
  for (const x of [1, -1]) {
    seat.put(trail([[x * 0.15, 0.17, 0.13, 0.032], [x * 0.165, 0.08, 0.15, 0.022], [x * 0.17, 0.024, 0.165, 0.028]], 0.015), brass)
    seat.put(trail([[x * 0.14, 0.17, -0.12, 0.03], [x * 0.15, 0.024, -0.15, 0.026]], 0.015), brass)
    // The arms end in a curl.
    seat.put(box(0.03, 0.085, 0.125, 0.022).at(x * 0.172, 0.26, 0.0), wineCloth)
    seat.put(curved([[x * 0.172, 0.41, -0.1, 0.0265], [x * 0.175, 0.36, 0.02, 0.0265], [x * 0.178, 0.36, 0.13, 0.029], [x * 0.178, 0.318, 0.158, 0.027], [x * 0.178, 0.296, 0.125, 0.018]]), brass)
  }
  seat.put(box(0.178, 0.032, 0.15, 0.016).at(0, 0.18, 0), brass).put(box(0.15, 0.042, 0.14, 0.036).at(0, 0.238, 0.01), velvet)
  // A tall back in the shape of a shield, with buttons.
  const back = seat.from(at(0, 0.25, -0.125, 0, -7))
  const tall = (w: number, h: number, deep: number) => box(w, h, deep, Math.min(deep, 0.028)).at(0, h, 0).add(egg(w * 0.72, 0.09, deep).at(0, h * 2 - 0.01, 0), 0.03)
  back.put(tall(0.168, 0.215, 0.032), brass).put(tall(0.133, 0.193, 0.022).at(0, 0.012, 0.022), wineCloth)
  for (const [x, y] of [[0, 0.14], [0.07, 0.22], [-0.07, 0.22], [0, 0.3], [0.07, 0.37], [-0.07, 0.37]] as const) back.put(rivet(0.0145), brass, at(x, y, 0.045))
  for (const x of [1, -1]) back.put(ball(0.0365).at(x * 0.158, 0.435, 0), brass)
  back.put(gem(0.043, 0.055, 0.024).at(0, 0.53, 0.005), brass).put(ball(0.0215).at(0, 0.53, 0.021), glossy(WINE))
  // Somebody left a mask on it.
  face(seat.from(at(0.03, 0.302, 0.06, 15, -68)), 1.1, mask, soft(NIGHT))
  return [site.piece]
}

/** Low heaps to walk through. */
function cushions(): Piece[] {
  const site = new Site(new Piece(0.0074))
  const pillow = (x: number, y: number, z: number, w: number, turn: number, tilt: number, roll: number, cloth: Material) => {
    const one = site.from(at(x, y, z, turn, tilt, roll))
    const solid = new Solid((a, b, c) => {
      const [u, v] = [Math.min(1, Math.abs(a) / w), Math.min(1, Math.abs(c) / w)]
      const thick = 0.052 * Math.sqrt(Math.max(0, (1 - u ** 3) * (1 - v ** 3))) + 0.004
      // The sides go in, the corners come out.
      const wide = w * (1 - 0.1 * (1 - Math.max(u, v) * Math.min(u, v)))
      return Math.max((Math.abs(b) - thick) * 0.55, Math.abs(a) - wide, Math.abs(c) - wide) * 0.8
    }, w * 1.45)
    one.put(solid, cloth)
    for (const a of [1, -1]) for (const c of [1, -1]) one.put(ball(0.0145).at(a * w * 0.97, 0, c * w * 0.97), brass)
    one.put(egg(0.0165, 0.009, 0.0165).at(0, 0.053, 0), brass)
  }
  pillow(-0.09, 0.045, -0.08, 0.115, 12, 0, 0, wineCloth)
  pillow(0.115, 0.045, 0.0, 0.105, -24, 0, 0, violet)
  pillow(-0.06, 0.05, 0.13, 0.095, 40, -6, 0, soft([rgb(0x8a4a14), rgb(0xe0a030), rgb(0xffe48a)], 0.7))
  pillow(0.0, 0.135, -0.02, 0.1, 30, 10, 8, velvet)
  pillow(0.13, 0.05, 0.155, 0.07, 70, 0, -4, linen)
  return [site.piece]
}

/** What was drunk, and who did not carry it back. */
function goblets(): Piece[] {
  const site = new Site(new Piece(0.0066))
  // A tray of gold on the ground, with a bottle and two goblets.
  const tray = site.from(at(-0.055, 0, -0.06))
  tray.put(cone(0, 0.0175, 0.152, 0.162), brass).put(ring(0.158, 0.0115).at(0, 0.0175, 0), brass)
  const bottle = (one: Site, colors: Tones) => {
    one.put(cone(0, 0.13, 0.046, 0.05).grow(0.003).add(cone(0.12, 0.25, 0.0205, 0.0165), 0.05), glossy(colors, 0.14))
    one.put(cone(0.235, 0.272, 0.0205, 0.0195), soft(WINE)).put(box(0.032, 0.03, 0.011, 0.004).at(0, 0.07, 0.045), linen)
  }
  bottle(tray.from(at(-0.06, 0.018, -0.05, 45)), GREEN)
  goblet(tray.from(at(0.06, 0.018, -0.035)), 1.25, velvet)
  goblet(tray.from(at(-0.01, 0.018, 0.075)), 1.15, glossy([rgb(0x9a5a10), rgb(0xf0b83c), rgb(0xfff0a0)]))
  bottle(site.from(at(-0.09, 0.05, 0.185, 90, 90)), [rgb(0x2a0a30), rgb(0x6a2468), rgb(0xe098d0)])
  goblet(site.from(at(0.165, 0.036, -0.03, 8, 84)), 1.1, soft(NIGHT))
  site.put(flat(0.05, 3, 0.009).at(0.175, 0, 0.115), glossy(WINE, 0.1))
  return [site.piece]
}

/** Flat on the ground. */
function masks(): Piece[] {
  const site = new Site(new Piece(0.0058))
  const eyes = soft(NIGHT)
  face(site.from(at(-0.09, 0.026, -0.06, 25, -80)), 1.5, mask, eyes)
  face(site.from(at(0.105, 0.026, 0.06, -30, -76)), 1.45, brass, eyes)
  face(site.from(at(-0.05, 0.022, 0.145, 80, -82)), 1.2, glossy(WINE, 0.35), eyes)
  // Feathers of the one with gold, and a ribbon.
  for (const [i, turn] of [-34, -12, 10, 32].entries()) site.put(feather(0.0235, 0.15, 0.0075), i % 2 ? violet : velvet, at(0.105, 0.02 + i * 0.002, 0.06, -30 + 180 + turn, 86).multiply(at(0, 0.055, 0)))
  site.put(curved([[-0.16, 0.012, -0.02, 0.0095], [-0.2, 0.014, 0.05, 0.0095], [-0.14, 0.012, 0.08, 0.0095], [-0.17, 0.012, 0.15, 0.0085]]), velvet)
  site.put(curved([[-0.03, 0.012, -0.12, 0.0095], [0.05, 0.014, -0.17, 0.0095], [0.1, 0.012, -0.12, 0.0095], [0.17, 0.012, -0.15, 0.0085]]), violet)
  return [site.piece]
}

/** Paper and petals, thinly spread. */
function confetti(): Piece[] {
  const site = new Site(new Piece(0.0058))
  const colors: Material[] = [velvet, brass, violet, soft([rgb(0x0e4a5a), rgb(0x2aa7a4), rgb(0xb0fff0)]), linen, soft([rgb(0x8a2a4a), rgb(0xf08aa0), rgb(0xffe0e0)])]
  const next = dice(131)
  for (let i = 0; i < 34; i++) {
    const [a, out] = [i * 2.4, 0.038 * Math.sqrt(i + 0.3)]
    const place = at(Math.sin(a) * out, 0.0095 + 0.004 * next(), Math.cos(a) * out, next() * 360, 14 * (next() - 0.5), 14 * (next() - 0.5))
    const s = 0.011 + 0.007 * next()
    site.put(i % 3 === 0 ? egg(s * 1.35, 0.0055, s) : box(s, 0.005, s * 0.75, 0.002), colors[i % 6]!, place)
  }
  // Two streamers that unrolled.
  for (const [side, material] of [[1, colors[3]!], [-1, velvet]] as const) {
    site.put(trail(Array.from({ length: 22 }, (_, i) => {
      const t = i / 21
      return [side * (0.03 + 0.17 * t) + 0.02 * Math.cos(i * 0.9), 0.012, side * 0.12 - side * 0.2 * t + 0.03 * Math.sin(i * 0.9), 0.0095] as const
    }), 0.004), material)
  }
  return [site.piece]
}

const wall = (sculpt: () => Piece[]): Model => ({ sculpt, triangles: 1_500, size: 512, teams: 1, scale: 2 })
/** With less than 2 as `scale`, what would stick out of its tile stays in it. */
const prop = (sculpt: () => Piece[], triangles = 2_000, scale = 2): Model => ({ sculpt, triangles, size: 512, teams: 1, scale })

export const DUNGEONS: Record<string, Model> = {
  'dragon-post': wall(dragonPost),
  'dragon-arm': wall(dragonArm),
  'tower-post': wall(towerPost),
  'tower-arm': wall(towerArm),
  'ball-post': wall(ballPost),
  'ball-arm': wall(ballArm),
  'dragon-1': prop(rib),
  'dragon-2': prop(fangs, 2_000, 1.84),
  'dragon-3': prop(cocoon),
  'dragon-4': prop(windpipe, 2_000, 1.8),
  'dragon-5': prop(eggs),
  'dragon-6': prop(membranes, 2_000, 1.7),
  'dragon-7': prop(hairs, 2_000, 1.7),
  'dragon-8': prop(bones, 1_500),
  'dragon-9': prop(emberPool, 1_000),
  'light-1': prop(lightColumn),
  'light-2': prop(barrels, 2_000, 1.84),
  'light-3': prop(lens),
  'light-4': prop(mothCocoons),
  'light-5': prop(lightPlinth, 1_000),
  'light-6': prop(nets),
  'light-7': prop(coil),
  'light-8': prop(puddle, 800),
  'light-9': prop(dust, 1_000),
  'ball-1': prop(ballColumn),
  'ball-2': prop(table),
  'ball-3': prop(mirror),
  'ball-4': prop(candelabrum),
  'ball-5': prop(armchair, 2_000, 1.86),
  'ball-6': prop(cushions, 2_000, 1.82),
  'ball-7': prop(goblets),
  'ball-8': prop(masks, 1_500, 1.74),
  'ball-9': prop(confetti, 1_200),
}
