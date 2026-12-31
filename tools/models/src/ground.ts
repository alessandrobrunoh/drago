/**
 * Paints the ground of the game: `npm run ground`. One picture with all the layers
 * one under the other, as Bevy reads a pile of textures: the colours, with the
 * height in the alpha.
 */
import { mkdir, writeFile } from 'node:fs/promises'
import { PNG } from 'pngjs'
import { GroundCanvas } from './ground-brushes.ts'
import { GROUNDS } from './ground-layers.ts'

/** Pixels on each side of a layer, that covers four metres. */
const SIZE = 512
const FOLDER = new URL('../../../apps/client/assets/ground/', import.meta.url)

const color = new PNG({ width: SIZE, height: SIZE * GROUNDS.length })
for (const [index, ground] of GROUNDS.entries()) {
  const canvas = new GroundCanvas(SIZE)
  ground.paint(canvas)
  color.data.set(canvas.pack(ground), index * SIZE * SIZE * 4)
  console.log(`${index} ${ground.name}`)
}
await mkdir(FOLDER, { recursive: true })
await writeFile(new URL('color.png', FOLDER), PNG.sync.write(color))
