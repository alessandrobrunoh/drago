/**
 * The textures of the packs are palettes of 8 by 4 cells, each a vertical
 * gradient. The colours go into the vertices, so that one material draws
 * everybody and a cell can be dyed for a rune or for a side.
 */

import { SRGBColorSpace, type Color, type Mesh, type MeshStandardMaterial, type Object3D } from 'three'

export const COLUMNS = 8
export const ROWS = 4

export interface Palette {
  size: number
  pixels: Uint8ClampedArray
}

export interface Dye {
  color: number
  /** Light of its own, as a share of the colour. */
  glow?: number
}

export interface Paint {
  /** Missing for the shapes made here, which are all of the `base` colour. */
  palette: Palette | null
  base: Dye
  /** By cell. The others keep the colour of the palette. */
  dyes?: ReadonlyMap<number, Dye>
}

export const cell = (column: number, row: number) => row * COLUMNS + column

export const plain = (color: number, glow = 0): Paint => ({ palette: null, base: { color, glow } })

export function firstMesh(scene: Object3D): Mesh {
  let found: Mesh | undefined
  scene.traverse((object) => {
    if ((object as Mesh).isMesh) found ??= object as Mesh
  })
  if (!found) throw new Error('A model has no mesh')
  return found
}

const PALETTE_SIZE = 256

/** Reads the palette of a model just loaded. */
export function paletteOf(mesh: Mesh): Palette {
  const image = (mesh.material as MeshStandardMaterial).map?.image as CanvasImageSource | undefined
  if (!image) throw new Error(`${mesh.name} has no palette`)
  const canvas = document.createElement('canvas')
  canvas.width = canvas.height = PALETTE_SIZE
  const pen = canvas.getContext('2d', { willReadFrequently: true })!
  pen.drawImage(image, 0, 0, PALETTE_SIZE, PALETTE_SIZE)
  return { size: PALETTE_SIZE, pixels: pen.getImageData(0, 0, PALETTE_SIZE, PALETTE_SIZE).data }
}

const clampCell = (value: number, count: number) => Math.min(count - 1, Math.max(0, Math.floor(value * count)))

/** Colour of a vertex in `out`, and its glow as the result. */
export function colorAt(paint: Paint, u: number, v: number, out: Color): number {
  const { palette, base, dyes } = paint
  if (!palette) {
    out.set(base.color)
    return base.glow ?? 0
  }
  const dye = dyes?.get(cell(clampCell(u, COLUMNS), clampCell(v, ROWS)))
  if (dye) {
    // Keeps the gradient of the cell, lighter at the top.
    const down = v * ROWS - clampCell(v, ROWS)
    out.set(dye.color).multiplyScalar(1.15 - 0.55 * down)
    return dye.glow ?? 0
  }
  const at = (clampCell(v, palette.size) * palette.size + clampCell(u, palette.size)) * 4
  const { pixels } = palette
  out.setRGB(pixels[at]! / 255, pixels[at + 1]! / 255, pixels[at + 2]! / 255, SRGBColorSpace)
  return 0
}
