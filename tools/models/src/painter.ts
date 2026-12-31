/** One of the threads that paint a skin together. */
import { availableParallelism } from 'node:os'
import { parentPort, Worker, workerData } from 'node:worker_threads'
import { join, paintShare, type Order, type Painted, type Sheets } from './bake.ts'
import { MODELS, type Model } from './models.ts'

/** Two processors are left to the rest of the computer, more when `THREADS` says so. */
const THREADS = Number(process.env.THREADS) || Math.max(1, availableParallelism() - 2)

export async function paintAll(order: Omit<Order, 'share' | 'shares'>): Promise<Sheets> {
  const shares = Array.from({ length: THREADS }, (_, share) =>
    new Promise<Painted>((resolve, reject) => {
      const worker = new Worker(new URL(import.meta.url), { workerData: { ...order, share, shares: THREADS } satisfies Order })
      worker.once('message', resolve)
      worker.once('error', reject)
    }))
  return join(await Promise.all(shares), order.size)
}

if (parentPort) {
  const order = workerData as Order
  const painted = paintShare((MODELS[order.model] as Model).sculpt(), order)
  parentPort.postMessage(painted, [painted.isDone, ...painted.sheets].map(({ buffer }) => buffer as ArrayBuffer))
}
