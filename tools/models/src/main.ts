/**
 * Makes the 3D models of the game with Three.js and writes them for Bevy.
 *
 * `npm run models -- [name…]`: all of them, or only the ones named. A sculpture takes
 * some seconds, so they are shared out between more threads.
 * `npm run models -- --full tank…` makes the heroes for the portraits, in `full`.
 */
import { mkdir, writeFile } from 'node:fs/promises'
import { availableParallelism } from 'node:os'
import { isMainThread, parentPort, Worker } from 'node:worker_threads'
import { IS_FULL } from './budget.ts'
import { makeToy } from './file.ts'
import { MODELS } from './models.ts'

const FOLDER = new URL(IS_FULL ? '../full/' : '../../../apps/client/assets/models/', import.meta.url)

async function make(name: string): Promise<string> {
  const { bytes, triangles } = await makeToy(name, MODELS[name]!)
  await writeFile(new URL(`${name}.glb`, FOLDER), bytes)
  return `${name}: ${triangles} triangles, ${(bytes.length / 1e3).toFixed(0)} kB`
}

if (isMainThread) {
  const named = process.argv.slice(2).filter((word) => !word.startsWith('--'))
  const names = named.length ? named : Object.keys(MODELS)
  for (const name of names) if (!MODELS[name]) throw new Error(`No model is called ${name}: ${Object.keys(MODELS).join(', ')}`)
  await mkdir(FOLDER, { recursive: true })
  const count = Math.min(availableParallelism(), Math.ceil(names.length / 2))
  if (count < 2) for (const name of names) console.log(await make(name))
  else {
    for (let i = 0; i < count; i++) {
      const worker = new Worker(new URL(import.meta.url), { argv: IS_FULL ? ['--full'] : [] })
      const next = () => {
        const name = names.shift()
        if (name) worker.postMessage(name)
        else void worker.terminate()
      }
      worker.on('message', (line: string) => {
        if (line) console.log(line)
        next()
      })
      worker.on('error', (error) => { throw error })
    }
  }
} else {
  parentPort!.on('message', (name: string) => void make(name).then((line) => parentPort!.postMessage(line)))
  // Ready for the first one.
  parentPort!.postMessage('')
}
