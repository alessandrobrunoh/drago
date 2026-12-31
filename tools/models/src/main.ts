/**
 * Makes the 3D models of the game with Three.js and writes them for Bevy.
 *
 * `npm run models -- [name…]`: all of them, or only the ones named.
 */
import { mkdir, writeFile } from 'node:fs/promises'
import { makeToy } from './file.ts'
import { MODELS } from './models.ts'

const FOLDER = new URL('../../../apps/client/assets/models/', import.meta.url)

const names = process.argv.slice(2)
await mkdir(FOLDER, { recursive: true })
for (const name of names.length ? names : Object.keys(MODELS)) {
  const model = MODELS[name]
  if (!model) throw new Error(`No model is called ${name}: ${Object.keys(MODELS).join(', ')}`)
  const { bytes, triangles } = await makeToy(name, model)
  await writeFile(new URL(`${name}.glb`, FOLDER), bytes)
  console.log(`${name}: ${triangles} triangles, ${(bytes.length / 1e3).toFixed(0)} kB`)
}
