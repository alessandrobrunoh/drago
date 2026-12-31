/**
 * Makes the 3D models of the game with Three.js and writes them for Bevy.
 *
 * `npm run models -- [name…] [--draft]`: all of them, or only the ones named.
 * `--draft` makes a rougher mesh and smaller pictures, to look at a change
 * sooner, and `--sketch` even smaller ones. `--moves` keeps the files that are
 * there, and only makes again their movements, their leaves and the skin with
 * few triangles.
 */
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { tangents } from './bake.ts'
import { makeFile, makeLeaves, makeToy, remakeMoves } from './file.ts'
import { makeSkin } from './mesh.ts'
import { MODELS } from './models.ts'
import { paintAll } from './painter.ts'

const FOLDER = new URL('../../../apps/client/assets/models/', import.meta.url)

const words = process.argv.slice(2)
const smaller = words.includes('--sketch') ? 4 : words.includes('--draft') ? 2 : 1
const names = words.filter((word) => !word.startsWith('--'))
await mkdir(FOLDER, { recursive: true })
for (const name of names.length ? names : Object.keys(MODELS)) {
  const model = MODELS[name]
  if (!model) throw new Error(`No model is called ${name}: ${Object.keys(MODELS).join(', ')}`)
  const target = new URL(`${name}.glb`, FOLDER)
  const start = performance.now()
  const spent = () => `${((performance.now() - start) / 1000).toFixed(1)} s`
  if ('toy' in model) {
    const { bytes, triangles } = await makeToy(name, model)
    await writeFile(target, bytes)
    console.log(`${name}: ${triangles} triangles, ${(bytes.length / 1e3).toFixed(0)} kB (${spent()})`)
    continue
  }
  const size = model.size / smaller
  const pieces = model.sculpt()
  if (!pieces.length) {
    const bytes = await makeLeaves(name, model)
    await writeFile(target, bytes)
    console.log(`${name}: only leaves, ${(bytes.length / 1e3).toFixed(0)} kB`)
    continue
  }
  if (words.includes('--moves')) {
    console.log(name)
    await writeFile(target, await remakeMoves(await readFile(target), name, model))
    continue
  }
  const { skin, tangent } = tangents(await makeSkin(pieces, model.triangles, size, model.isGrounded, smaller > 1 ? 1.6 : 1))
  console.log(`${name}: ${skin.index.length / 3} triangles, ${skin.position.length / 3} vertices (${spent()})`)
  const sheets = await paintAll({ model: name, skin, tangent, size, teams: model.teams, shell: model.shell })
  console.log(`  painted (${spent()})`)
  const bytes = await makeFile(name, pieces, skin, tangent, sheets, model)
  await writeFile(target, bytes)
  // The file wears blue: red is another picture on the same model.
  if (sheets.color[1]) await writeFile(new URL(`${name}-red.png`, FOLDER), sheets.color[1])
  console.log(`  ${(bytes.length / 1e6).toFixed(1)} MB (${spent()})`)
}
