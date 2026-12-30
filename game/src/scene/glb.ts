/** Offsets of the binary glTF: header of 12 bytes, then a JSON chunk, then the data. */
const TOTAL = 8
const JSON_LENGTH = 12
const JSON_START = 20
const SPACE = 0x20

/**
 * The same model with only these animations. Every character of the pack repeats
 * all 76, and reading them takes much longer than reading the character.
 */
export function keepClips(glb: ArrayBuffer, wanted: ReadonlySet<string>): ArrayBuffer {
  const length = new DataView(glb).getUint32(JSON_LENGTH, true)
  const json = JSON.parse(new TextDecoder().decode(new Uint8Array(glb, JSON_START, length))) as {
    animations?: { name: string }[]
  }
  const kept = (json.animations ?? []).filter(({ name }) => wanted.has(name))
  if (kept.length) json.animations = kept
  else delete json.animations

  const text = new TextEncoder().encode(JSON.stringify(json))
  const padded = Math.ceil(text.length / 4) * 4
  const data = new Uint8Array(glb, JSON_START + length)
  const out = new Uint8Array(JSON_START + padded + data.length)
  out.set(new Uint8Array(glb, 0, JSON_START))
  out.fill(SPACE, JSON_START, JSON_START + padded)
  out.set(text, JSON_START)
  out.set(data, JSON_START + padded)
  const header = new DataView(out.buffer)
  header.setUint32(TOTAL, out.length, true)
  header.setUint32(JSON_LENGTH, padded, true)
  return out.buffer
}
