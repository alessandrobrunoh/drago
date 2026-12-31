/** Shared toroidal canvas, noises, stone fields and brush strokes for painting grounds. */

export type Rgb = readonly [number, number, number]
/** Shadow, body and light of a colour. */
export type Tones = readonly [shadow: Rgb, body: Rgb, light: Rgb]

export const rgb = (hex: number): Rgb => [(hex >> 16) / 255, ((hex >> 8) & 255) / 255, (hex & 255) / 255]
export const tones = (shadow: number, body: number, light: number): Tones => [rgb(shadow), rgb(body), rgb(light)]
export const clamp = (x: number, lo = 0, hi = 1): number => (x < lo ? lo : x > hi ? hi : x)
export const mix = (a: number, b: number, t: number): number => a + (b - a) * t
export const step = (a: number, b: number, x: number): number => {
  const t = clamp((x - a) / (b - a))
  return t * t * (3 - 2 * t)
}
export const blend = (a: Rgb, b: Rgb, t: number): Rgb => [
  a[0] + (b[0] - a[0]) * t,
  a[1] + (b[1] - a[1]) * t,
  a[2] + (b[2] - a[2]) * t,
]
export const scale = (a: Rgb, by: number): Rgb => [a[0] * by, a[1] * by, a[2] * by]
export const ramp = ([shadow, body, light]: Tones, t: number): Rgb =>
  t < 0.5 ? blend(shadow, body, clamp(t * 2)) : blend(body, light, clamp((t - 0.5) * 2))
export const luma = ([r, g, b]: Rgb): number => 0.2126 * r + 0.7152 * g + 0.0722 * b

const TAU = Math.PI * 2
/** Light direction in texture space: from upper-left. */
const LIGHT_X = -0.7071
const LIGHT_Y = -0.7071

export function hash2(x: number, y: number, seed: number): number {
  let h = Math.imul(x, 0x27d4eb2d) ^ Math.imul(y, 0x165667b1) ^ Math.imul(seed, 0x85ebca6b)
  h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d)
  h = Math.imul(h ^ (h >>> 12), 0x297a2d39)
  return ((h ^ (h >>> 15)) >>> 0) / 4294967296
}

export function rng(seed: number): () => number {
  let n = 0
  return () => hash2(n++, 31, seed)
}

const wrap = (i: number, n: number): number => {
  const m = i % n
  return m < 0 ? m + n : m
}
const wrapUnit = (u: number): number => u - Math.floor(u)

/** Smooth 2D value noise in [-1, 1] that repeats seamlessly over [0, 1)^2. */
export function tileNoise(u: number, v: number, px: number, py: number, seed: number): number {
  const x = u * px
  const y = v * py
  const i = Math.floor(x)
  const j = Math.floor(y)
  const fx = x - i
  const fy = y - j
  const sx = fx * fx * fx * (fx * (fx * 6 - 15) + 10)
  const sy = fy * fy * fy * (fy * (fy * 6 - 15) + 10)
  const i0 = wrap(i, px)
  const i1 = wrap(i + 1, px)
  const j0 = wrap(j, py)
  const j1 = wrap(j + 1, py)
  const a = hash2(i0, j0, seed)
  const b = hash2(i1, j0, seed)
  const c = hash2(i0, j1, seed)
  const d = hash2(i1, j1, seed)
  return mix(mix(a, b, sx), mix(c, d, sx), sy) * 2 - 1
}

/** Multi-octave seamless value noise in [-1, 1]. Each octave doubles the period. */
export function tileFbm(u: number, v: number, px: number, py: number, octaves: number, seed: number, gain = 0.5): number {
  let sum = 0
  let amp = 1
  let total = 0
  for (let o = 0; o < octaves; o++) {
    sum += tileNoise(u, v, px << o, py << o, seed + o * 17) * amp
    total += amp
    amp *= gain
  }
  return sum / total
}

export interface VoronoiHit {
  /** Exact perpendicular distance to the nearest cell border (in cell units). */
  edge: number
  /** Distance to the cell center (in cell units). */
  dist: number
  /** Offset from cell center to sample point (in cell units). */
  dx: number
  dy: number
  /** Outward normal pointing toward the nearest border. */
  ex: number
  ey: number
  /** Stable random value in [0, 1) per cell. */
  id: number
  /** Second stable random value in [0, 1) per cell. */
  id2: number
}

/** Seamless Voronoi on a torus with exact bisector border distance. */
export function tileVoronoi(u: number, v: number, cols: number, rows: number, seed: number, jitter = 0.78): VoronoiHit {
  const x = wrapUnit(u) * cols
  const y = wrapUnit(v) * rows
  const ci = Math.floor(x)
  const cj = Math.floor(y)

  let bestD2 = 1e9
  let bestVx = 0
  let bestVy = 0
  let bestI = 0
  let bestJ = 0

  for (let dj = -1; dj <= 1; dj++) {
    for (let di = -1; di <= 1; di++) {
      const ni = ci + di
      const nj = cj + dj
      const wi = wrap(ni, cols)
      const wj = wrap(nj, rows)
      const sx = ni + 0.5 + (hash2(wi, wj, seed) - 0.5) * jitter
      const sy = nj + 0.5 + (hash2(wi, wj, seed + 13) - 0.5) * jitter
      const vx = sx - x
      const vy = sy - y
      const d2 = vx * vx + vy * vy
      if (d2 < bestD2) {
        bestD2 = d2
        bestVx = vx
        bestVy = vy
        bestI = ni
        bestJ = nj
      }
    }
  }

  let edge = 1e9
  let ex = 0
  let ey = 0
  for (let dj = -1; dj <= 1; dj++) {
    for (let di = -1; di <= 1; di++) {
      const ni = ci + di
      const nj = cj + dj
      if (ni === bestI && nj === bestJ) continue
      const wi = wrap(ni, cols)
      const wj = wrap(nj, rows)
      const sx = ni + 0.5 + (hash2(wi, wj, seed) - 0.5) * jitter
      const sy = nj + 0.5 + (hash2(wi, wj, seed + 13) - 0.5) * jitter
      const vx = sx - x
      const vy = sy - y
      const bx = vx - bestVx
      const by = vy - bestVy
      const len = Math.hypot(bx, by) || 1
      const distToPlane = ((bestVx + vx) * 0.5 * bx + (bestVy + vy) * 0.5 * by) / len
      if (distToPlane < edge) {
        edge = distToPlane
        ex = bx / len
        ey = by / len
      }
    }
  }

  const wi = wrap(bestI, cols)
  const wj = wrap(bestJ, rows)
  return {
    edge: Math.max(0, edge),
    dist: Math.sqrt(bestD2),
    dx: -bestVx,
    dy: -bestVy,
    ex,
    ey,
    id: hash2(wi, wj, seed + 29),
    id2: hash2(wi, wj, seed + 47),
  }
}

export interface BrickHit {
  /** Signed distance inside the brick from its nearest edge (in brick-height units). */
  edge: number
  /** Local coordinates inside the brick in [-1, 1]. */
  lx: number
  ly: number
  /** Outward edge direction toward the nearest mortar seam. */
  ex: number
  ey: number
  /** Row index and brick index. */
  row: number
  col: number
  id: number
  id2: number
}

/** Seamless running-bond courses of rectangular stones/planks with varied widths. */
export function tileBricks(
  u: number,
  v: number,
  rows: number,
  cols: number,
  seed: number,
  stagger = 0.5,
  widthVar = 0.25,
  cornerRound = 0.14,
): BrickHit {
  const vy = wrapUnit(v) * rows
  const row = Math.floor(vy)
  const wy = wrap(row, rows)
  const fy = vy - row

  // Row horizontal offset and variable stone widths summing cleanly to cols.
  const rowShift = (row % 2) * stagger + (hash2(wy, 7, seed) - 0.5) * 0.35
  const ux = wrapUnit(u + rowShift / cols) * cols

  // Build jittered seam positions for this row.
  const seam = (k: number): number => {
    const wk = wrap(k, cols)
    return k + (hash2(wk, wy, seed + 3) - 0.5) * widthVar
  }

  let col = Math.floor(ux)
  if (ux < seam(col)) col--
  else if (ux >= seam(col + 1)) col++

  const left = seam(col)
  const right = seam(col + 1)
  const width = Math.max(0.25, right - left)
  const fx = (ux - left) / width
  const aspect = (width * rows) / cols // brick width in row-height units

  // Signed distance to rounded rectangle in row-height units.
  const hx = aspect * 0.5
  const hy = 0.5
  const px = (fx - 0.5) * aspect
  const py = fy - 0.5
  const rad = Math.min(cornerRound, hx * 0.45, hy * 0.45)
  const qx = Math.abs(px) - (hx - rad)
  const qy = Math.abs(py) - (hy - rad)
  const outside = Math.hypot(Math.max(qx, 0), Math.max(qy, 0))
  const inside = Math.min(Math.max(qx, qy), 0)
  const sdf = outside + inside - rad // negative inside brick
  const edge = Math.max(0, -sdf)

  // Outward edge direction toward nearest border.
  let ex = 0
  let ey = 0
  if (qx > 0 && qy > 0) {
    const len = Math.hypot(qx, qy) || 1
    ex = (px >= 0 ? 1 : -1) * (qx / len)
    ey = (py >= 0 ? 1 : -1) * (qy / len)
  } else if (qx > qy) {
    ex = px >= 0 ? 1 : -1
  } else {
    ey = py >= 0 ? 1 : -1
  }

  const wc = wrap(col, cols)
  return {
    edge,
    lx: fx * 2 - 1,
    ly: fy * 2 - 1,
    ex,
    ey,
    row: wy,
    col: wc,
    id: hash2(wc, wy, seed + 19),
    id2: hash2(wc, wy, seed + 37),
  }
}

/** Packed RGBA layers for one ground tile. */
export interface PackedLayer {
  /** sRGB color + height in alpha. */
  color: Uint8Array
  /** Linear normal.x, normal.y (OpenGL), roughness, ambient occlusion. */
  relief: Uint8Array
  /** Average sRGB brightness in [0, 1]. */
  avgLuma: number
}

/** Floating-point toroidal painting buffer for one ground texture. */
export class GroundCanvas {
  readonly size: number
  readonly r: Float32Array
  readonly g: Float32Array
  readonly b: Float32Array
  readonly h: Float32Array
  readonly rough: Float32Array
  readonly ao: Float32Array

  constructor(size: number) {
    this.size = size
    const n = size * size
    this.r = new Float32Array(n)
    this.g = new Float32Array(n)
    this.b = new Float32Array(n)
    this.h = new Float32Array(n)
    this.rough = new Float32Array(n)
    this.ao = new Float32Array(n)
    this.rough.fill(0.85)
    this.ao.fill(1)
  }

  /** Evaluates a pixel function across the whole tile. */
  fill(fn: (u: number, v: number, px: number, py: number) => { color: Rgb; h: number; rough: number; ao: number }): void {
    const s = this.size
    const inv = 1 / s
    for (let py = 0; py < s; py++) {
      const v = (py + 0.5) * inv
      const row = py * s
      for (let px = 0; px < s; px++) {
        const u = (px + 0.5) * inv
        const res = fn(u, v, px, py)
        const at = row + px
        this.r[at] = res.color[0]
        this.g[at] = res.color[1]
        this.b[at] = res.color[2]
        this.h[at] = res.h
        this.rough[at] = res.rough
        this.ao[at] = res.ao
      }
    }
  }

  /** Blends into a toroidal pixel position. */
  blendAt(px: number, py: number, color: Rgb, alpha: number, h?: number, rough?: number, ao?: number, heightMode: 'blend' | 'max' = 'blend'): void {
    if (alpha <= 0.001) return
    const s = this.size
    const x = wrap(px, s)
    const y = wrap(py, s)
    const at = y * s + x
    const a = clamp(alpha)
    this.r[at] = this.r[at]! + (color[0] - this.r[at]!) * a
    this.g[at] = this.g[at]! + (color[1] - this.g[at]!) * a
    this.b[at] = this.b[at]! + (color[2] - this.b[at]!) * a
    if (h !== undefined) {
      if (heightMode === 'max') this.h[at] = Math.max(this.h[at]!, mix(this.h[at]!, h, a))
      else this.h[at] = this.h[at]! + (h - this.h[at]!) * a
    }
    if (rough !== undefined) this.rough[at] = this.rough[at]! + (rough - this.rough[at]!) * a
    if (ao !== undefined) this.ao[at] = this.ao[at]! + (ao - this.ao[at]!) * a
  }

  /** Softly darkens AO and color (for contact shadows under tufts, leaves, pebbles). */
  shadeAt(px: number, py: number, strength: number, shadow: Rgb): void {
    if (strength <= 0.001) return
    const s = this.size
    const at = wrap(py, s) * s + wrap(px, s)
    const a = clamp(strength)
    this.r[at] = this.r[at]! + (shadow[0] - this.r[at]!) * a * 0.65
    this.g[at] = this.g[at]! + (shadow[1] - this.g[at]!) * a * 0.65
    this.b[at] = this.b[at]! + (shadow[2] - this.b[at]!) * a * 0.65
    this.ao[at] = this.ao[at]! * (1 - a * 0.45)
  }

  /** Converts canvas to RGBA color (sRGB + height) and relief (OpenGL normal + rough + AO). */
  pack(reliefMeters = 0.09): PackedLayer {
    const s = this.size
    const n = s * s
    const color = new Uint8Array(n * 4)
    const relief = new Uint8Array(n * 4)

    // Smooth height lightly (1-pixel toroidal box/gaussian blend) for cleaner painterly normals.
    const hs = new Float32Array(n)
    for (let y = 0; y < s; y++) {
      const ym = wrap(y - 1, s) * s
      const y0 = y * s
      const yp = wrap(y + 1, s) * s
      for (let x = 0; x < s; x++) {
        const xm = wrap(x - 1, s)
        const xp = wrap(x + 1, s)
        hs[y0 + x] = (
          this.h[y0 + x]! * 4 +
          (this.h[y0 + xm]! + this.h[y0 + xp]! + this.h[ym + x]! + this.h[yp + x]!) * 2 +
          (this.h[ym + xm]! + this.h[ym + xp]! + this.h[yp + xm]! + this.h[yp + xp]!)
        ) / 16
      }
    }

    // Physical slope scale: tile is 4m x 4m.
    const k = (s / 4.0) * reliefMeters
    let lumaSum = 0

    for (let y = 0; y < s; y++) {
      const ym = wrap(y - 1, s) * s
      const y0 = y * s
      const yp = wrap(y + 1, s) * s
      for (let x = 0; x < s; x++) {
        const xm = wrap(x - 1, s)
        const xp = wrap(x + 1, s)
        const at = y0 + x
        const p = at * 4

        const cr = clamp(this.r[at]!)
        const cg = clamp(this.g[at]!)
        const cb = clamp(this.b[at]!)
        lumaSum += 0.2126 * cr + 0.7152 * cg + 0.0722 * cb

        color[p] = Math.round(cr * 255)
        color[p + 1] = Math.round(cg * 255)
        color[p + 2] = Math.round(cb * 255)
        color[p + 3] = Math.round(clamp(this.h[at]!) * 255)

        // Sobel gradient on the torus. +x is right, +y is down in PNG.
        // OpenGL tangent-space normal: +X right, +Y up (-y in PNG), +Z out.
        const dhdx = (
          (hs[ym + xp]! + 2 * hs[y0 + xp]! + hs[yp + xp]!) -
          (hs[ym + xm]! + 2 * hs[y0 + xm]! + hs[yp + xm]!)
        ) / 8
        const dhdy = (
          (hs[yp + xm]! + 2 * hs[yp + x]! + hs[yp + xp]!) -
          (hs[ym + xm]! + 2 * hs[ym + x]! + hs[ym + xp]!)
        ) / 8

        const nx = -dhdx * k
        const ny = dhdy * k
        const invLen = 1 / Math.hypot(nx, ny, 1)

        relief[p] = Math.round(clamp(nx * invLen * 0.5 + 0.5) * 255)
        relief[p + 1] = Math.round(clamp(ny * invLen * 0.5 + 0.5) * 255)
        relief[p + 2] = Math.round(clamp(this.rough[at]!) * 255)
        relief[p + 3] = Math.round(clamp(this.ao[at]!) * 255)
      }
    }

    return { color, relief, avgLuma: lumaSum / n }
  }
}

/** Rotated soft elliptical brush dab on the torus (coordinates in [0, 1]). */
export function dab(
  canvas: GroundCanvas,
  u: number,
  v: number,
  rx: number,
  ry: number,
  angle: number,
  color: Rgb,
  opacity: number,
  opts?: { h?: number; rough?: number; ao?: number; softness?: number; heightMode?: 'blend' | 'max' },
): void {
  const s = canvas.size
  const cx = wrapUnit(u) * s
  const cy = wrapUnit(v) * s
  const rxPx = rx * s
  const ryPx = ry * s
  const bound = Math.ceil(Math.max(rxPx, ryPx)) + 1
  const cos = Math.cos(angle)
  const sin = Math.sin(angle)
  const soft = opts?.softness ?? 0.55

  for (let dy = -bound; dy <= bound; dy++) {
    for (let dx = -bound; dx <= bound; dx++) {
      const lx = (dx * cos + dy * sin) / rxPx
      const ly = (-dx * sin + dy * cos) / ryPx
      const d2 = lx * lx + ly * ly
      if (d2 >= 1) continue
      const falloff = 1 - step(1 - soft, 1, Math.sqrt(d2))
      canvas.blendAt(
        Math.round(cx) + dx,
        Math.round(cy) + dy,
        color,
        opacity * falloff,
        opts?.h,
        opts?.rough,
        opts?.ao,
        opts?.heightMode,
      )
    }
  }
}

/** Soft broad painted undercoat of calm overlapping brush strokes. */
export function paintUndercoat(
  canvas: GroundCanvas,
  palette: Tones,
  seed: number,
  opts?: {
    baseH?: number
    rough?: number
    contrast?: number
    dabs?: number
    dabScale?: number
    warmTint?: Rgb
  },
): void {
  const baseH = opts?.baseH ?? 0.34
  const rough = opts?.rough ?? 0.88
  const contrast = opts?.contrast ?? 0.16
  const warmTint = opts?.warmTint

  canvas.fill((u, v) => {
    const broad = tileFbm(u, v, 3, 3, 3, seed)
    const medium = tileFbm(u, v, 8, 8, 2, seed + 51)
    const t = clamp(0.46 + broad * contrast + medium * (contrast * 0.45))
    let color = ramp(palette, t)
    if (warmTint) {
      const patch = step(0.1, 0.65, tileFbm(u, v, 4, 4, 2, seed + 93) * 0.5 + 0.5)
      color = blend(color, warmTint, patch * 0.16)
    }
    return {
      color,
      h: clamp(baseH + broad * 0.05 + medium * 0.03),
      rough: clamp(rough - broad * 0.04),
      ao: clamp(0.86 + broad * 0.07),
    }
  })

  // Big painterly brush strokes to break up mathematical noise smoothness.
  const rand = rng(seed + 211)
  const count = opts?.dabs ?? 420
  const sc = opts?.dabScale ?? 1
  for (let i = 0; i < count; i++) {
    const u = rand()
    const v = rand()
    const rx = (0.018 + rand() * 0.032) * sc
    const ry = rx * (0.35 + rand() * 0.35)
    const angle = rand() * TAU
    const tone = clamp(0.32 + rand() * 0.38)
    const color = ramp(palette, tone)
    dab(canvas, u, v, rx, ry, angle, color, 0.14 + rand() * 0.1, {
      h: baseH + (tone - 0.5) * 0.06,
      softness: 0.72,
    })
  }
}

export interface BladeSpec {
  u: number
  v: number
  length: number
  width: number
  angle: number
  bend: number
  /** Height tier in [0, 1]: lowest blades draw first, tallest last. */
  tier: number
  tint: number
}

/** Paints a single curved tapered grass blade on the torus, dark base to light tip. */
export function paintBlade(
  canvas: GroundCanvas,
  b: BladeSpec,
  palette: Tones,
  altPalette: Tones | undefined,
  rough: number,
  hLow: number,
  hHigh: number,
): void {
  const s = canvas.size
  const lenPx = b.length * s
  const wPx = Math.max(1.2, b.width * s)
  const steps = Math.max(8, Math.ceil(lenPx * 1.45))

  const dirX = Math.cos(b.angle)
  const dirY = Math.sin(b.angle)
  const perpX = -dirY
  const perpY = dirX

  const p0x = wrapUnit(b.u) * s
  const p0y = wrapUnit(b.v) * s
  const p1x = p0x + dirX * lenPx * 0.55 + perpX * b.bend * lenPx * 0.45
  const p1y = p0y + dirY * lenPx * 0.55 + perpY * b.bend * lenPx * 0.45
  const p2x = p0x + dirX * lenPx + perpX * b.bend * lenPx
  const p2y = p0y + dirY * lenPx + perpY * b.bend * lenPx

  const basePal = altPalette && b.tint > 0.65 ? altPalette : palette
  const shadeShift = (b.tier - 0.5) * 0.24 + (b.tint - 0.5) * 0.14

  // Tiny soft root shadow on the ground behind the blade base.
  canvas.shadeAt(Math.round(p0x + 1), Math.round(p0y + 1), 0.28, palette[0])

  for (let i = 0; i <= steps; i++) {
    const t = i / steps
    const omt = 1 - t
    const cx = omt * omt * p0x + 2 * omt * t * p1x + t * t * p2x
    const cy = omt * omt * p0y + 2 * omt * t * p1y + t * t * p2y

    // Blade tangent for across-blade normal shading.
    const tx = 2 * omt * (p1x - p0x) + 2 * t * (p2x - p1x)
    const ty = 2 * omt * (p1y - p0y) + 2 * t * (p2y - p1y)
    const tLen = Math.hypot(tx, ty) || 1
    const nx = -ty / tLen
    const ny = tx / tLen

    // Taper from full base width to a crisp soft tip.
    const halfW = wPx * 0.5 * Math.pow(1 - t * 0.92, 0.72)
    const span = Math.ceil(halfW + 1)

    // Color progresses from dark root shadow -> body -> bright sunlit tip.
    const toneT = clamp(0.14 + t * 0.78 + shadeShift)
    const coreColor = ramp(basePal, toneT)
    const bladeH = mix(hLow, hHigh, clamp(t * 0.75 + b.tier * 0.35))
    const bladeAo = clamp(0.48 + t * 0.42 + b.tier * 0.12)

    for (let k = -span; k <= span; k++) {
      const dist = Math.abs(k)
      if (dist > halfW + 0.75) continue
      const edgeAlpha = clamp(1 - (dist - halfW + 0.35) / 1.1)
      const side = halfW > 0.1 ? k / halfW : 0
      // Sunlit side of the blade catches a gentle warm rim.
      const sideLight = (nx * side * LIGHT_X + ny * side * LIGHT_Y) * 0.16
      const c = sideLight > 0 ? blend(coreColor, basePal[2], sideLight) : blend(coreColor, basePal[0], -sideLight)
      const ridgeH = bladeH + (1 - Math.abs(side)) * 0.03
      canvas.blendAt(
        Math.round(cx + nx * k),
        Math.round(cy + ny * k),
        c,
        edgeAlpha * (0.78 + t * 0.2),
        ridgeH,
        rough - t * 0.06,
        bladeAo,
        'max',
      )
    }
  }
}

export interface GrassOptions {
  palette: Tones
  altPalette?: Tones
  seed: number
  /** Number of loose individual blades across 4m x 4m. */
  looseBlades: number
  /** Number of clustered tufts. */
  tufts: number
  bladesPerTuft?: readonly [number, number]
  /** Blade length range in metres (on a 4m tile). */
  lengthMeters?: readonly [number, number]
  /** Blade width range in metres. */
  widthMeters?: readonly [number, number]
  rough?: number
  hLow?: number
  hHigh?: number
  /** Optional mask in [0, 1] restricting where grass grows. */
  mask?: (u: number, v: number) => number
}

/** Paints thousands of curved grass blades & tufts sorted from lowest to highest. */
export function grassField(canvas: GroundCanvas, opts: GrassOptions): void {
  const rand = rng(opts.seed)
  const [minLen, maxLen] = opts.lengthMeters ?? [0.065, 0.135]
  const [minW, maxW] = opts.widthMeters ?? [0.015, 0.028]
  const [minT, maxT] = opts.bladesPerTuft ?? [6, 11]
  const blades: BladeSpec[] = []

  // Gently curving toroidal wind direction so blades feel cohesive without stripes.
  const windAngle = (u: number, v: number): number => {
    const flow = tileFbm(u, v, 3, 3, 2, opts.seed + 71)
    return -Math.PI * 0.5 + flow * 0.95
  }

  for (let i = 0; i < opts.looseBlades; i++) {
    const u = rand()
    const v = rand()
    if (opts.mask && rand() > opts.mask(u, v)) continue
    const len = mix(minLen, maxLen, rand()) / 4.0
    const w = mix(minW, maxW, rand()) / 4.0
    const tier = rand()
    blades.push({
      u,
      v,
      length: len * (0.75 + tier * 0.45),
      width: w,
      angle: windAngle(u, v) + (rand() - 0.5) * 1.4,
      bend: (rand() - 0.5) * 0.55,
      tier,
      tint: rand(),
    })
  }

  for (let t = 0; t < opts.tufts; t++) {
    const tu = rand()
    const tv = rand()
    if (opts.mask && rand() > opts.mask(tu, tv)) continue
    const count = minT + Math.floor(rand() * (maxT - minT + 1))
    const baseAngle = windAngle(tu, tv)
    const tuftTint = rand()

    // Soft grounded shadow beneath the tuft.
    dab(canvas, tu + 0.002, tv + 0.003, 0.014, 0.011, 0, opts.palette[0], 0.24, {
      ao: 0.52,
      softness: 0.85,
    })

    for (let k = 0; k < count; k++) {
      const fan = count > 1 ? k / (count - 1) - 0.5 : 0
      const tier = clamp(0.15 + rand() * 0.85)
      const len = mix(minLen, maxLen, 0.25 + rand() * 0.75) / 4.0
      blades.push({
        u: tu + (rand() - 0.5) * 0.014,
        v: tv + (rand() - 0.5) * 0.011,
        length: len * (0.8 + tier * 0.4),
        width: mix(minW, maxW, rand()) / 4.0,
        angle: baseAngle + fan * 1.55 + (rand() - 0.5) * 0.25,
        bend: fan * 0.42 + (rand() - 0.5) * 0.2,
        tier,
        tint: clamp(tuftTint + (rand() - 0.5) * 0.25),
      })
    }
  }

  // Lowest/darkest blades first, tallest/brightest blades last: seamless across torus edges.
  blades.sort((a, b) => a.tier - b.tier)
  const rough = opts.rough ?? 0.88
  const hLow = opts.hLow ?? 0.3
  const hHigh = opts.hHigh ?? 0.86
  for (const b of blades) {
    paintBlade(canvas, b, opts.palette, opts.altPalette, rough, hLow, hHigh)
  }
}

/** Tiny stylized spring flowers in small natural clusters. */
export function flowerClusters(
  canvas: GroundCanvas,
  colors: readonly Rgb[],
  centerColor: Rgb,
  count: number,
  seed: number,
  radiusMeters = 0.022,
): void {
  const rand = rng(seed)
  for (let i = 0; i < count; i++) {
    const cu = rand()
    const cv = rand()
    const blossoms = 1 + Math.floor(rand() * 3)
    const petalColor = colors[Math.floor(rand() * colors.length)]!
    const darkPetal = scale(petalColor, 0.65)
    for (let b = 0; b < blossoms; b++) {
      const u = cu + (rand() - 0.5) * 0.026
      const v = cv + (rand() - 0.5) * 0.026
      const r = (radiusMeters * (0.75 + rand() * 0.5)) / 4.0
      const petals = 4 + Math.floor(rand() * 2)
      const rot = rand() * TAU
      // Soft dark base behind blossom.
      dab(canvas, u + 0.001, v + 0.0015, r * 1.4, r * 1.3, 0, darkPetal, 0.32, { ao: 0.62, softness: 0.7 })
      for (let p = 0; p < petals; p++) {
        const a = rot + (p / petals) * TAU
        const pu = u + Math.cos(a) * r * 0.62
        const pv = v + Math.sin(a) * r * 0.62
        const lit = (Math.cos(a) * LIGHT_X + Math.sin(a) * LIGHT_Y) * 0.2
        const c = lit > 0 ? blend(petalColor, [1, 1, 0.96], lit) : blend(petalColor, darkPetal, -lit)
        dab(canvas, pu, pv, r * 0.62, r * 0.44, a, c, 0.92, { h: 0.89, rough: 0.76, ao: 0.94, softness: 0.45, heightMode: 'max' })
      }
      dab(canvas, u, v, r * 0.34, r * 0.34, 0, centerColor, 0.95, { h: 0.92, rough: 0.72, ao: 0.96, softness: 0.35, heightMode: 'max' })
    }
  }
}

/** Scattered hand-painted fallen leaves with vein highlights and soft drop shadows. */
export function fallenLeaves(
  canvas: GroundCanvas,
  palettes: readonly Tones[],
  count: number,
  seed: number,
  opts?: { sizeMeters?: readonly [number, number]; baseH?: number; rough?: number },
): void {
  const rand = rng(seed)
  const [minS, maxS] = opts?.sizeMeters ?? [0.06, 0.12]
  const baseH = opts?.baseH ?? 0.68
  const rough = opts?.rough ?? 0.74
  const s = canvas.size

  for (let i = 0; i < count; i++) {
    const u = rand()
    const v = rand()
    const pal = palettes[Math.floor(rand() * palettes.length)]!
    const len = mix(minS, maxS, rand()) / 4.0
    const wid = len * (0.44 + rand() * 0.22)
    const angle = rand() * TAU
    const cos = Math.cos(angle)
    const sin = Math.sin(angle)
    const rxPx = len * 0.5 * s
    const ryPx = wid * 0.5 * s
    const bound = Math.ceil(Math.max(rxPx, ryPx)) + 2
    const cx = Math.round(u * s)
    const cy = Math.round(v * s)

    // Drop shadow underneath.
    dab(canvas, u + 0.002, v + 0.0025, len * 0.54, wid * 0.52, angle, pal[0], 0.35, { ao: 0.52, softness: 0.7 })

    for (let dy = -bound; dy <= bound; dy++) {
      for (let dx = -bound; dx <= bound; dx++) {
        const lx = (dx * cos + dy * sin) / rxPx
        const ly = (-dx * sin + dy * cos) / ryPx
        // Pointed almond leaf shape.
        const pinch = 1 - lx * lx
        if (pinch <= 0) continue
        const normY = ly / Math.pow(pinch, 0.68)
        if (Math.abs(normY) > 1) continue
        const edge = 1 - step(0.72, 1.0, Math.abs(normY))
        const light = (lx * cos + ly * sin) * LIGHT_X + (lx * sin - ly * cos) * LIGHT_Y
        const vein = 1 - step(0.0, 0.16, Math.abs(ly))
        const toneT = clamp(0.46 + light * 0.28 + vein * 0.16 - lx * 0.12)
        const c = ramp(pal, toneT)
        canvas.blendAt(cx + dx, cy + dy, c, edge * 0.92, baseH + edge * 0.06, rough, 0.86, 'max')
      }
    }
  }
}

/** Scattered rounded/faceted pebbles with bright upper-left rim and dark lower-right shadow. */
export function scatteredPebbles(
  canvas: GroundCanvas,
  palette: Tones,
  count: number,
  seed: number,
  opts?: { sizeMeters?: readonly [number, number]; baseH?: number; rough?: number; flatness?: number },
): void {
  const rand = rng(seed)
  const [minS, maxS] = opts?.sizeMeters ?? [0.035, 0.095]
  const baseH = opts?.baseH ?? 0.68
  const rough = opts?.rough ?? 0.78
  const flatness = opts?.flatness ?? 0.55
  const s = canvas.size

  for (let i = 0; i < count; i++) {
    const u = rand()
    const v = rand()
    const rx = (mix(minS, maxS, rand()) * 0.5) / 4.0
    const ry = rx * (0.62 + rand() * 0.35)
    const angle = rand() * TAU
    const cos = Math.cos(angle)
    const sin = Math.sin(angle)
    const toneShift = (rand() - 0.5) * 0.24
    const rxPx = rx * s
    const ryPx = ry * s
    const bound = Math.ceil(Math.max(rxPx, ryPx)) + 2
    const cx = Math.round(u * s)
    const cy = Math.round(v * s)

    // Grounded contact shadow on lower-right.
    dab(canvas, u + rx * 0.25, v + rx * 0.3, rx * 1.15, ry * 1.12, angle, palette[0], 0.36, { ao: 0.48, softness: 0.7 })

    for (let dy = -bound; dy <= bound; dy++) {
      for (let dx = -bound; dx <= bound; dx++) {
        const lx = (dx * cos + dy * sin) / rxPx
        const ly = (-dx * sin + dy * cos) / ryPx
        const d = Math.hypot(lx, ly)
        if (d >= 1) continue
        const alpha = 1 - step(0.76, 1.0, d)
        // World-space outward radial normal for upper-left lighting.
        const wx = lx * cos - ly * sin
        const wy = lx * sin + ly * cos
        const wLen = Math.hypot(wx, wy) || 1
        const rim = step(0.45, 0.92, d)
        const dirLight = (wx / wLen) * LIGHT_X + (wy / wLen) * LIGHT_Y
        const dome = Math.pow(Math.max(0, 1 - d * d), flatness)
        const toneT = clamp(0.48 + toneShift + dirLight * (0.2 + rim * 0.38) + dome * 0.1)
        const c = ramp(palette, toneT)
        canvas.blendAt(cx + dx, cy + dy, c, alpha * 0.95, baseH + dome * 0.18, rough - rim * 0.06, 0.76 + dome * 0.2, 'max')
      }
    }
  }
}

/** Crisp painted straw wisps scattered across cobblestones. */
export function strawWisps(canvas: GroundCanvas, palette: Tones, count: number, seed: number): void {
  const rand = rng(seed)
  const s = canvas.size
  for (let i = 0; i < count; i++) {
    const u = rand()
    const v = rand()
    const len = (0.08 + rand() * 0.13) / 4.0
    const angle = rand() * TAU
    const bend = (rand() - 0.5) * 0.22
    const lenPx = len * s
    const steps = Math.max(8, Math.ceil(lenPx * 1.3))
    const p0x = u * s
    const p0y = v * s
    const dx = Math.cos(angle)
    const dy = Math.sin(angle)
    const p1x = p0x + dx * lenPx * 0.5 - dy * bend * lenPx
    const p1y = p0y + dy * lenPx * 0.5 + dx * bend * lenPx
    const p2x = p0x + dx * lenPx
    const p2y = p0y + dy * lenPx
    const tone = 0.45 + rand() * 0.45
    const col = ramp(palette, tone)
    const w = 1.1 + rand() * 0.7

    for (let k = 0; k <= steps; k++) {
      const t = k / steps
      const omt = 1 - t
      const x = omt * omt * p0x + 2 * omt * t * p1x + t * t * p2x
      const y = omt * omt * p0y + 2 * omt * t * p1y + t * t * p2y
      canvas.shadeAt(Math.round(x + 1.5), Math.round(y + 1.5), 0.34, palette[0])
      const r = Math.ceil(w)
      for (let oy = -r; oy <= r; oy++) {
        for (let ox = -r; ox <= r; ox++) {
          const d = Math.hypot(ox, oy)
          if (d > w) continue
          const a = clamp(1 - d / w) * 0.92
          const c = oy < 0 ? blend(col, palette[2], 0.35) : col
          canvas.blendAt(Math.round(x) + ox, Math.round(y) + oy, c, a, 0.85, 0.84, 0.9, 'max')
        }
      }
    }
  }
}

export interface VoronoiStoneOptions {
  cols: number
  rows: number
  seed: number
  stone: Tones
  altStone?: Tones
  mortar: Tones
  /** Warp amplitude in texture units for natural organic shapes. */
  warp?: number
  warpFreq?: number
  jitter?: number
  /** Crack/mortar half-width in cell units. */
  gap?: number
  /** Bevel width inward from crack in cell units. */
  bevel?: number
  /** Height of mortar and stone faces. */
  mortarH?: number
  stoneH?: number
  rough?: number
  mortarRough?: number
  /** Optional ember glow inside deepest cracks. */
  ember?: Rgb
  emberStrength?: number
  /** Optional mask [0, 1]: where < 1, stones are buried/blended beneath existing canvas. */
  mask?: (u: number, v: number, hit: VoronoiHit) => number
}

/** Paints rounded hand-painted Voronoi stones/plates with bright upper-left and dark lower-right bevels. */
export function paintVoronoiStones(canvas: GroundCanvas, opts: VoronoiStoneOptions): void {
  const s = canvas.size
  const inv = 1 / s
  const warp = opts.warp ?? 0.018
  const warpFreq = opts.warpFreq ?? 6
  const gap = opts.gap ?? 0.06
  const bevel = opts.bevel ?? 0.14
  const mortarH = opts.mortarH ?? 0.14
  const stoneH = opts.stoneH ?? 0.78
  const rough = opts.rough ?? 0.8
  const mortarRough = opts.mortarRough ?? 0.94

  for (let py = 0; py < s; py++) {
    const v = (py + 0.5) * inv
    const row = py * s
    for (let px = 0; px < s; px++) {
      const u = (px + 0.5) * inv
      const wu = warp > 0 ? tileFbm(u, v, warpFreq, warpFreq, 2, opts.seed + 101) * warp : 0
      const wv = warp > 0 ? tileFbm(u, v, warpFreq, warpFreq, 2, opts.seed + 137) * warp : 0
      const hit = tileVoronoi(u + wu, v + wv, opts.cols, opts.rows, opts.seed, opts.jitter ?? 0.78)
      const keep = opts.mask ? opts.mask(u, v, hit) : 1
      if (keep <= 0.001) continue

      const tex = tileFbm(u, v, opts.cols * 2, opts.rows * 2, 3, opts.seed + 191)
      const fine = tileNoise(u, v, opts.cols * 5, opts.rows * 5, opts.seed + 223)

      // Stone profile: 0 in crack, rises steeply across bevel to flat-domed face.
      const inside = step(gap, gap + bevel, hit.edge)
      const rimZone = step(gap, gap + bevel * 0.6, hit.edge) * (1 - step(gap + bevel * 0.45, gap + bevel * 1.45, hit.edge))
      const dirLight = hit.ex * LIGHT_X + hit.ey * LIGHT_Y

      // Pick stone palette with subtle per-cell hue/value shift.
      const pal = opts.altStone && hit.id2 > 0.62 ? opts.altStone : opts.stone
      const cellTone = (hit.id - 0.5) * 0.24
      const faceLight = (hit.dx * LIGHT_X + hit.dy * LIGHT_Y) * 0.14
      const stoneTone = clamp(0.5 + cellTone + faceLight + tex * 0.14 + fine * 0.05 + dirLight * rimZone * 0.48)
      let col = ramp(pal, stoneTone)

      // Crisp upper-left highlight & dark lower-right bevel edge.
      if (dirLight > 0.15) col = blend(col, pal[2], rimZone * (dirLight - 0.15) * 0.55)
      else if (dirLight < -0.15) col = blend(col, pal[0], rimZone * (-dirLight - 0.15) * 0.55)

      let mortarCol = ramp(opts.mortar, clamp(0.35 + tex * 0.2))
      if (opts.ember && opts.emberStrength) {
        const core = 1 - step(0, gap * 0.85, hit.edge)
        const pulse = step(-0.2, 0.55, tileFbm(u, v, 5, 5, 2, opts.seed + 307))
        mortarCol = blend(mortarCol, opts.ember, core * pulse * opts.emberStrength)
      }

      const finalCol = blend(mortarCol, col, inside)
      const cellH = stoneH + (hit.id - 0.5) * 0.12 + tex * 0.04
      const finalH = mix(mortarH, cellH, inside)
      const finalRough = mix(mortarRough, clamp(rough + (hit.id2 - 0.5) * 0.1 - rimZone * 0.05), inside)
      const finalAo = mix(0.38, clamp(0.86 + (1 - hit.dist) * 0.1 + dirLight * rimZone * 0.08), inside)

      const at = row + px
      if (keep >= 0.999) {
        canvas.r[at] = finalCol[0]
        canvas.g[at] = finalCol[1]
        canvas.b[at] = finalCol[2]
        canvas.h[at] = finalH
        canvas.rough[at] = finalRough
        canvas.ao[at] = finalAo
      } else {
        canvas.blendAt(px, py, finalCol, keep, finalH, finalRough, finalAo)
      }
    }
  }
}

export interface CoursedOptions {
  rows: number
  cols: number
  seed: number
  stone: Tones
  altStone?: Tones
  mortar: Tones
  stagger?: number
  widthVar?: number
  cornerRound?: number
  warp?: number
  gap?: number
  bevel?: number
  mortarH?: number
  stoneH?: number
  rough?: number
  mortarRough?: number
  /** Adds hairline surface cracks inside select slabs. */
  cracks?: number
  /** Adds mossy patches inside mortar joints. */
  moss?: Tones
  mossAmount?: number
}

/** Paints coursed stone slabs, cobbles or ashlar masonry with beveled edges and optional cracks/moss. */
export function paintCoursedStones(canvas: GroundCanvas, opts: CoursedOptions): void {
  const s = canvas.size
  const inv = 1 / s
  const warp = opts.warp ?? 0.008
  const gap = opts.gap ?? 0.055
  const bevel = opts.bevel ?? 0.11
  const mortarH = opts.mortarH ?? 0.14
  const stoneH = opts.stoneH ?? 0.78
  const rough = opts.rough ?? 0.76
  const mortarRough = opts.mortarRough ?? 0.94

  for (let py = 0; py < s; py++) {
    const v = (py + 0.5) * inv
    const row = py * s
    for (let px = 0; px < s; px++) {
      const u = (px + 0.5) * inv
      const wu = warp > 0 ? tileFbm(u, v, 8, 8, 2, opts.seed + 71) * warp : 0
      const wv = warp > 0 ? tileFbm(u, v, 8, 8, 2, opts.seed + 89) * warp : 0
      const hit = tileBricks(
        u + wu,
        v + wv,
        opts.rows,
        opts.cols,
        opts.seed,
        opts.stagger ?? 0.5,
        opts.widthVar ?? 0.25,
        opts.cornerRound ?? 0.12,
      )

      const tex = tileFbm(u, v, Math.max(4, opts.cols * 2), Math.max(4, opts.rows * 2), 3, opts.seed + 131)
      const fine = tileNoise(u, v, Math.max(8, opts.cols * 4), Math.max(8, opts.rows * 4), opts.seed + 157)

      // Edge chipping via small high-frequency noise on the border threshold.
      const chip = tileNoise(u, v, 18, 18, opts.seed + 179) * 0.014
      const edge = Math.max(0, hit.edge + chip)

      const inside = step(gap, gap + bevel, edge)
      const rimZone = step(gap, gap + bevel * 0.7, edge) * (1 - step(gap + bevel * 0.5, gap + bevel * 1.5, edge))
      const dirLight = hit.ex * LIGHT_X + hit.ey * LIGHT_Y

      const pal = opts.altStone && hit.id2 > 0.65 ? opts.altStone : opts.stone
      const cellShift = (hit.id - 0.5) * 0.24
      const domeLight = (hit.lx * LIGHT_X + hit.ly * LIGHT_Y) * 0.11
      let toneT = clamp(0.5 + cellShift + domeLight + tex * 0.15 + fine * 0.05 + dirLight * rimZone * 0.48)
      let col = ramp(pal, toneT)

      if (dirLight > 0.12) col = blend(col, pal[2], rimZone * (dirLight - 0.12) * 0.55)
      else if (dirLight < -0.12) col = blend(col, pal[0], rimZone * (-dirLight - 0.12) * 0.55)

      let crackCut = 0
      if (opts.cracks && opts.cracks > 0) {
        const cr = tileVoronoi(u + wu * 2.2, v + wv * 2.2, opts.cols + 2, opts.rows + 2, opts.seed + 241, 0.85)
        const hasCrack = step(1 - opts.cracks, 1, hit.id2)
        crackCut = (1 - step(0.008, 0.032, cr.edge)) * hasCrack * inside
        col = blend(col, pal[0], crackCut * 0.72)
      }

      let mortarCol = ramp(opts.mortar, clamp(0.35 + tex * 0.2))
      let mossWeight = 0
      let curMortarH = mortarH
      if (opts.moss && opts.mossAmount) {
        const mossPatch = tileFbm(u, v, 7, 7, 3, opts.seed + 313) * 0.5 + 0.5
        mossWeight = step(1 - opts.mossAmount, 1.05 - opts.mossAmount * 0.4, mossPatch) * (1 - step(gap, gap + bevel * 1.6, edge))
        const mossTone = clamp(0.3 + fine * 0.25 + mossPatch * 0.35)
        mortarCol = blend(mortarCol, ramp(opts.moss, mossTone), mossWeight)
        curMortarH = mix(mortarH, mortarH + 0.18, mossWeight)
      }

      const finalCol = blend(mortarCol, col, inside * (1 - mossWeight * 0.65))
      const slabH = stoneH + (hit.id - 0.5) * 0.11 + tex * 0.04 - crackCut * 0.24
      const finalH = mix(curMortarH, slabH, inside)
      const finalRough = mix(mortarRough, clamp(rough + (hit.id2 - 0.5) * 0.1 - rimZone * 0.06 + crackCut * 0.15), inside)
      const finalAo = mix(0.35, clamp(0.88 - crackCut * 0.42 + dirLight * rimZone * 0.08), inside)

      const at = row + px
      canvas.r[at] = finalCol[0]
      canvas.g[at] = finalCol[1]
      canvas.b[at] = finalCol[2]
      canvas.h[at] = finalH
      canvas.rough[at] = finalRough
      canvas.ao[at] = finalAo
    }
  }
}
