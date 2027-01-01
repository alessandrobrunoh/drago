/** What an icon is made of: a background, things that are lit, and lights. */
import * as THREE from 'three'
import { circleSheet, diamonds, jagged, light, ribbon, sector, square } from './fx.js'
import { RAD, clamp, dice, put } from './kit.js'

/** Backgrounds: the corners, the middle, the light behind the subject. */
export const BACK = {
  fire: { deep: 0x0d0303, tone: 0x5a1404, glow: 0xff6a12 },
  ember: { deep: 0x0a0404, tone: 0x3c0f08, glow: 0xc8380a },
  gold: { deep: 0x0e0603, tone: 0x5c3006, glow: 0xffae2c },
  holy: { deep: 0x100804, tone: 0x6a430c, glow: 0xffd060 },
  arcane: { deep: 0x07030f, tone: 0x260a58, glow: 0x9a40ff },
  void: { deep: 0x06030b, tone: 0x2a0a46, glow: 0xb030d8 },
  blue: { deep: 0x02050f, tone: 0x062454, glow: 0x1f88ff },
  ice: { deep: 0x040912, tone: 0x12406a, glow: 0x6cc8ff },
  teal: { deep: 0x020a0c, tone: 0x05404a, glow: 0x18c8b4 },
  green: { deep: 0x040a04, tone: 0x1a4410, glow: 0x7cd834 },
  red: { deep: 0x0c0205, tone: 0x540610, glow: 0xff2a1c },
  steel: { deep: 0x06070d, tone: 0x232c44, glow: 0x7f9cd0 },
  stone: { deep: 0x0a0707, tone: 0x3e2c22, glow: 0xc08a50 },
  dust: { deep: 0x090608, tone: 0x3a2a3c, glow: 0xa07aa0 },
}

export class Picture {
  solids = new THREE.Scene()
  lights = new THREE.Scene()
  light = {}
  back = null
  /** Without a background, what is solid is made as large as the square. */
  isWhole = true
  bloom = 0.8
  brush = 6
  vignette = 0.75
  rich = 1.14

  constructor(seed) {
    this.seed = seed
    this.count = 0
    this.roll = dice(seed * 1013 + 7)
  }

  /** The background, by name; `more` changes a part of it. The rim of the subject takes its light. */
  on(name, more = {}) {
    this.back = { ...BACK[name], ...more }
    this.light.rim ??= this.back.glow
    this.light.rimPower ??= 1.5
    return this
  }

  /** Something solid. */
  add(thing, where = {}) {
    const placed = put(thing, where)
    this.solids.add(placed)
    return placed
  }

  shine(kind, geometry, hue, { at = [0, 0, 0], turn = 0, tilt = 0, size = 1, ...options } = {}) {
    const mesh = light(kind, geometry, hue, { seed: options.seed ?? ++this.count + this.seed * 0.37, ...options })
    mesh.position.set(at[0], at[1], at[2] ?? 0)
    mesh.rotation.set(tilt * RAD, 0, turn * RAD, tilt ? 'XYZ' : 'ZYX')
    if (Array.isArray(size)) mesh.scale.set(...size)
    else mesh.scale.setScalar(size)
    mesh.renderOrder = this.lights.children.length
    this.lights.add(mesh)
    return this
  }

  glow(hue, [x, y, z = -0.5], r, power = 1, soft = 2) {
    return this.shine('glow', square(r * 2, r * 2), hue, { at: [x, y, z], power, a: [soft, 0, 0, 0], cover: 0, blend: 0.3 })
  }
  /** A flame from its root, `turn` degrees from upright. */
  flame(hue, [x, y, z = 0], wide, high, { turn = 0, torn = 0.62, tip = 0.12, root = 0.16, cover = 0.8, power = 1.15, ...options } = {}) {
    return this.shine('flame', square(wide * 1.5, high, { root: true }), hue, { at: [x, y, z], turn, a: [torn, tip, root, 0], cover, power, ...options })
  }
  /** A ball of light with its tail; `turn` is where the tail goes, from upright. */
  comet(hue, [x, y, z = 0], r, long, { turn = 0, tip = 0.35, cover = 0.7, power = 1.25, ...options } = {}) {
    const head = r / long
    return this.shine('comet', square(r * 2.1, long).translate(0, long / 2 - r, 0), hue, { at: [x, y, z], turn, a: [head, tip, 0, 0], cover, power, ...options })
  }
  /** The way of a blade around a point. `squash` makes it lie down. */
  slash(hue, [x, y, z = 0], r, wide, from, to, { turn = 0, squash = 1, lead = 0.5, cover = 0.45, power = 1.3, ...options } = {}) {
    return this.shine('slash', sector(r - wide, r, from, to).scale(1, squash, 1), hue, { at: [x, y, z], turn, a: [lead, 0, 0, 0], cover, power, ...options })
  }
  ray(hue, points, wide, { ends = [0.25, 0.1], smooth = true, power = 1.3, cover = 0.4, ...options } = {}) {
    return this.shine('ray', ribbon(points, wide, { smooth }), hue, { a: [...ends, 0, 0], power, cover, ...options })
  }
  wind(hue, points, wide, { rim = 0.8, power = 1, cover = 0.5, ...options } = {}) {
    return this.shine('wind', ribbon(points, (u) => wide * Math.sin(Math.PI * clamp(u, 0.02, 0.98)) ** 0.7), hue, { a: [rim, 0, 0, 0], power, cover, ...options })
  }
  /** Lightning, with some branches. */
  bolt(hue, from, to, wide = 0.05, { seed = 1, wild = 0.14, steps = 7, branches = 2, power = 1.7 } = {}) {
    const way = jagged(from, to, { seed, wild, steps })
    this.ray(hue, way, (u) => wide * 3.2 * (1 - 0.6 * u), { smooth: false, ends: [0.02, 0.1], power: power * 0.35, cover: 0 })
    this.ray(hue, way, (u) => wide * (1.15 - 0.75 * u), { smooth: false, ends: [0.01, 0.05], power })
    const roll = dice(seed * 57 + 1)
    for (let i = 0; i < branches; i++) {
      const at = way[1 + Math.floor(roll(0, steps - 2))]
      const turn = Math.atan2(to[1] - from[1], to[0] - from[0]) + roll(0.5, 1.1) * (i % 2 ? 1 : -1)
      const long = Math.hypot(to[0] - from[0], to[1] - from[1]) * roll(0.2, 0.36)
      this.ray(hue, jagged(at, [at[0] + Math.cos(turn) * long, at[1] + Math.sin(turn) * long, at[2]], { seed: seed + i + 9, steps: 4, wild: wild * 0.5 }), (u) => wide * 0.6 * (1.1 - u), { smooth: false, ends: [0.01, 0.1], power })
    }
    return this
  }
  burst(hue, [x, y, z = -0.3], r, { rays = 22, thin = 1.1, hole = 0, power = 1.2, squash = 1, cover = 0.3, turn = 0, ...options } = {}) {
    return this.shine('burst', square(r * 2, r * 2 * squash), hue, { at: [x, y, z], a: [rays, thin, 1, hole], power, cover, turn, ...options })
  }
  star(hue, [x, y, z = 0.4], r, { thin = 7, power = 1.6, turn = 0 } = {}) {
    return this.shine('star', square(r * 2, r * 2), hue, { at: [x, y, z], a: [thin, 0, 0, 0], power, turn, cover: 0.4 })
  }
  /** A wave seen from above when `squash` is small. */
  ring(hue, [x, y, z = 0], r, { wide = 0.13, torn = 0.18, squash = 1, turn = 0, power = 1.2, cover = 0.4, tilt = 0 } = {}) {
    return this.shine('ring', square(r * 2.4, r * 2.4 * squash), hue, { at: [x, y, z], a: [0.83, wide, torn, 0], power, turn, cover, tilt })
  }
  smoke(hue, [x, y, z = 0], r, { torn = 0.55, soft = 0.3, cover = 1, power = 1, squash = 1, ...options } = {}) {
    return this.shine('smoke', square(r * 2, r * 2 * squash), hue, { at: [x, y, z], a: [torn, soft, 0, 0], cover, power, blend: 0.15, ...options })
  }
  pillar(hue, [x, y, z = 0], wide, high, { power = 1.1, cover = 0.25, thin = 1.1, fade = 0.8, ...options } = {}) {
    return this.shine('pillar', square(wide * 2, high, { root: true }), hue, { at: [x, y, z], a: [thin, fade, 0, 0], power, cover, ...options })
  }
  cracks(hue, [x, y, z = 0], r, { many = 3, wide = 0.13, tilt = -68, power = 1.6, turn = 0, cover = 0.7 } = {}) {
    return this.shine('cracks', square(r * 2, r * 2), hue, { at: [x, y, z], a: [many, wide, 0, 0], tilt, power, turn, cover, blend: 0.01 })
  }
  /** A magic circle on the ground, or standing when `tilt` is zero. */
  circle(hue, [x, y, z = 0], r, { points = 6, tilt = -66, turn = 0, power = 1.5, cover = 0.4 } = {}) {
    return this.shine('picture', square(r * 2, r * 2), hue, { at: [x, y, z], tilt, turn, power, cover, map: circleSheet(points), blend: 0.02 })
  }
  bubble(hue, [x, y, z = 0], r, { inside = 0.06, power = 1.1, cover = 0.6, squash = 1 } = {}) {
    return this.shine('bubble', square(r * 2, r * 2 * squash), hue, { at: [x, y, z], a: [inside, 0, 0, 0], power, cover, blend: 0.01 })
  }
  /**
   * Sparks: from a point towards `way` (degrees) within `spread`, or everywhere in `r` when
   * `drift` says they only float.
   */
  sparks(hue, [x, y, z = 0.3], r, n = 26, { way = 90, spread = 360, long = 0.05, wide = 0.012, drift = false, inner = 0.15, power = 1.8 } = {}) {
    const list = Array.from({ length: n }, () => {
      const a = (way + this.roll(-spread / 2, spread / 2)) * RAD
      const far = lerpRoot(inner, 1, this.roll()) * r
      const k = this.roll(0.35, 1) ** 1.5
      const turn = drift ? way * RAD + this.roll(-0.3, 0.3) : a
      return [x + Math.cos(a) * far, y + Math.sin(a) * far, z + this.roll(-0.2, 0.2), long * k + wide, wide * (0.5 + 0.7 * k), turn, this.roll(0.5, 1)]
    })
    return this.shine('sparks', diamonds(list), hue, { power, cover: 0.3 })
  }
}
const lerpRoot = (a, b, t) => a + (b - a) * Math.sqrt(t)
