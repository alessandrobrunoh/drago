/**
 * What the pictures of the ground are painted with. A layer is first modelled, as if
 * it was clay: `relief` is its height, and `paint` its colours without any light. Then
 * `light` shades it as the painted scene does, `strokes` goes over it with the brush,
 * and `pack` writes it for the game. Everything goes on from one side of the picture to
 * the opposite one, so a layer can be repeated without a seam.
 */

export type Rgb = readonly [number, number, number]
export type Field = Float32Array<ArrayBuffer>

/** Pixels on each side of a layer, that covers four metres. It has to be a power of two. */
export const SIZE = 512
const COUNT = SIZE * SIZE
const TURN = Math.PI * 2
/** What is upwards on the screen: the camera is turned by 45 degrees. */
const AWAY = -Math.PI * 0.75

export const rgb = (hex: number): Rgb => [(hex >> 16) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255]
export const clamp = (x: number, low = 0, high = 1): number => (x < low ? low : x > high ? high : x)
export const mix = (a: number, b: number, t: number): number => a + (b - a) * t
export const smooth = (from: number, to: number, x: number): number => {
  const t = clamp((x - from) / (to - from))
  return t * t * (3 - 2 * t)
}
export const blend = (a: Rgb, b: Rgb, t: number): Rgb => [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
/** A colour of a list that goes from the darkest to the lightest. */
export function shade(tones: readonly Rgb[], t: number): Rgb {
  const at = clamp(t, 0, 0.9999) * (tones.length - 1)
  const low = Math.floor(at)
  return blend(tones[low]!, tones[low + 1]!, at - low)
}

// ---------------------------------------------------------------- chance and noise

export function hash(x: number, y: number, seed: number): number {
  let h = Math.imul(x, 0x27d4eb2d) ^ Math.imul(y, 0x165667b1) ^ Math.imul(seed, 0x85ebca6b)
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d)
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39)
  return ((h ^ (h >>> 15)) >>> 0) / 4294967296
}

export type Dice = (low?: number, high?: number) => number

export function dice(seed: number): Dice {
  let count = 0
  return (low = 0, high = 1) => low + (high - low) * hash(count++, 31, seed)
}

const wrap = (i: number, n: number): number => ((i % n) + n) % n
const LAST = SIZE - 1
const pixel = (x: number, y: number): number => (y & LAST) * SIZE + (x & LAST)

export const field = (make: (x: number, y: number, i: number) => number): Field => {
  const out = new Float32Array(COUNT)
  for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) out[i] = make(x, y, i)
  return out
}

/** Soft noise from -1 to 1, with that many spots along x and y. Each octave has twice as many. */
export function cloud(seed: number, across: number, down = across, octaves = 3): Field {
  const out = new Float32Array(COUNT)
  let part = 1
  for (let octave = 0, total = 2 - 2 ** (1 - octaves); octave < octaves; octave++, part /= 2) {
    const [wide, tall] = [across << octave, down << octave]
    const table = Float32Array.from({ length: wide * tall }, (_, i) => (hash(i % wide, Math.floor(i / wide), seed + octave * 17) * 2 - 1) * part / total)
    for (let y = 0, i = 0; y < SIZE; y++) {
      const v = (y / SIZE) * tall
      const row = Math.floor(v)
      const [low, high] = [row * wide, ((row + 1) % tall) * wide]
      const t = smooth(0, 1, v - row)
      for (let x = 0; x < SIZE; x++, i++) {
        const u = (x / SIZE) * wide
        const column = Math.floor(u)
        const next = (column + 1) % wide
        const s = smooth(0, 1, u - column)
        out[i]! += mix(mix(table[low + column]!, table[low + next]!, s), mix(table[high + column]!, table[high + next]!, s), t)
      }
    }
  }
  return out
}

/** Each pixel becomes the middle of a square around it, three times: a round blur. */
export function blur(from: Field, reach: number, times = 3): Field {
  let source = from
  for (let time = 0; time < times * 2; time++) {
    const isDown = time % 2 === 1
    const [step, line] = isDown ? [SIZE, 1] : [1, SIZE]
    const out = new Float32Array(COUNT)
    for (let row = 0; row < SIZE; row++) {
      let sum = 0
      for (let d = -reach; d <= reach; d++) sum += source[row * line + (d & LAST) * step]!
      for (let i = 0; i < SIZE; i++) {
        out[row * line + i * step] = sum / (reach * 2 + 1)
        sum += source[row * line + ((i + reach + 1) & LAST) * step]! - source[row * line + ((i - reach) & LAST) * step]!
      }
    }
    source = out
  }
  return source
}

// ---------------------------------------------------------------- the canvas

export class Ground {
  /** Colours without light. */
  readonly paint: readonly [Field, Field, Field] = [new Float32Array(COUNT), new Float32Array(COUNT), new Float32Array(COUNT)]
  /** Height in pixels. */
  readonly relief: Field = new Float32Array(COUNT)
  /** Where it shines on its own: no shade falls there. */
  readonly glow: Field = new Float32Array(COUNT)

  fill(color: (i: number, x: number, y: number) => Rgb): void {
    for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) this.set(i, color(i, x, y))
  }

  get(i: number): Rgb {
    return [this.paint[0][i]!, this.paint[1][i]!, this.paint[2][i]!]
  }

  set(i: number, color: Rgb, part = 1): void {
    for (let c = 0; c < 3; c++) this.paint[c]![i] = mix(this.paint[c]![i]!, color[c]!, part)
  }

  raise(by: (i: number, x: number, y: number) => number): void {
    for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) this.relief[i]! += by(i, x, y)
  }
}

/** Calls for each pixel of a square around a point, with its distance from it. */
export function around(x: number, y: number, reach: number, call: (i: number, dx: number, dy: number) => void): void {
  for (let py = Math.floor(y - reach); py <= y + reach; py++) for (let px = Math.floor(x - reach); px <= x + reach; px++) call(pixel(px, py), px - x, py - y)
}

/** Points that never lie too near to each other, and only where `where` lets them. */
export function scatter(count: number, apart: number, random: Dice, where: (i: number) => number = () => 1): [number, number][] {
  const found: [number, number][] = []
  const span = (a: number, b: number) => Math.min(Math.abs(a - b), SIZE - Math.abs(a - b))
  for (let tries = 0; found.length < count && tries < count * 40; tries++) {
    const [x, y] = [random(0, SIZE), random(0, SIZE)]
    if (random() > where(pixel(Math.floor(x), Math.floor(y)))) continue
    if (found.every((other) => Math.hypot(span(x, other[0]), span(y, other[1])) > apart)) found.push([x, y])
  }
  return found
}

// ---------------------------------------------------------------- slabs

/** Something divided in pieces: for each pixel, what it needs to know of its own. */
export interface Pieces {
  /** Pixels from the border of the piece. The corners are round. */
  edge: Field
  /** Pixels from its middle. */
  x: Field
  y: Field
  /** Which one it is. */
  name: Uint16Array
}

/** How far each piece goes from its middle, along x and along y. */
export function halves(pieces: Pieces): (readonly [number, number])[] {
  const out: [number, number][] = []
  pieces.name.forEach((name, i) => {
    const half = (out[name] ??= [0, 0])
    half[0] = Math.max(half[0], Math.abs(pieces.x[i]!))
    half[1] = Math.max(half[1], Math.abs(pieces.y[i]!))
  })
  return out
}

/** Pieces as in a broken plate. `bend` is how many pixels their sides wander, in `waves` waves. */
export function shards(seed: number, across: number, down = across, { jitter = 0.8, bend = 6, round = 3, waves = 6 } = {}): Pieces {
  const out: Pieces = { edge: new Float32Array(COUNT), x: new Float32Array(COUNT), y: new Float32Array(COUNT), name: new Uint16Array(COUNT) }
  const [wide, tall] = [SIZE / across, SIZE / down]
  const sites = Array.from({ length: across * down }, (_, k) => [
    (hash(k, 1, seed) - 0.5) * jitter + 0.5,
    (hash(k, 2, seed) - 0.5) * jitter + 0.5,
  ] as const)
  const [aside, along] = [cloud(seed + 5, waves, waves, 3), cloud(seed + 6, waves, waves, 3)]
  const [nearX, nearY, names] = [new Float64Array(25), new Float64Array(25), new Uint16Array(25)]
  // Farther than this no side matters.
  const FAR = 40
  for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) {
    const [px, py] = [x + aside[i]! * bend, y + along[i]! * bend]
    const [column, row] = [Math.floor(px / wide), Math.floor(py / tall)]
    let best = Infinity
    let first = 0
    for (let k = 0; k < 25; k++) {
      const a = column + (k % 5) - 2
      const b = row + Math.trunc(k / 5) - 2
      const name = wrap(b, down) * across + wrap(a, across)
      const site = sites[name]!
      const dx = (a + site[0]) * wide - px
      const dy = (b + site[1]) * tall - py
      nearX[k] = dx
      nearY[k] = dy
      names[k] = name
      const far = dx * dx + dy * dy
      if (far < best) {
        best = far
        first = k
      }
    }
    const [mx, my] = [nearX[first]!, nearY[first]!]
    // A soft minimum of the distances from all the sides makes the corners round.
    let sum = Math.exp(-FAR / round)
    for (let k = 0; k < 25; k++) {
      if (k === first) continue
      const ax = nearX[k]! - mx
      const ay = nearY[k]! - my
      const far = ((mx * 2 + ax) * ax + (my * 2 + ay) * ay) / 2 / (Math.sqrt(ax * ax + ay * ay) || 1)
      if (far < FAR) sum += Math.exp(-far / round)
    }
    out.edge[i] = Math.max(0, -Math.log(sum) * round)
    out.x[i] = -mx
    out.y[i] = -my
    out.name[i] = names[first]!
  }
  return out
}

/** Pieces in rows, as in a wall or in a floor of planks. */
export function courses(seed: number, across: number, down: number, { uneven = 0.4, bend = 2, round = 5 } = {}): Pieces {
  const out: Pieces = { edge: new Float32Array(COUNT), x: new Float32Array(COUNT), y: new Float32Array(COUNT), name: new Uint16Array(COUNT) }
  const [aside, along] = [cloud(seed + 5, 8, 8, 2), cloud(seed + 6, 8, 8, 2)]
  const [wide, tall] = [SIZE / across, SIZE / down]
  // Sides of the pieces in each row, and the lines between the rows.
  const lines = Array.from({ length: down + 1 }, (_, row) => (row + (hash(row % down, 3, seed) - 0.5) * uneven * 0.5) * tall)
  const sides = Array.from({ length: down }, (_, row) =>
    Array.from({ length: across }, (_, k) => (k + (row % 2) * 0.5 + hash(row, 9, seed) * 0.3 + (hash(k, row, seed) - 0.5) * uneven) * wide))
  for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) {
    const px = x + aside[i]! * bend
    let py = y + along[i]! * bend
    if (py < lines[0]!) py += SIZE
    if (py >= lines[down]!) py -= SIZE
    let row = 0
    while (py >= lines[row + 1]!) row++
    const own = sides[row]!
    const at = wrap(px - own[0]!, SIZE) + own[0]!
    let k = across - 1
    while (own[k]! > at) k--
    const [left, right] = [own[k]!, k + 1 < across ? own[k + 1]! : own[0]! + SIZE]
    const [low, high] = [lines[row]!, lines[row + 1]!]
    const [dx, dy] = [Math.min(at - left, right - at), Math.min(py - low, high - py)]
    // Round corners.
    const [cx, cy] = [Math.max(round - dx, 0), Math.max(round - dy, 0)]
    out.edge[i] = Math.max(0, cx > 0 && cy > 0 ? round - Math.hypot(cx, cy) : Math.min(dx, dy))
    out.x[i] = at - (left + right) / 2
    out.y[i] = py - (low + high) / 2
    out.name[i] = row * across + k
  }
  return out
}

export interface Slab {
  tones: readonly (readonly Rgb[])[]
  /** Half of the space between two of them, and the round part of their sides, in pixels. */
  gap: number
  bevel: number
  /** How high they come out, and how much each one leans, in pixels. */
  tall: number
  lean?: number
  /** How deep the flat faces are that somebody has cut on them. */
  cut?: number
  /** Pixels lost along the sides. */
  chips?: number
  /** How much a slab is lighter or darker than the next one. */
  differ?: number
  /** From 0 to 1: how much of a slab there is at a place. */
  where?: (i: number, name: number) => number
}

/** Lays stones or planks over what is already there. */
export function lay(ground: Ground, pieces: Pieces, seed: number, slab: Slab): void {
  const { tones, gap, bevel, tall, lean = 1, cut = 3, chips = 3, differ = 0.3, where } = slab
  const [bites, crumbs, stain, swell] = [cloud(seed + 1, 14, 14, 2), cloud(seed + 2, 40, 40, 2), cloud(seed + 3, 7, 7, 4), cloud(seed + 4, 9, 9, 2)]
  const faces = 5
  const reach = Math.max(...pieces.x.subarray(0, SIZE * 8).map(Math.abs), 20)
  for (let i = 0; i < COUNT; i++) {
    const name = pieces.name[i]!
    const some = where ? where(i, name) : 1
    if (some <= 0.01) continue
    const lost = chips * (0.35 * crumbs[i]! + 2.6 * Math.max(0, bites[i]! - 0.28))
    const edge = pieces.edge[i]! - gap - lost
    const inside = smooth(-0.6, 1, edge) * smooth(0.25, 0.6, some)
    if (inside <= 0) continue
    const [dx, dy] = [pieces.x[i]!, pieces.y[i]!]
    const side = Math.min(edge / bevel, 1)
    // The top is the lowest of some leaning planes, so there is a ridge where two meet.
    let top = Infinity
    for (let k = 0; k < faces; k++) {
      const way = (k + hash(name, k, seed) * 0.8) * (TURN / faces)
      const steep = (0.3 + hash(name, k + 9, seed)) * cut
      top = Math.min(top, steep * (hash(name, k + 20, seed) * 0.7 - (dx * Math.cos(way) + dy * Math.sin(way)) / reach))
    }
    const way = hash(name, 40, seed) * TURN
    const tilt = ((dx * Math.cos(way) + dy * Math.sin(way)) / reach) * lean * 3
    const height = tall * (0.75 + 0.35 * hash(name, 41, seed)) * (1 - (1 - side) ** 2) + (top + tilt + swell[i]! * 0.8) * side
    ground.relief[i] = mix(ground.relief[i]!, ground.relief[i]! * 0.1 + height, inside)
    const own = tones[Math.floor(hash(name, 42, seed) * tones.length)]!
    const tone = 0.52 + (hash(name, 43, seed) - 0.5) * differ + stain[i]! * 0.3 - (1 - side) * 0.06
    ground.set(i, shade(own, tone), inside)
  }
}

// ---------------------------------------------------------------- single things

/** A stone cut in planes, half in the ground. */
export function rock(ground: Ground, x: number, y: number, size: number, tones: readonly Rgb[], random: Dice, buried = 0.35): void {
  const count = Math.floor(random(5, 8))
  const start = random(0, TURN)
  const sides = Array.from({ length: count }, (_, k) => {
    const way = start + ((k + random(-0.25, 0.25)) / count) * TURN
    return [Math.cos(way), Math.sin(way), size * random(0.72, 1.05), random(0.7, 1.5)] as const
  })
  const crown = Array.from({ length: 3 }, () => [random(-0.3, 0.3), random(-0.3, 0.3), size * random(0.42, 0.6)] as const)
  const tone = random(0.35, 0.65)
  const base = ground.relief[pixel(Math.floor(x), Math.floor(y))]!
  around(x, y, size * 1.3 + 3, (i, dx, dy) => {
    let height = Infinity
    for (const [a, b, far, steep] of sides) height = Math.min(height, (far - dx * a - dy * b) * steep)
    for (const [a, b, top] of crown) height = Math.min(height, top + dx * a + dy * b)
    const out = height - size * buried * 0.5
    if (out <= -1) return
    const part = clamp(out + 1)
    ground.relief[i] = Math.max(ground.relief[i]!, mix(ground.relief[i]!, base + Math.max(out, 0) * 0.8, part))
    ground.set(i, shade(tones, tone + (height / size - 0.4) * 0.3), part)
    ground.glow[i]! *= 1 - part
  })
}

/** A bent blade that gets thin at its end, as a brush makes grass. */
export function blade(ground: Ground, x: number, y: number, way: number, long: number, wide: number, bend: number, tones: readonly Rgb[], tone: number, lift: number): void {
  const [c, s] = [Math.cos(way), Math.sin(way)]
  const base = ground.relief[pixel(Math.floor(x), Math.floor(y))]!
  const reach = long / 2 + wide + Math.abs(bend)
  around(x + (c * long) / 2, y + (s * long) / 2, reach, (i, dx, dy) => {
    const [ax, ay] = [dx + (c * long) / 2, dy + (s * long) / 2]
    const t = (ax * c + ay * s) / long
    if (t < 0 || t > 1) return
    const off = -ax * s + ay * c - bend * t * t
    const half = wide * Math.min(1, 0.45 + t * 2) * (1 - t ** 3) ** 0.8
    const part = clamp(half - Math.abs(off) + 0.5)
    if (part <= 0) return
    ground.relief[i] = mix(ground.relief[i]!, base + lift * (0.25 + Math.sin(t * 2.4)) + (1 - Math.abs(off) / (half + 0.5)) * wide * 0.4, part)
    ground.set(i, shade(tones, tone + (t - 0.55) * 0.55), part)
  })
}

/** Blades that come out of the same place and open like a fan, away from who looks. */
export function tuft(ground: Ground, x: number, y: number, long: number, wide: number, tones: readonly Rgb[], tone: number, random: Dice, count = 7, lift = 5): void {
  const lean = AWAY + random(-0.5, 0.5)
  for (let k = 0; k < count; k++) {
    // The outer ones first: those in the middle lie over them.
    const aside = (k % 2 ? 1 : -1) * (1 - k / count) * random(1, 1.7)
    const off = aside * wide * 0.7
    blade(ground, x - Math.sin(lean) * off, y + Math.cos(lean) * off, lean + aside, long * random(0.7, 1.1) * (1 - Math.abs(aside) * 0.2), wide * random(0.8, 1.15), aside * long * random(0.05, 0.25), tones, tone + random(-0.12, 0.12), lift)
  }
}

/** Where the points of a maple leaf look, and how long each one is. */
const POINTS = [[0, 1], [0.95, 0.86], [-0.95, 0.86], [1.95, 0.6], [-1.95, 0.6]] as const

/** A dead leaf: with the points of a maple, or a simple one. */
export function leaf(ground: Ground, x: number, y: number, size: number, tones: readonly Rgb[], random: Dice, isMaple = random() < 0.65): void {
  const way = random(0, TURN)
  const [c, s] = [Math.cos(way), Math.sin(way)]
  const [curl, tone] = [random(-0.2, 0.2), random(0.35, 0.75)]
  const base = ground.relief[pixel(Math.floor(x), Math.floor(y))]!
  around(x, y, size * 1.1, (i, dx, dy) => {
    const [a, b] = [dx * c + dy * s, -dx * s + dy * c]
    const far = Math.hypot(a, b)
    // Pixels from the border, and from the nearest vein.
    let [inside, vein] = [-Infinity, Infinity]
    if (isMaple) {
      const turn = Math.atan2(b, a)
      for (const [look, long] of POINTS) {
        const off = Math.abs(turn - look)
        inside = Math.max(inside, size * (0.26 + (long - 0.26) * Math.max(0, 1 - off / 0.62) ** 1.15) - far)
        vein = Math.min(vein, far * Math.sin(Math.min(off, 1.5)))
      }
    } else {
      inside = size * 0.44 * (1 - (a / size) ** 2) - Math.abs(b)
      vein = Math.abs(b)
    }
    const part = clamp(inside + 0.5)
    if (part <= 0) return
    // Each half beside a vein is a small roof.
    ground.relief[i] = mix(ground.relief[i]!, base + 2.4 + (far / size) ** 2 * size * 0.14 + Math.min(vein, 3) * 0.7 + curl * b, part)
    ground.set(i, shade(tones, tone + (far / size - 0.5) * 0.35 - (vein < 0.9 ? 0.15 : 0)), part)
    ground.glow[i]! *= 1 - part
  })
}

/** How deep it is cut at each pixel, from 0 to 1, by cracks that wander and divide. */
export function cracks(random: Dice, starts: readonly (readonly [number, number])[], long: number, wide: number, forks = 2): Field {
  const out = new Float32Array(COUNT)
  const walk = (x: number, y: number, way: number, left: number, thick: number, more: number): void => {
    const all = left
    while (left > 0) {
      const step = random(12, 30)
      const turn = way + random(-0.6, 0.6)
      const [nx, ny] = [x + Math.cos(turn) * step, y + Math.sin(turn) * step]
      const [from, to] = [thick * Math.sqrt(left / all), thick * Math.sqrt(Math.max(left - step, 0) / all)]
      around((x + nx) / 2, (y + ny) / 2, step / 2 + thick + 1, (i, dx, dy) => {
        const [ax, ay] = [dx + (nx - x) / 2, dy + (ny - y) / 2]
        const t = clamp((ax * (nx - x) + ay * (ny - y)) / (step * step))
        const off = Math.hypot(ax - (nx - x) * t, ay - (ny - y) * t)
        out[i] = Math.max(out[i]!, clamp(1 - off / Math.max(mix(from, to, t), 1.1)))
      })
      if (more > 0 && random() < 0.22) walk(nx, ny, turn + (random() < 0.5 ? -1 : 1) * random(0.6, 1.2), left * random(0.4, 0.7), to * 0.8, more - 1)
      ;[x, y, left] = [nx, ny, left - step]
    }
  }
  for (const [x, y] of starts) {
    const way = random(0, TURN)
    walk(x, y, way, long * random(0.6, 1.2), wide, forks)
    if (random() < 0.6) walk(x, y, way + Math.PI + random(-0.6, 0.6), long * random(0.4, 0.9), wide, forks)
  }
  return out
}

/** Cuts them in what is there, with a dark bottom. */
export function carve(ground: Ground, cut: Field, deep: number, color: Rgb, dark = 0.8): void {
  for (let i = 0; i < COUNT; i++) {
    if (cut[i]! <= 0) continue
    ground.relief[i]! -= cut[i]! * deep
    ground.set(i, color, smooth(0.1, 0.8, cut[i]!) * dark)
  }
}

// ---------------------------------------------------------------- light and brush

/** What the shade does to a colour, and what the warm light adds to it. */
const SHADE: Rgb = [0.46, 0.4, 0.6]
const LIGHT: Rgb = [1, 0.8, 0.54]

export interface Light {
  /** Where it comes from on the picture. */
  from: readonly [number, number]
  /** How strong each part is: planes, hollows, worn edges, shadows. */
  planes: number
  hollows: number
  edges: number
  shadows: number
}

/** Paints light and shade from the relief. */
export function light(ground: Ground, { from: [lx, ly], planes, hollows, edges, shadows }: Light): void {
  const { relief } = ground
  const fine = blur(relief, 1, 1)
  const soft = blur(relief, 3, 2)
  const [near, wide] = [blur(relief, 3), blur(relief, 11)]
  const slope = (of: Field, x: number, y: number, by: number): number => {
    const gx = (of[pixel(x + by, y)]! - of[pixel(x - by, y)]!) / (by * 2)
    const gy = (of[pixel(x, y + by)]! - of[pixel(x, y - by)]!) / (by * 2)
    return -(gx * lx + gy * ly) / Math.sqrt(1 + gx * gx + gy * gy)
  }
  for (let y = 0, i = 0; y < SIZE; y++) for (let x = 0; x < SIZE; x++, i++) {
    const shining = ground.glow[i]!
    const facing = (slope(fine, x, y, 1) * 0.55 + slope(soft, x, y, 2) * 0.75) * planes
    const low = Math.max(0, near[i]! - fine[i]!) * 0.16 + Math.max(0, wide[i]! - near[i]!) * 0.08
    const high = Math.max(0, fine[i]! - near[i]!) * 0.22
    let covered = 0
    for (let k = 2; k <= 14; k += 2) covered = Math.max(covered, fine[pixel(Math.round(x + lx * k), Math.round(y + ly * k))]! - fine[i]! - k * 0.55)
    const dark = clamp(Math.max(-facing, 0) * 1.1 + low * hollows + smooth(0.3, 4, covered) * 0.75 * shadows) * (1 - shining)
    const bright = clamp(Math.max(facing, 0) * 0.8 + high * edges * (0.35 + smooth(-0.1, 0.3, facing))) * (1 - dark) * (1 - shining)
    for (let c = 0; c < 3; c++) {
      const shaded = ground.paint[c]![i]! * mix(1, SHADE[c]!, dark)
      ground.paint[c]![i] = clamp(shaded * (1 + bright * 0.45) + bright * LIGHT[c]! * 0.17)
    }
  }
}

/**
 * Goes over the picture with brushes, from the wide one to the thin one. Each stroke
 * has one colour, that of its middle, and stops where the picture is too different:
 * so forms stay clear and what is flat gets the marks of a hand.
 */
export function strokes(ground: Ground, seed: number, { widths = [22, 13, 7], stray = 0.03, along }: { widths?: readonly number[]; stray?: number; along?: number } = {}): void {
  const random = dice(seed)
  const flow = cloud(seed + 1, 4, 4, 2)
  const bristles = Float32Array.from({ length: 256 }, () => random())
  for (const wide of widths) {
    const model = ground.paint.map((channel) => blur(channel, Math.max(1, Math.round(wide / 7)), 1))
    const source = ground.paint.map((channel) => channel.slice())
    const long = wide * 2.8
    const count = Math.round((COUNT * 1.5) / (long * wide * 0.8))
    for (let n = 0; n < count; n++) {
      const [x, y] = [random(0, SIZE), random(0, SIZE)]
      const middle = pixel(Math.floor(x), Math.floor(y))
      const way = (along ?? -0.5 + flow[middle]! * 2.4) + random(-0.35, 0.35)
      const [c, s] = [Math.cos(way), Math.sin(way)]
      const [a, b] = [(long / 2) * random(0.6, 1.2), (wide / 2) * random(0.7, 1.2)]
      const change = random(-stray, stray)
      const warm = random(-stray, stray) * 0.4
      const color = [model[0]![middle]! + change + warm, model[1]![middle]! + change, model[2]![middle]! + change - warm]
      const hair = Math.floor(random(0, 200))
      around(x, y, a + 1, (i, dx, dy) => {
        const [u, v] = [(dx * c + dy * s) / a, (-dx * s + dy * c) / b]
        const bristle = bristles[(hair + Math.floor((v + 1) * b * 0.4)) & 255]!
        const end = Math.abs(u) + bristle * 0.3
        if (end > 1 || Math.abs(v) > 1) return
        const away = Math.abs(source[0]![i]! - color[0]!) + Math.abs(source[1]![i]! - color[1]!) + Math.abs(source[2]![i]! - color[2]!)
        const part = (1 - smooth(0.6, 1, Math.abs(v))) * (1 - smooth(0.75, 1, end)) * (0.6 + 0.2 * bristle) * (1 - smooth(0.1, 0.26, away))
        if (part > 0) for (let k = 0; k < 3; k++) ground.paint[k]![i] = mix(ground.paint[k]![i]!, color[k]!, part)
      })
    }
  }
}

export interface Pack {
  /** Part of the differences that stays: people have to be seen before the ground. */
  contrast: number
  /** Part of the wide light and dark patches that is taken away: they would show where the picture starts again. */
  even: number
  /** Lowest and highest place, from 0 to 1. Where two grounds meet, the higher one is seen first. */
  heights: readonly [number, number]
}

/** The layer as Bevy reads it: colours, with the height in the alpha. */
export function pack(ground: Ground, { contrast, even, heights: [low, high] }: Pack): Uint8Array {
  const out = new Uint8Array(COUNT * 4)
  ground.paint.forEach((channel, c) => {
    const middle = channel.reduce((sum, part) => sum + part, 0) / COUNT
    const wide = blur(channel, 40)
    for (let i = 0; i < COUNT; i++) {
      const keeps = mix(contrast, 1, ground.glow[i]!)
      out[i * 4 + c] = Math.round(clamp(middle + (channel[i]! - middle - (wide[i]! - middle) * even) * keeps) * 255)
    }
  })
  const tall = blur(ground.relief, 2, 1)
  const some = Float32Array.from({ length: 4096 }, (_, k) => tall[k * 64 + (k % 61)]!).sort()
  const [least, most] = [some[80]!, some[4015]!]
  for (let i = 0; i < COUNT; i++) out[i * 4 + 3] = Math.round(mix(low, high, clamp((tall[i]! - least) / (most - least || 1))) * 255)
  return out
}
