/** The small drawings of particles and signs, painted on one canvas at the start. */

import { CanvasTexture, LinearFilter, LinearMipmapLinearFilter } from 'three'

export const CELL = {
  dot: 0,
  flame: 1,
  puff: 2,
  spark: 3,
  feather: 4,
  star: 5,
  ringlet: 6,
  cross: 7,
  /** The first of `GLYPHS` in a row. */
  glyph: 8,
  silenced: 14,
  chevron: 15,
} as const
export const GLYPHS = 6

const SIDE = 4
const PIXELS = 128

/** The texture only has a meaning in its alpha: the shaders give the colour. */
export function createAtlas(): CanvasTexture {
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = SIDE * PIXELS
  const pen = canvas.getContext('2d')!
  pen.lineCap = 'round'
  pen.lineJoin = 'round'
  const paint = (cell: number, draw: (pen: CanvasRenderingContext2D) => void) => {
    pen.save()
    // Every drawing goes from -1 to 1, with y down.
    pen.translate(((cell % SIDE) + 0.5) * PIXELS, (Math.floor(cell / SIDE) + 0.5) * PIXELS)
    pen.scale(PIXELS / 2, PIXELS / 2)
    pen.strokeStyle = pen.fillStyle = '#fff'
    pen.lineWidth = 0.13
    draw(pen)
    pen.restore()
  }

  paint(CELL.dot, (pen) => glow(pen, 0, 0, 0.95, 1))
  paint(CELL.flame, flame)
  paint(CELL.puff, puff)
  paint(CELL.spark, (pen) => {
    pen.scale(0.35, 1)
    glow(pen, 0, 0, 0.92, 1)
  })
  paint(CELL.feather, feather)
  paint(CELL.star, star)
  paint(CELL.ringlet, (pen) => circle(pen, 0.72))
  paint(CELL.cross, (pen) => {
    pen.lineWidth = 0.42
    lines(pen, [[0, -0.6], [0, 0.6]], [[-0.6, 0], [0.6, 0]])
  })
  RUNES.forEach((rune, i) => paint(CELL.glyph + i, (pen) => lines(pen, ...rune)))
  paint(CELL.silenced, (pen) => {
    circle(pen, 0.78)
    pen.lineWidth = 0.1
    lines(pen, ...RUNES[0]!.map((line) => line.map(([x, y]): Dot => [x * 0.62, y * 0.62])))
    pen.lineWidth = 0.17
    lines(pen, [[-0.55, 0.55], [0.55, -0.55]])
  })
  paint(CELL.chevron, (pen) => {
    pen.lineWidth = 0.2
    lines(pen, [[-0.6, 0.1], [0, -0.45], [0.6, 0.1]], [[-0.6, 0.6], [0, 0.05], [0.6, 0.6]])
  })

  const texture = new CanvasTexture(canvas)
  texture.minFilter = LinearMipmapLinearFilter
  texture.magFilter = LinearFilter
  return texture
}

/** The alpha of a cell, for a point from 0 to 1 with y up. */
export const ATLAS = /* glsl */ `
uniform sampler2D uAtlas;
float drawing(float cell, vec2 at) {
  float i = floor(cell + 0.5);
  vec2 corner = vec2(mod(i, ${SIDE}.0), ${SIDE - 1}.0 - floor(i / ${SIDE}.0));
  // Away from the neighbours, which the smaller copies would mix in.
  return texture2D(uAtlas, (corner + clamp(at, 0.03, 0.97)) / ${SIDE}.0).a;
}
`

type Dot = [x: number, y: number]

/** Angular signs, all of the same family. */
const RUNES: Dot[][][] = [
  [[[0, -0.8], [0, 0.8]], [[-0.45, -0.35], [0, -0.8], [0.45, -0.35]], [[-0.45, 0.2], [0.45, 0.2]]],
  [[[-0.4, -0.75], [-0.4, 0.75]], [[-0.4, -0.75], [0.45, -0.25], [-0.4, 0.2]], [[0, 0], [0.45, 0.75]]],
  [[[0, -0.8], [0.5, 0], [0, 0.8], [-0.5, 0], [0, -0.8]], [[0, -0.25], [0, 0.25]]],
  [[[-0.5, -0.7], [0.5, -0.7], [-0.5, 0.7], [0.5, 0.7]], [[-0.25, 0], [0.25, 0]]],
  [[[-0.45, -0.75], [0, -0.1], [0.45, -0.75]], [[0, -0.1], [0, 0.8]], [[-0.35, 0.4], [0.35, 0.4]]],
  [[[-0.5, 0.75], [-0.5, -0.4], [0, -0.8], [0.5, -0.4], [0.5, 0.75]], [[-0.5, 0.1], [0.5, 0.1]]],
]

function lines(pen: CanvasRenderingContext2D, ...paths: Dot[][]): void {
  pen.beginPath()
  for (const path of paths) path.forEach(([x, y], i) => (i ? pen.lineTo(x, y) : pen.moveTo(x, y)))
  pen.stroke()
}

function circle(pen: CanvasRenderingContext2D, radius: number): void {
  pen.beginPath()
  pen.arc(0, 0, radius, 0, Math.PI * 2)
  pen.stroke()
}

function glow(pen: CanvasRenderingContext2D, x: number, y: number, radius: number, strength: number): void {
  const light = pen.createRadialGradient(x, y, 0, x, y, radius)
  light.addColorStop(0, `rgba(255,255,255,${strength})`)
  light.addColorStop(0.35, `rgba(255,255,255,${strength * 0.55})`)
  light.addColorStop(1, 'rgba(255,255,255,0)')
  pen.fillStyle = light
  pen.fillRect(-3, -3, 6, 6)
}

/** A sharp tongue: the fire must not look like smoke. */
function flame(pen: CanvasRenderingContext2D): void {
  for (const [size, alpha] of [[1, 0.35], [0.78, 0.5], [0.5, 1]] as const) {
    pen.globalAlpha = alpha
    pen.beginPath()
    pen.moveTo(0.12 * size, 0.85 - 1.7 * size)
    pen.bezierCurveTo(0.1 * size, 0.85 - 1.15 * size, 0.62 * size, 0.85 - 0.95 * size, 0.55 * size, 0.85 - 0.45 * size)
    pen.bezierCurveTo(0.5 * size, 0.85, -0.5 * size, 0.85, -0.55 * size, 0.85 - 0.45 * size)
    pen.bezierCurveTo(-0.6 * size, 0.85 - 0.85 * size, -0.1 * size, 0.85 - 0.95 * size, 0.12 * size, 0.85 - 1.7 * size)
    pen.fill()
  }
}

function puff(pen: CanvasRenderingContext2D): void {
  const bumps = [[0, 0, 0.6], [-0.36, 0.1, 0.45], [0.36, 0.14, 0.42], [-0.12, -0.32, 0.45], [0.26, -0.22, 0.4]] as const
  for (const [x, y, radius] of bumps) glow(pen, x, y, radius, 0.6)
}

function feather(pen: CanvasRenderingContext2D): void {
  pen.rotate(0.35)
  pen.globalAlpha = 0.8
  pen.beginPath()
  pen.moveTo(0, -0.85)
  pen.quadraticCurveTo(0.42, -0.3, 0.12, 0.5)
  pen.lineTo(-0.12, 0.5)
  pen.quadraticCurveTo(-0.34, -0.25, 0, -0.85)
  pen.fill()
  pen.globalAlpha = 1
  pen.lineWidth = 0.06
  lines(pen, [[0, -0.7], [0, 0.88]])
}

/** Four long points, as a light seen through a lens. */
function star(pen: CanvasRenderingContext2D): void {
  glow(pen, 0, 0, 0.45, 0.8)
  pen.fillStyle = '#fff'
  pen.beginPath()
  for (let i = 0; i < 8; i++) {
    const away = i % 2 ? 0.13 : 0.92
    const angle = (i * Math.PI) / 4
    pen.lineTo(Math.cos(angle) * away, Math.sin(angle) * away)
  }
  pen.fill()
}
