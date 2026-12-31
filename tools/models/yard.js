/**
 * The ground of `docs/designs/reference.png`: ochre sand laid in brush strokes, worn paving
 * coming out of it, and a deck of dark iron slabs that becomes a road of glowing grates.
 *
 * Everything is painted once on three canvases and lies flat, so feet stay at y = 0:
 * the sand (a tile that repeats), the deck (seen whole) and the road beyond it (a tile).
 * The canvases are drawn in world units, x to the right and z down.
 */
import * as THREE from 'three'

const GROUND = 120
/** Side of the sand tile: wider than the view, so the repetition is never seen. */
const TILE = 24
const TURN = 0.48

// The deck, in its own turned space. The grates start at `x = 1` and go on along +X.
const PANEL = 1.75
const PANELS = 9
const PERIOD = 4
const ROAD = { x: 1, far: -5.2, middle: -2.1, near: 1 }
const DECK = { left: -5, right: ROAD.x + PANELS * PANEL, top: -7, bottom: 5 }
const DEPTH = DECK.bottom - DECK.top

const { clamp, lerp, smoothstep } = THREE.MathUtils

// ---------------------------------------------------------------- chance and colour

function dice(seed) {
  let s = (Math.imul(seed + 1, 0x9e3779b1) ^ 0x5bd1e995) >>> 0
  return (a = 0, b = 1) => {
    s = (s + 0x6d2b79f5) >>> 0
    let t = Math.imul(s ^ (s >>> 15), s | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return a + ((b - a) * ((t ^ (t >>> 14)) >>> 0)) / 4294967296
  }
}

const hash = (x, y, seed) => {
  let h = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(seed, 1274126177)
  h = Math.imul(h ^ (h >>> 13), 1274126177)
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296
}

/** Smooth noise from 0 to 1 that repeats every `TILE` units, with `cells` cells in a tile. */
function noise(x, y, cells, seed) {
  const [u, v] = [(x / TILE) * cells, (y / TILE) * cells]
  const [i, j] = [Math.floor(u), Math.floor(v)]
  const at = (a, b) => hash((((i + a) % cells) + cells) % cells, (((j + b) % cells) + cells) % cells, seed)
  const [s, t] = [smoothstep(u - i, 0, 1), smoothstep(v - j, 0, 1)]
  return lerp(lerp(at(0, 0), at(1, 0), s), lerp(at(0, 1), at(1, 1), s), t)
}

const rgb = (value) => [(value >> 16) & 255, (value >> 8) & 255, value & 255]
const css = (c, alpha = 1) => `rgba(${c[0] | 0},${c[1] | 0},${c[2] | 0},${alpha})`
const mix = (a, b, t) => a.map((v, i) => lerp(v, b[i], t))
const shade = (c, k) => c.map((v) => clamp(v * k, 0, 255))

const SAND = [0x5c4145, 0x7f5a43, 0xa27449, 0xbd8d57, 0xd8ac74].map(rgb)
const STONE = [0x57444c, 0x66504f, 0x725a52, 0x4c3d49].map(rgb)
const IRON = [0x43353d, 0x4d3d42, 0x3b3039].map(rgb)
const RUST = [0x71462f, 0x7e5034, 0x63402f].map(rgb)
const INK = rgb(0x1b1218)
const EDGE = rgb(0xc99a72)

function sandColor(t) {
  const at = clamp(t, 0, 0.999) * (SAND.length - 1)
  return mix(SAND[at | 0], SAND[(at | 0) + 1], at % 1)
}

/** How light the sand is at a place: wide patches with smaller ones inside. */
const sandTone = (x, y) =>
  clamp(
    0.54 + (noise(x, y, 5, 1) - 0.5) * 0.85 + (noise(x, y, 11, 2) - 0.5) * 0.6 + (noise(x, y, 27, 3) - 0.5) * 0.22,
    0,
    1,
  )

// ---------------------------------------------------------------- brushes

/** A canvas whose drawing unit is one unit of the world. */
function canvas(width, height, density) {
  const c = document.createElement('canvas')
  c.width = Math.round(width * density)
  c.height = Math.round(height * density)
  const ctx = c.getContext('2d')
  ctx.scale(c.width / width, c.height / height)
  return ctx
}

function polygon(points) {
  const path = new Path2D()
  points.forEach(([x, y], i) => (i ? path.lineTo(x, y) : path.moveTo(x, y)))
  path.closePath()
  return path
}

/** An uneven rounded mark, as a loaded brush leaves it. */
function dab(x, y, long, wide, angle, random) {
  const [c, s] = [Math.cos(angle), Math.sin(angle)]
  const points = []
  for (let i = 0; i < 9; i++) {
    const turn = (i / 9) * Math.PI * 2
    const [u, v] = [Math.cos(turn) * long * random(0.72, 1.2), Math.sin(turn) * wide * random(0.6, 1.3)]
    points.push([x + u * c - v * s, y + u * s + v * c])
  }
  const path = new Path2D()
  const half = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]
  path.moveTo(...half(points[8], points[0]))
  points.forEach((p, i) => path.quadraticCurveTo(...p, ...half(p, points[(i + 1) % 9])))
  path.closePath()
  return path
}

/** Draws a thing of radius `r` again on the other side when it crosses the tile's edge. */
function wrapped(ctx, x, y, r, draw) {
  for (const ox of [-TILE, 0, TILE]) {
    if (x + ox + r < 0 || x + ox - r > TILE) continue
    for (const oy of [-TILE, 0, TILE]) {
      if (y + oy + r < 0 || y + oy - r > TILE) continue
      ctx.save()
      ctx.translate(ox, oy)
      draw()
      ctx.restore()
    }
  }
}

/** A worn flat stone: its gap, its body in a few strokes, its lit and dark edges. */
function stone(ctx, points, seed, alpha, colors = STONE) {
  const random = dice(seed)
  const path = polygon(points)
  const xs = points.map((p) => p[0])
  const ys = points.map((p) => p[1])
  const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)]
  const color = colors[(random() * colors.length) | 0]
  ctx.save()
  ctx.globalAlpha = alpha
  ctx.lineJoin = 'round'
  ctx.strokeStyle = css(INK, 0.5)
  ctx.lineWidth = 0.075
  ctx.stroke(path)
  const wash = ctx.createLinearGradient(x0, y0, x1, y1)
  wash.addColorStop(0, css(shade(color, 1.22)))
  wash.addColorStop(1, css(shade(color, 0.86)))
  ctx.fillStyle = wash
  ctx.fill(path)
  ctx.clip(path)
  const size = Math.max(x1 - x0, y1 - y0)
  for (let i = 0; i < 9; i++) {
    ctx.fillStyle = css(random() < 0.45 ? mix(color, EDGE, 0.4) : shade(color, random(0.65, 1.2)), random(0.14, 0.34))
    ctx.fill(dab(random(x0, x1), random(y0, y1), size * random(0.1, 0.35), size * random(0.03, 0.12), random(-0.9, 0.3), random))
  }
  // Moved strokes, clipped by the stone: light stays above and on the left, dark below.
  ctx.lineWidth = 0.05
  ctx.translate(-0.022, -0.026)
  ctx.strokeStyle = css(INK, 0.55)
  ctx.stroke(path)
  ctx.translate(0.036, 0.042)
  ctx.lineWidth = 0.026
  ctx.strokeStyle = css(EDGE, 0.42)
  ctx.stroke(path)
  ctx.restore()
}

/** The four corners of a cell of crooked paving; neighbours share them. */
function flag(i, j, step, seed, cells = 4096, gap = 0.04) {
  const corner = (a, b) => {
    const [u, v] = [(a + cells) % cells, (b + cells) % cells]
    // Long waves bend the rows, so that they do not look like a grid.
    const wave = (Math.PI * 2) / cells
    const [du, dv] = [Math.sin(v * wave * 3 + u * wave) * 0.9, Math.sin(u * wave * 4 - v * wave) * 0.9]
    return [(a + du + (hash(u, v, seed) - 0.5) * 0.74) * step, (b + dv + (hash(u, v, seed + 1) - 0.5) * 0.74) * step]
  }
  const four = [corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1)]
  const cx = four.reduce((sum, p) => sum + p[0], 0) / 4
  const cy = four.reduce((sum, p) => sum + p[1], 0) / 4
  const points = []
  four.forEach((p, k) => {
    // Every corner is broken into two points.
    const cut = 0.05 + hash(i * 4 + k, j, seed + 2) * 0.13
    for (const other of [four[(k + 3) % 4], four[(k + 1) % 4]]) {
      const [x, y] = [lerp(p[0], other[0], cut), lerp(p[1], other[1], cut)]
      points.push([lerp(x, cx, gap), lerp(y, cy, gap)])
    }
  })
  return { points, x: cx, y: cy }
}

/** Grains and chips; each one has its little shadow. */
function grit(ctx, x, y, r, random, colors = STONE) {
  const angle = random(0, 3)
  ctx.fillStyle = css(INK, 0.38)
  ctx.fill(dab(x + r * 0.4, y + r * 0.45, r * 1.15, r * 0.8, angle, random))
  const color = colors[(random() * colors.length) | 0]
  ctx.fillStyle = css(shade(color, random(1, 1.45)))
  ctx.fill(dab(x, y, r, r * 0.72, angle, random))
  ctx.fillStyle = css(EDGE, 0.55)
  ctx.fill(dab(x - r * 0.25, y - r * 0.28, r * 0.45, r * 0.22, angle, random))
}

// ---------------------------------------------------------------- the sand

function paintSand() {
  const ctx = canvas(TILE, TILE, 2048 / TILE)
  const random = dice(41)
  ctx.fillStyle = css(sandColor(0.56))
  ctx.fillRect(0, 0, TILE, TILE)

  // From the widest brush to the thinnest; each mark takes the colour of its place.
  const brushes = [
    [1500, 0.55, 1.25, 0.5, 0.42, 0.06],
    [4200, 0.2, 0.55, 0.36, 0.36, 0.13],
    [6500, 0.06, 0.24, 0.3, 0.38, 0.2],
  ]
  for (const [count, from, to, flat, alpha, stray] of brushes) {
    for (let i = 0; i < count; i++) {
      const [x, y, long] = [random(0, TILE), random(0, TILE), random(from, to)]
      const angle = -0.35 + (noise(x, y, 6, 9) - 0.5) * 2.4 + random(-0.3, 0.3)
      const path = dab(x, y, long, long * flat * random(0.6, 1.2), angle, random)
      ctx.fillStyle = css(sandColor(sandTone(x, y) + random(-stray, stray)), alpha * random(0.6, 1.2))
      wrapped(ctx, x, y, long * 1.5, () => ctx.fill(path))
    }
  }

  // Low ripples: a dark hollow with a lit lip over it.
  for (let i = 0; i < 420; i++) {
    const [x, y, long] = [random(0, TILE), random(0, TILE), random(0.18, 0.6)]
    const angle = -0.3 + (noise(x, y, 6, 9) - 0.5) * 1.6
    const hollow = dab(x, y + 0.045, long, 0.045, angle, random)
    const lip = dab(x, y, long * 0.85, 0.026, angle, random)
    wrapped(ctx, x, y, 1, () => {
      ctx.fillStyle = css(SAND[0], 0.3)
      ctx.fill(hollow)
      ctx.fillStyle = css(rgb(0xf3c983), 0.4)
      ctx.fill(lip)
    })
  }

  // Old paving that shows where the sand is thin.
  const cells = 32
  const step = TILE / cells
  for (let j = 0; j < cells; j++) {
    for (let i = 0; i < cells; i++) {
      const { points, x, y } = flag(i, j, step, 21, cells)
      const bare = noise(x, y, 6, 14) * 0.75 + noise(x, y, 15, 15) * 0.25 + (hash(i, j, 16) - 0.5) * 0.3
      const alpha = smoothstep(bare, 0.54, 0.82) * 0.6
      if (alpha < 0.04) continue
      const dirt = dab(x, y, step * 0.95, step * 0.8, 0, random)
      wrapped(ctx, x, y, step * 1.5, () => {
        ctx.fillStyle = css(SAND[0], alpha * 0.55)
        ctx.fill(dirt)
        stone(ctx, points, j * cells + i, alpha)
      })
    }
  }

  // Sand blown back over the stones, then grains.
  for (let i = 0; i < 2600; i++) {
    const [x, y, long] = [random(0, TILE), random(0, TILE), random(0.08, 0.42)]
    const path = dab(x, y, long, long * 0.3, random(-0.8, 0.2), random)
    ctx.fillStyle = css(sandColor(sandTone(x, y) + random(-0.05, 0.2)), random(0.2, 0.5))
    wrapped(ctx, x, y, 0.7, () => ctx.fill(path))
  }
  for (let i = 0; i < 1100; i++) {
    const [x, y] = [random(0.1, TILE - 0.1), random(0.1, TILE - 0.1)]
    const thick = noise(x, y, 9, 18)
    if (random() < thick * thick * 1.6) grit(ctx, x, y, random(0.012, 0.05), random)
  }
  return ctx.canvas
}

// ---------------------------------------------------------------- iron

/** A line cut in the metal: dark, with its lower lip in the light. */
function groove(ctx, path, width, light = 0.5) {
  ctx.save()
  ctx.lineJoin = 'round'
  ctx.translate(width * 0.45, width * 0.5)
  ctx.strokeStyle = css(EDGE, light)
  ctx.lineWidth = width
  ctx.stroke(path)
  ctx.translate(-width * 0.45, -width * 0.5)
  ctx.strokeStyle = css(INK, 0.88)
  ctx.stroke(path)
  ctx.restore()
}

function rivet(ctx, x, y, r = 0.038) {
  const disc = (dx, dy, size, color) => {
    ctx.fillStyle = color
    ctx.beginPath()
    ctx.arc(x + dx, y + dy, size, 0, Math.PI * 2)
    ctx.fill()
  }
  disc(r * 0.35, r * 0.45, r * 1.25, css(INK, 0.8))
  disc(0, 0, r, css(rgb(0x7b6059)))
  disc(-r * 0.25, -r * 0.3, r * 0.45, css(EDGE, 0.85))
}

const chamfered = (x0, y0, x1, y1, cut) =>
  polygon([
    [x0 + cut, y0], [x1 - cut, y0], [x1, y0 + cut], [x1, y1 - cut],
    [x1 - cut, y1], [x0 + cut, y1], [x0, y1 - cut], [x0, y0 + cut],
  ])

/** A plate of metal with worn paint and bevelled sides. */
function plate(ctx, x0, y0, x1, y1, seed, colors = IRON, cut = 0.05) {
  const random = dice(seed)
  const path = chamfered(x0, y0, x1, y1, cut)
  const color = colors[(random() * colors.length) | 0]
  const [w, h] = [x1 - x0, y1 - y0]
  ctx.save()
  const wash = ctx.createLinearGradient(x0, y0, x0 + w * 0.6, y1)
  wash.addColorStop(0, css(shade(color, 1.28)))
  wash.addColorStop(0.55, css(color))
  wash.addColorStop(1, css(shade(color, 0.8)))
  ctx.fillStyle = wash
  ctx.fill(path)
  ctx.clip(path)
  const marks = Math.ceil(14 + w * h * 45)
  for (let i = 0; i < marks; i++) {
    const long = random(0.04, 0.28)
    const tint = random() < 0.28 ? mix(color, RUST[1], 0.7) : random() < 0.3 ? mix(color, EDGE, 0.35) : shade(color, random(0.6, 1.3))
    ctx.fillStyle = css(tint, random(0.12, 0.32))
    ctx.fill(dab(random(x0, x1), random(y0, y1), long, long * random(0.15, 0.4), random(-0.8, 0.2), random))
  }
  for (let i = 0; i < w * h * 5; i++) {
    const [x, y, a, l] = [random(x0, x1), random(y0, y1), random(-1, 0.4), random(0.05, 0.22)]
    ctx.strokeStyle = random() < 0.5 ? css(INK, 0.4) : css(EDGE, 0.32)
    ctx.lineWidth = random(0.006, 0.014)
    ctx.beginPath()
    ctx.moveTo(x, y)
    ctx.lineTo(x + Math.cos(a) * l, y + Math.sin(a) * l)
    ctx.stroke()
  }
  ctx.lineWidth = 0.07
  ctx.translate(-0.016, -0.02)
  ctx.strokeStyle = css(INK, 0.75)
  ctx.stroke(path)
  ctx.translate(0.034, 0.042)
  ctx.lineWidth = 0.03
  ctx.strokeStyle = css(EDGE, 0.55)
  ctx.stroke(path)
  ctx.restore()
}

/** A slab with crossed bands, a diamond and curls cut in rusty iron. */
function engraved(ctx, x0, y0, x1, y1, seed) {
  plate(ctx, x0, y0, x1, y1, seed, IRON, 0.09)
  const inset = 0.13
  plate(ctx, x0 + inset, y0 + inset, x1 - inset, y1 - inset, seed + 1, RUST, 0.13)
  groove(ctx, chamfered(x0 + inset, y0 + inset, x1 - inset, y1 - inset, 0.13), 0.035)

  ctx.save()
  ctx.translate((x0 + x1) / 2, (y0 + y1) / 2)
  const [a, b] = [(x1 - x0) / 2 - 0.24, (y1 - y0) / 2 - 0.24]
  groove(ctx, chamfered(-a, -b, a, b, 0.12), 0.022)
  const bands = new Path2D()
  const long = Math.hypot(a, b)
  const [nx, ny] = [(b / long) * 0.065, (a / long) * 0.065]
  for (const side of [-1, 1]) {
    for (const edge of [-1, 1]) {
      for (const end of [-1, 1]) {
        bands.moveTo(end * a * 0.34 + nx * edge, side * end * b * 0.34 - side * ny * edge)
        bands.lineTo(end * a * 0.9 + nx * edge, side * end * b * 0.9 - side * ny * edge)
      }
    }
  }
  groove(ctx, bands, 0.024)
  const diamond = (k) => polygon([[0, -b * k], [a * k, 0], [0, b * k], [-a * k, 0]])
  groove(ctx, diamond(0.46), 0.034)
  groove(ctx, diamond(0.29), 0.02)
  const curls = new Path2D()
  for (const s of [-1, 1]) {
    // A triangle on each side, with a hook in it.
    for (const [px, py] of [[s, 0], [0, s]]) {
      const at = (along, over) => [(px * along + py * over) * a, (py * along + px * over) * b]
      curls.moveTo(...at(0.9, -0.62))
      curls.lineTo(...at(0.58, 0))
      curls.lineTo(...at(0.9, 0.62))
      curls.moveTo(...at(0.88, -0.3))
      curls.quadraticCurveTo(...at(0.66, 0), ...at(0.88, 0.2))
      curls.quadraticCurveTo(...at(0.9, 0), ...at(0.8, 0))
    }
  }
  groove(ctx, curls, 0.021)
  rivet(ctx, 0, 0, 0.055)
  ctx.restore()
  for (const x of [x0 + 0.075, x1 - 0.075]) for (const y of [y0 + 0.075, y1 - 0.075]) rivet(ctx, x, y, 0.03)
}

/** A slab filled with cracked flagstones inside an iron frame. */
function flagged(ctx, x0, y0, x1, y1, seed) {
  plate(ctx, x0, y0, x1, y1, seed, IRON, 0.07)
  const inset = 0.09
  ctx.save()
  ctx.clip(chamfered(x0 + inset, y0 + inset, x1 - inset, y1 - inset, 0.1))
  ctx.fillStyle = css(rgb(0x281c24))
  ctx.fillRect(x0, y0, x1 - x0, y1 - y0)
  const step = 0.74
  for (let j = Math.floor(y0 / step) - 1; j * step < y1 + step; j++) {
    for (let i = Math.floor(x0 / step) - 1; i * step < x1 + step; i++) {
      stone(ctx, flag(i + 512, j + 512, step, seed, 4096, 0.022).points.map(([x, y]) => [x - 512 * step, y - 512 * step]), seed + i * 31 + j * 57, 0.94)
    }
  }
  ctx.restore()
  groove(ctx, chamfered(x0 + inset, y0 + inset, x1 - inset, y1 - inset, 0.1), 0.03, 0.4)
}

// ---------------------------------------------------------------- the grates

/** One panel of mesh over the furnace. `fire` is the canvas of what shines by itself. */
function grate(ctx, fire, x0, y0, x1, y1, seed, heat) {
  const random = dice(seed)
  plate(ctx, x0, y0, x1, y1, seed, IRON, 0.03)
  fire.fillStyle = '#000'
  fire.fillRect(x0, y0, x1 - x0, y1 - y0)
  const inset = 0.12
  const [l, t, r, b] = [x0 + inset, y0 + inset, x1 - inset, y1 - inset]
  const hole = chamfered(l, t, r, b, 0.2)
  ctx.save()
  fire.save()
  ctx.clip(hole)
  fire.clip(hole)
  ctx.fillStyle = '#170e14'
  ctx.fillRect(l, t, r - l, b - t)

  // Uneven embers in the dark below.
  const pools = []
  for (let i = 0; i < 6; i++) pools.push([random(l, r), random(t, b), random(0.6, 1.3), heat * random(0.55, 1)])
  const glow = (to, strength, hot, warm) => {
    for (const [x, y, size, power] of pools) {
      const light = to.createRadialGradient(x, y, 0, x, y, size)
      light.addColorStop(0, css(hot, power * strength))
      light.addColorStop(0.5, css(warm, power * strength * 0.6))
      light.addColorStop(1, css(warm, 0))
      to.fillStyle = light
      to.fillRect(l, t, r - l, b - t)
    }
  }
  glow(ctx, 0.75, rgb(0xe08a2c), rgb(0x8c3d17))
  glow(fire, 0.95, rgb(0xffa437), rgb(0xc24c12))

  const step = 0.23
  const mesh = new Path2D()
  const tall = b - t
  for (let x = l - tall; x < r + tall; x += step) {
    mesh.moveTo(x, t)
    mesh.lineTo(x + tall * 0.8, b)
    mesh.moveTo(x, t)
    mesh.lineTo(x - tall * 0.8, b)
  }
  const bars = (to, dx, dy, width, color) => {
    to.save()
    to.translate(dx, dy)
    to.lineWidth = width
    to.strokeStyle = color
    to.stroke(mesh)
    to.restore()
  }
  bars(ctx, 0.014, 0.026, 0.07, css(INK, 0.95))
  bars(ctx, 0, 0, 0.058, css(rgb(0x46373d)))
  bars(ctx, -0.012, -0.016, 0.018, css(rgb(0x94715f), 0.75))
  bars(fire, 0.004, 0.008, 0.064, '#000')
  // The iron over the embers takes some of their colour.
  fire.globalCompositeOperation = 'lighter'
  glow(fire, 0.13, rgb(0xff8a2a), rgb(0xa03c10))
  ctx.restore()
  fire.restore()
  groove(ctx, hole, 0.034, 0.6)
  for (const x of [x0 + 0.1, x1 - 0.1]) for (const y of [y0 + 0.1, y1 - 0.1]) rivet(ctx, x, y, 0.032)
}

const look = (i) => ((i % PERIOD) + PERIOD) % PERIOD

/** The `i`-th stretch of road: from the ninth on, one every `PERIOD` is the same. */
function stretch(ctx, fire, i) {
  const x = ROAD.x + i * PANEL
  const seed = 700 + look(i) * 10
  const rows = [[ROAD.far, ROAD.middle, Math.min(1, 0.3 + 0.16 * i)], [ROAD.middle, ROAD.near, Math.min(0.75, 0.16 + 0.09 * i)]]
  ctx.fillStyle = css(rgb(0x20161d))
  ctx.fillRect(x - 0.01, ROAD.far, PANEL + 0.02, ROAD.near - ROAD.far)
  rows.forEach(([top, bottom, heat], row) => {
    grate(ctx, fire, x + 0.05, top + 0.11, x + PANEL - 0.05, bottom - 0.11, seed + row, heat)
  })
  for (const [k, z] of [ROAD.far, ROAD.middle, ROAD.near].entries()) {
    plate(ctx, x + 0.012, z - 0.1, x + PANEL - 0.012, z + 0.1, seed + 4 + k, IRON, 0.02)
    rivet(ctx, x + 0.12, z)
    rivet(ctx, x + PANEL - 0.12, z)
  }
}

/** Broken stones along a side of the road, before (`under`) and after it is laid. */
function verge(ctx, i, under) {
  const random = dice(900 + look(i) * 2 + (under ? 0 : 1))
  const x = ROAD.x + i * PANEL
  for (const [z, out] of [[ROAD.far - 0.1, -1], [ROAD.near + 0.1, 1]]) {
    // On the near side the slabs come first.
    if (out > 0 && i < 1) continue
    if (under) {
      for (let k = 0; k < 6; k++) {
        const far = random() ** 1.5 * 1.25
        rubble(ctx, x + random(0, PANEL), z + out * far, random(0.16, 0.34), random, 0.7 - far * 0.42)
      }
    } else {
      drift(ctx, x, z, x + PANEL, z, 13, random)
    }
  }
}

function rubble(ctx, x, y, size, random, alpha) {
  const count = 5 + ((random() * 3) | 0)
  const turn = random(0, 3)
  const points = []
  for (let k = 0; k < count; k++) {
    const angle = turn + ((k + random(-0.25, 0.25)) / count) * Math.PI * 2
    points.push([x + Math.cos(angle) * size * random(0.8, 1.2), y + Math.sin(angle) * size * random(0.65, 1)])
  }
  stone(ctx, points, (random() * 1e6) | 0, clamp(alpha, 0.1, 1))
}

/** Sand blown over an edge: thin tongues, and grains around them. */
function drift(ctx, x0, y0, x1, y1, count, random) {
  for (let k = 0; k < count; k++) {
    const at = random()
    const [x, y] = [lerp(x0, x1, at) + random(-0.16, 0.16), lerp(y0, y1, at) + random(-0.16, 0.16)]
    const long = random(0.1, 0.42)
    const angle = random(-0.7, 0.35)
    const tone = random(0.35, 0.72)
    for (const [size, alpha] of [[1.25, 0.2], [0.85, 0.34], [0.5, 0.4]]) {
      ctx.fillStyle = css(sandColor(tone + (1 - size) * 0.12), alpha)
      ctx.fill(dab(x, y, long * size, long * 0.36 * size, angle, random))
    }
    if (random() < 0.7) grit(ctx, x + random(-0.3, 0.3), y + random(-0.25, 0.25), random(0.014, 0.045), random)
  }
}

// ---------------------------------------------------------------- the deck

const [LEFT, SPLIT, RIGHT, BACK, FRONT] = [-2.7, -0.92, 2.75, ROAD.far, 2.7]
const SLABS = [
  [flagged, LEFT, BACK, SPLIT, -3.7],
  [flagged, LEFT, -3.7, SPLIT, -2.1],
  [engraved, LEFT, -2.1, SPLIT, -0.12],
  [flagged, LEFT, -0.12, SPLIT, 0.7],
  [engraved, LEFT, 0.7, SPLIT, FRONT],
  [flagged, SPLIT, BACK, ROAD.x, -3.5],
  [flagged, SPLIT, -3.5, ROAD.x, ROAD.middle],
  [flagged, SPLIT, ROAD.middle, ROAD.x, ROAD.near],
  [flagged, SPLIT, ROAD.near, ROAD.x, FRONT],
  [flagged, ROAD.x, ROAD.near, RIGHT, FRONT],
]

function paintDeck() {
  const width = DECK.right - DECK.left
  const ctx = canvas(width, DEPTH, 140)
  const fire = canvas(width, DEPTH, 70)
  fire.fillStyle = '#000'
  fire.fillRect(0, 0, width, DEPTH)
  for (const c of [ctx, fire]) c.translate(-DECK.left, -DECK.top)
  const random = dice(77)

  // Paving that breaks up as it goes away from the slabs.
  const step = 0.7
  for (let j = Math.ceil(DECK.top / step); (j + 1) * step < DECK.bottom; j++) {
    for (let i = Math.ceil(DECK.left / step); (i + 1) * step < RIGHT + 1.8; i++) {
      const cell = flag(i + 512, j + 512, step, 51)
      const [x, y] = [cell.x - 512 * step, cell.y - 512 * step]
      const away = Math.hypot(Math.max(LEFT - x, 0, x - RIGHT), Math.max(BACK - y, 0, y - FRONT))
      const alpha = (1 - smoothstep(away + hash(i, j, 53) * 1.1 - 0.35, 0.3, 1.75)) * 0.9
      if (alpha > 0.05) stone(ctx, cell.points.map(([u, v]) => [u - 512 * step, v - 512 * step]), i * 91 + j * 17, alpha)
    }
  }
  for (let i = 0; i <= PANELS; i++) verge(ctx, i, true)

  // Dirt gathered around the iron, soft on the outside.
  ctx.lineJoin = 'round'
  const outline = polygon([[LEFT, BACK], [ROAD.x, BACK], [ROAD.x, ROAD.near], [RIGHT, ROAD.near], [RIGHT, FRONT], [LEFT, FRONT]])
  for (const wide of [0.6, 0.42, 0.26]) {
    ctx.strokeStyle = css(rgb(0x2b1b22), 0.17)
    ctx.lineWidth = wide
    ctx.stroke(outline)
    for (const z of [ROAD.far, ROAD.near]) ctx.strokeRect(ROAD.x, z, DECK.right, 0.001)
  }

  ctx.fillStyle = css(rgb(0x20161d))
  ctx.fill(outline)
  SLABS.forEach(([draw, x0, y0, x1, y1], i) => draw(ctx, x0 + 0.06, y0 + 0.06, x1 - 0.06, y1 - 0.06, 300 + i * 20))
  // Girders that hold the slabs together.
  const girders = [
    [LEFT - 0.09, BACK, LEFT + 0.09, FRONT], [SPLIT - 0.09, BACK, SPLIT + 0.09, FRONT],
    [LEFT, BACK - 0.09, ROAD.x, BACK + 0.09], [LEFT, FRONT - 0.09, RIGHT, FRONT + 0.09],
    [LEFT, -2.19, ROAD.x, -2.01], [RIGHT - 0.08, ROAD.near, RIGHT + 0.08, FRONT],
  ]
  girders.forEach(([x0, y0, x1, y1], i) => {
    plate(ctx, x0, y0, x1, y1, 520 + i, IRON, 0.02)
    const [w, h] = [x1 - x0, y1 - y0]
    const count = Math.round(Math.max(w, h) / 0.9)
    for (let k = 0; k <= count; k++) {
      const at = lerp(0.09, Math.max(w, h) - 0.09, k / count)
      if (w > h) rivet(ctx, x0 + at, (y0 + y1) / 2)
      else rivet(ctx, (x0 + x1) / 2, y0 + at)
    }
  })

  for (let i = 0; i <= PANELS; i++) stretch(ctx, fire, i)
  plate(ctx, ROAD.x - 0.1, BACK - 0.1, ROAD.x + 0.1, FRONT, 560, IRON, 0.02)
  for (let z = BACK + 0.2; z < FRONT; z += 0.72) rivet(ctx, ROAD.x, z)

  for (let i = 0; i <= PANELS; i++) verge(ctx, i, false)
  drift(ctx, LEFT, BACK, LEFT, FRONT, 52, random)
  drift(ctx, LEFT, FRONT, RIGHT, FRONT, 40, random)
  drift(ctx, RIGHT, ROAD.near, RIGHT, FRONT, 15, random)
  drift(ctx, LEFT, BACK, ROAD.x, BACK, 26, random)
  // Dust on the slabs: little, so that the engravings stay clean.
  for (let i = 0; i < 90; i++) {
    const [x, y, long] = [random(LEFT, ROAD.x), random(BACK, FRONT), random(0.08, 0.4)]
    ctx.fillStyle = css(sandColor(random(0.3, 0.7)), random(0.06, 0.17))
    ctx.fill(dab(x, y, long, long * 0.3, random(-0.7, 0.2), random))
  }
  return [ctx.canvas, fire.canvas]
}

/** The tile of the road past the deck; it goes on from the panel where the deck stops. */
function paintRoad() {
  const width = PERIOD * PANEL
  const ctx = canvas(width, DEPTH, 96)
  const fire = canvas(width, DEPTH, 48)
  fire.fillStyle = '#000'
  fire.fillRect(0, 0, width, DEPTH)
  for (const c of [ctx, fire]) c.translate(-DECK.right, -DECK.top)
  const each = (draw) => {
    for (let i = PANELS - 1; i <= PANELS + PERIOD; i++) draw(i)
  }
  each((i) => verge(ctx, i, true))
  each((i) => stretch(ctx, fire, i))
  each((i) => verge(ctx, i, false))
  return [ctx.canvas, fire.canvas]
}

// ---------------------------------------------------------------- the group

function texture(image, across = 1, along = 1) {
  const map = new THREE.CanvasTexture(image)
  map.colorSpace = THREE.SRGBColorSpace
  map.wrapS = across > 1 ? THREE.RepeatWrapping : THREE.ClampToEdgeWrapping
  map.wrapT = along > 1 ? THREE.RepeatWrapping : THREE.ClampToEdgeWrapping
  map.repeat.set(across, along)
  map.anisotropy = 8
  return map
}

function sheet(name, width, depth, x, y, z, material) {
  const geometry = new THREE.PlaneGeometry(width, depth).rotateX(-Math.PI / 2)
  const mesh = new THREE.Mesh(geometry, material)
  mesh.name = name
  mesh.position.set(x, y, z)
  mesh.receiveShadow = true
  return mesh
}

const iron = ([paint, fire], across = 1) =>
  new THREE.MeshStandardMaterial({
    map: texture(paint, across),
    emissiveMap: texture(fire, across),
    emissive: 0xffffff,
    emissiveIntensity: 1.7,
    roughness: 0.82,
    transparent: true,
    depthWrite: false,
  })

/** The whole ground, its middle at the origin and its surface at y = 0. */
export function yard() {
  const group = new THREE.Group()
  group.name = 'yard'

  const times = GROUND / TILE
  const sand = new THREE.MeshStandardMaterial({ map: texture(paintSand(), times, times), roughness: 0.96 })
  group.add(sheet('sand', GROUND, GROUND, 0, -0.012, 0, sand))

  const deck = new THREE.Group()
  deck.name = 'deck'
  deck.rotation.y = TURN
  const middle = (DECK.top + DECK.bottom) / 2
  const width = DECK.right - DECK.left
  deck.add(sheet('slabs', width, DEPTH, DECK.left + width / 2, 0, middle, iron(paintDeck())))
  const tiles = 6
  const length = tiles * PERIOD * PANEL
  deck.add(sheet('road', length, DEPTH, DECK.right + length / 2, 0, middle, iron(paintRoad(), tiles)))
  group.add(deck)
  return group
}
