/**
 * Paints the ground of the game: `npm run ground`. Two pictures with all the
 * layers one under the other, as Bevy reads a pile of textures: the colours with
 * the height, and the slopes with how rough and how open to the sky it is.
 */
import { mkdir, writeFile } from 'node:fs/promises'
import { PNG } from 'pngjs'
import { GroundCanvas } from './ground-brushes.ts'
import { GROUNDS } from './ground-layers.ts'

/** Pixels on each side of a layer, that covers four metres. */
const SIZE = 512
const FOLDER = new URL('../../../apps/client/assets/ground/', import.meta.url)

const [color, relief] = [0, 1].map(() => new PNG({ width: SIZE, height: SIZE * GROUNDS.length }))
for (const [index, ground] of GROUNDS.entries()) {
  const canvas = new GroundCanvas(SIZE)
  ground.paint(canvas)
  const layer = canvas.pack(ground.relief)
  color!.data.set(layer.color, index * SIZE * SIZE * 4)
  relief!.data.set(layer.relief, index * SIZE * SIZE * 4)
  console.log(`${index} ${ground.name}: ${layer.avgLuma.toFixed(2)}`)
}
await mkdir(FOLDER, { recursive: true })
await writeFile(new URL('color.png', FOLDER), PNG.sync.write(color!))
await writeFile(new URL('relief.png', FOLDER), PNG.sync.write(relief!))
