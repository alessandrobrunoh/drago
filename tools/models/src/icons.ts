/**
 * Paints the icons of the game with `icons.html` in a browser without a window, and writes
 * them in `art/icons`. From there `tools/atlas` puts them in the sheets.
 *
 * `npm run icons -- [text…]`: all of them, or only those whose name contains a text, as in
 * `Slash statuses/`. With `--large <folder>` they are written there instead, 512 pixels
 * large, to be looked at.
 */
import { spawn, type ChildProcess } from 'node:child_process'
import { mkdir, mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { createServer, type IncomingMessage } from 'node:http'
import { availableParallelism, tmpdir } from 'node:os'
import { extname, join, normalize } from 'node:path'
import { fileURLToPath } from 'node:url'
import { PNG } from 'pngjs'

const ROOT = fileURLToPath(new URL('../../../', import.meta.url))
const CHROME = process.env.CHROME ?? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
const KINDS: Record<string, string> = { '.html': 'text/html', '.js': 'text/javascript', '.glb': 'model/gltf-binary', '.png': 'image/png' }

const words = process.argv.slice(2)
const flag = words.indexOf('--large')
const large = flag < 0 ? undefined : words.splice(flag, 2)[1]
if (flag >= 0 && !large) throw new Error('--large needs a folder')
const folder = large ?? join(ROOT, 'art/icons')

async function body(request: IncomingMessage): Promise<Buffer> {
  const parts: Buffer[] = []
  for await (const part of request) parts.push(part as Buffer)
  return Buffer.concat(parts)
}

/** What each page has to paint: the names are known only by the pages, so they ask for the next. */
let names: string[] | undefined
let left = 0
let failed = 0
const pages: ChildProcess[] = []
const homes: string[] = []

const server = createServer(async (request, response) => {
  const url = new URL(request.url ?? '/', 'http://localhost')
  try {
    if (request.method === 'POST' && url.pathname === '/next') {
      const all = JSON.parse((await body(request)).toString()) as string[]
      if (!names) {
        names = all.filter((name) => !words.length || words.some((word) => name.includes(word)))
        left = names.length
        console.log(`${left} icons`)
        if (!left) await finish()
      }
      response.end(names.shift() ?? '')
      return
    }
    if (request.method === 'POST' && url.pathname === '/icon') {
      const [name, side] = [url.searchParams.get('name')!, Number(url.searchParams.get('side'))]
      const png = new PNG({ width: side, height: side })
      png.data = await body(request)
      const file = join(folder, `${name}.png`)
      await mkdir(join(file, '..'), { recursive: true })
      await writeFile(file, PNG.sync.write(png, { deflateLevel: 9 }))
      response.end()
      if (--left === 0) await finish()
      return
    }
    if (request.method === 'POST' && url.pathname === '/wrong') {
      console.error((await body(request)).toString())
      failed++
      response.end()
      if (url.searchParams.has('name') && --left === 0) await finish()
      return
    }
    const file = normalize(join(ROOT, decodeURIComponent(url.pathname)))
    if (!file.startsWith(ROOT)) throw new Error('outside')
    const bytes = await readFile(file)
    response.setHeader('Content-Type', KINDS[extname(file)] ?? 'application/octet-stream')
    response.end(bytes)
  } catch {
    response.statusCode = 404
    response.end()
  }
})

async function finish(): Promise<void> {
  for (const page of pages) page.kill()
  await new Promise((done) => setTimeout(done, 400))
  for (const home of homes) await rm(home, { recursive: true, force: true, maxRetries: 5 }).catch(() => {})
  server.closeAllConnections()
  server.close()
  if (failed) process.exitCode = 1
}

server.listen(0, '127.0.0.1', async () => {
  const address = server.address()
  if (!address || typeof address === 'string') throw new Error('no port')
  const count = words.length && !words.some((word) => word.endsWith('/')) ? 2 : Math.min(5, Math.max(1, Math.floor(availableParallelism() / 2)))
  for (let i = 0; i < count; i++) {
    const home = await mkdtemp(join(tmpdir(), 'drago-icons-'))
    homes.push(home)
    const page = spawn(CHROME, [
      '--headless=new', `--user-data-dir=${home}`, '--no-first-run', '--use-angle=metal', '--disable-background-timer-throttling', '--disable-renderer-backgrounding',
      `http://127.0.0.1:${address.port}/tools/models/icons.html${large ? '?side=512' : ''}`,
    ], { stdio: 'ignore' })
    page.on('error', (error) => { throw error })
    pages.push(page)
  }
})
