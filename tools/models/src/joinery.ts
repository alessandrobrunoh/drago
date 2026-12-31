import { Group } from 'three'
import { gathered, slim, type Model } from './sculpted.ts'
import type { Built } from './toy.ts'

/** From the pieces of `../sculptures/joiner.js` to a model: some lose triangles, others keep all of them. */
export function built(make: () => Group, triangles: number): () => Model {
  return () => ({
    build() {
      const [whole, rest] = [new Group(), new Group()]
      for (const part of [...make().children]) (part.userData.isKept ? whole : rest).add(part)
      const [kept, all] = [whole, rest].map((group) => compact(gathered(group))) as [Built, Built]
      const room = Math.max(0, triangles - kept.index.length / 3)
      return join(kept, all.index.length / 3 > room ? slim(all, room) : all)
    },
  })
}

/** Without the points that no triangle has. */
function compact({ position, normal, color, index }: Built): Built {
  const place = new Map<number, number>()
  for (const corner of index) if (!place.has(corner)) place.set(corner, place.size)
  const old = [...place.keys()]
  const pick = (from: Float32Array, size: number) => Float32Array.from(old.flatMap((i) => Array.from(from.subarray(i * size, (i + 1) * size))))
  return { position: pick(position, 3), normal: pick(normal, 3), color: pick(color, 4), index: index.map((corner) => place.get(corner)!) }
}

function join(a: Built, b: Built): Built {
  const first = a.position.length / 3
  const both = (x: Float32Array, y: Float32Array) => Float32Array.from([...x, ...y])
  return {
    position: both(a.position, b.position), normal: both(a.normal, b.normal), color: both(a.color, b.color),
    index: [...a.index, ...b.index.map((corner) => first + corner)],
  }
}
