/**
 * Paints the ground of the game: `npm run ground`. One picture with all the layers
 * one under the other, as Bevy reads a pile of textures: the colours, with the
 * height in the alpha. More threads share the layers.
 */
import { mkdir, writeFile } from 'node:fs/promises'
import { availableParallelism } from 'node:os'
import { isMainThread, parentPort, Worker } from 'node:worker_threads'
import { PNG } from 'pngjs'
import { SIZE } from './ground-brushes.ts'
import { GROUNDS, paintLayer } from './ground-layers.ts'

const FOLDER = new URL('../../../apps/client/assets/ground/', import.meta.url)
const LAYER = SIZE * SIZE * 4

interface Done {
  index: number
  picture: Uint8Array
  seconds: number
}

if (isMainThread) {
  const color = new PNG({ width: SIZE, height: SIZE * GROUNDS.length })
  const waiting = [...GROUNDS.keys()]
  const paint = (): Promise<void> =>
    new Promise((resolve, reject) => {
      const worker = new Worker(new URL(import.meta.url))
      const next = (): void => {
        const index = waiting.shift()
        if (index === undefined) void worker.terminate().then(() => resolve())
        else worker.postMessage(index)
      }
      worker.on('message', ({ index, picture, seconds }: Done) => {
        color.data.set(picture, index * LAYER)
        console.log(`${index} ${GROUNDS[index]!.name}: ${seconds.toFixed(1)} s`)
        next()
      })
      worker.on('error', reject)
      next()
    })
  await Promise.all(Array.from({ length: Math.min(availableParallelism(), waiting.length) }, paint))
  await mkdir(FOLDER, { recursive: true })
  await writeFile(new URL('color.png', FOLDER), PNG.sync.write(color))
} else {
  parentPort!.on('message', (index: number) => {
    const start = performance.now()
    const picture = paintLayer(GROUNDS[index]!)
    parentPort!.postMessage({ index, picture, seconds: (performance.now() - start) / 1000 } satisfies Done)
  })
}
