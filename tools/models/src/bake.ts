import { generateTangents } from 'mikktspace'
import { PNG } from 'pngjs'
import type { Skin } from './mesh.ts'
import { Field, gradient, type Look, type Piece, type Place } from './sculpture.ts'

/** The pictures of a skin, as PNG. */
export interface Sheets {
  /** One for each side. */
  color: Buffer[]
  normal: Buffer
  /** Shade, roughness and metal in red, green and blue. */
  surface: Buffer
  /** Not there when nothing glows. */
  glow?: Buffer
}

/** Metres around the skin in which the carved surface is searched. */
const SHELL = 0.007

/** The vertices one after the other, with the tangents that Bevy computes too. */
export function tangents(skin: Skin): { skin: Skin; tangent: Float32Array } {
  const count = skin.index.length
  const spread = (from: Float32Array, size: number) => {
    const to = new Float32Array(count * size)
    skin.index.forEach((v, i) => to.set(from.subarray(v * size, v * size + size), i * size))
    return to
  }
  const loose = generateTangents(spread(skin.position, 3), spread(skin.normal, 3), spread(skin.uv, 2))
  // Together again the corners that are the same in everything.
  const seen = new Map<string, number>()
  const from: number[] = []
  const tangent: number[] = []
  const index = skin.index.map((v, i) => {
    const t = loose.subarray(i * 4, i * 4 + 4)
    const key = `${v} ${Array.from(t, (x) => Math.round(x * 50)).join(' ')}`
    let to = seen.get(key)
    if (to === undefined) {
      to = from.length
      seen.set(key, to)
      from.push(v)
      tangent.push(t[0]!, t[1]!, t[2]!, t[3]!)
    }
    return to
  })
  const gather = (values: Float32Array, size: number) =>
    Float32Array.from({ length: from.length * size }, (_, i) => values[from[Math.floor(i / size)]! * size + (i % size)]!)
  return {
    skin: {
      position: gather(skin.position, 3),
      normal: gather(skin.normal, 3),
      uv: gather(skin.uv, 2),
      index,
      open: gather(skin.open, 1),
      piece: Uint16Array.from(from, (v) => skin.piece[v]!),
    },
    tangent: Float32Array.from(tangent),
  }
}

const clamp = (x: number) => Math.max(0, Math.min(1, x))
const step = (a: number, b: number, x: number) => {
  const t = clamp((x - a) / (b - a))
  return t * t * (3 - 2 * t)
}

/** What has to be painted, and which share of its triangles. */
export interface Order {
  model: string
  skin: Skin
  tangent: Float32Array
  size: number
  teams: number
  /** In place of [`SHELL`]. */
  shell?: number
  share: number
  shares: number
}

export interface Painted {
  /** A colour for each side, then normal, surface and glow. */
  sheets: Uint8Array[]
  /** 1 beside a triangle, 2 inside. */
  isDone: Uint8Array
}

/** Paints a share of the skin, looking at the carved surface under each pixel. */
export function paintShare(pieces: readonly Piece[], { skin, tangent, size, teams, share, shares, shell = SHELL }: Order): Painted {
  const paper = () => new Uint8Array(size * size * 4)
  const colors = Array.from({ length: teams }, paper)
  const [normals, surface, glow] = [paper(), paper(), paper()]
  const isDone = new Uint8Array(size * size)
  const fields = pieces.map(({ shapes }) => new Field(shapes))
  const [n, t, b, q] = [new Float64Array(3), new Float64Array(4), new Float64Array(3), new Float64Array(3)]
  const { position, normal, uv, index, open } = skin

  for (let i = share * 3; i < index.length; i += 3 * shares) {
    const v = [index[i]!, index[i + 1]!, index[i + 2]!] as const
    const [ax, ay, bx, by, cx, cy] = v.flatMap((at) => [uv[at * 2]! * size, uv[at * 2 + 1]! * size]) as [
      number, number, number, number, number, number,
    ]
    const area = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
    if (Math.abs(area) < 1e-6) continue
    const p = v.map((at) => position.subarray(at * 3, at * 3 + 3))
    const middle = [0, 1, 2].map((a) => (p[0]![a]! + p[1]![a]! + p[2]![a]!) / 3) as [number, number, number]
    const wide = Math.max(...p.map((at) => Math.hypot(at[0]! - middle[0], at[1]! - middle[1], at[2]! - middle[2])))
    const field = fields[skin.piece[v[0]]!]!.near(...middle, wide + 0.03)
    const carved = (x: number, y: number, z: number) => field.carved(x, y, z)

    for (let py = Math.max(0, Math.floor(Math.min(ay, by, cy) - 1)); py <= Math.min(size - 1, Math.ceil(Math.max(ay, by, cy) + 1)); py++) {
      for (let px = Math.max(0, Math.floor(Math.min(ax, bx, cx) - 1)); px <= Math.min(size - 1, Math.ceil(Math.max(ax, bx, cx) + 1)); px++) {
        const [x, y] = [px + 0.5, py + 0.5]
        let u = ((bx - x) * (cy - y) - (cx - x) * (by - y)) / area
        let w = ((cx - x) * (ay - y) - (ax - x) * (cy - y)) / area
        let s = 1 - u - w
        const at = px + py * size
        if (Math.min(u, w, s) < -1e-4) {
          // Half a pixel out of the border is painted, if nobody else does.
          const out = Math.min(u, w, s) * Math.abs(area)
          const longest = Math.max(Math.hypot(bx - ax, by - ay), Math.hypot(cx - bx, cy - by), Math.hypot(ax - cx, ay - cy))
          if (isDone[at] || out < -1.2 * longest) continue
          u = clamp(u)
          w = clamp(w)
          s = clamp(s)
          const sum = u + w + s
          u /= sum
          w /= sum
          s /= sum
        } else if (isDone[at] === 2) continue
        else isDone[at] = 2
        isDone[at] ||= 1

        const blend = (from: Float32Array, stride: number, a: number) =>
          from[v[0] * stride + a]! * u + from[v[1] * stride + a]! * w + from[v[2] * stride + a]! * s
        for (let a = 0; a < 3; a++) {
          n[a] = blend(normal, 3, a)
          t[a] = blend(tangent, 4, a)
        }
        const turn = tangent[v[0] * 4 + 3]!
        const long = Math.hypot(n[0]!, n[1]!, n[2]!) || 1
        const [nx, ny, nz] = [n[0]! / long, n[1]! / long, n[2]! / long]
        const start = [0, 1, 2].map((a) => p[0]![a]! * u + p[1]![a]! * w + p[2]![a]! * s) as [number, number, number]

        // From outside towards the skin, down to the carved surface.
        let down = -shell
        for (let turns = 0; turns < 7; turns++) {
          const d = carved(start[0] - nx * down, start[1] - ny * down, start[2] - nz * down)
          if (Math.abs(d) < 0.0001 || down > shell) break
          down += d * 0.85
        }
        // The middle of a large triangle can be deeper than the shell: still inside, it would be painted as hidden.
        down = Math.max(-Math.max(shell, wide * 0.4), Math.min(shell, down))
        const [sx, sy, sz] = [start[0] - nx * down, start[1] - ny * down, start[2] - nz * down]
        carved(sx, sy, sz)
        const shape = field.nearest
        gradient(carved, sx, sy, sz, 0.0006, q)
        if (q[0]! * nx + q[1]! * ny + q[2]! * nz < 0.05) q.set([nx, ny, nz])

        // How the surface bends around the point: on a plane it is zero.
        const e = 0.0085
        const [hx, hy, hz] = [sx, sy, sz]
        const bends = (carved(hx + e, hy - e, hz - e) + carved(hx - e, hy - e, hz + e) +
          carved(hx - e, hy + e, hz - e) + carved(hx + e, hy + e, hz + e)) / (4 * e)
        let shut = 0
        for (const far of [0.004, 0.01, 0.022]) {
          shut += clamp(1 - carved(sx + nx * far, sy + ny * far, sz + nz * far) / far) / 3
        }

        const m = shape.toFrame
        const place: Place = {
          x: m[0]! * sx + m[4]! * sy + m[8]! * sz + m[12]!,
          y: m[1]! * sx + m[5]! * sy + m[9]! * sz + m[13]!,
          z: m[2]! * sx + m[6]! * sy + m[10]! * sz + m[14]!,
          edge: step(0.06, 0.42, bends),
          hidden: Math.max(step(0.05, 0.5, -bends), shut * 0.9),
          up: q[1]!,
          tall: sy,
          team: 0,
        }
        const sky = clamp(blend(open, 1, 0) * 1.15) * (1 - 0.55 * shut)
        let look: Look | undefined
        colors.forEach((sheet, team) => {
          place.team = team
          look = shape.material.paint(place)
          // A little of the shade is painted too: from afar it draws the shapes.
          const shade = 0.78 + 0.22 * sky
          write(sheet, at, look.color[0] * shade, look.color[1] * shade, look.color[2] * shade)
        })
        const { rough, metal, glow: light } = look!

        // Into the frame that Bevy builds from the same normal and tangent.
        b[0] = (ny * t[2]! - nz * t[1]!) * turn
        b[1] = (nz * t[0]! - nx * t[2]!) * turn
        b[2] = (nx * t[1]! - ny * t[0]!) * turn
        const [i0, j0, k0] = [
          q[0]! * t[0]! + q[1]! * t[1]! + q[2]! * t[2]!,
          q[0]! * b[0]! + q[1]! * b[1]! + q[2]! * b[2]!,
          q[0]! * nx + q[1]! * ny + q[2]! * nz,
        ]
        const size3 = Math.hypot(i0, j0, k0) || 1
        write(normals, at, (i0 / size3) * 0.5 + 0.5, (j0 / size3) * 0.5 + 0.5, (k0 / size3) * 0.5 + 0.5)
        write(surface, at, sky, clamp(rough), clamp(metal))
        write(glow, at, ...(light ?? ([0, 0, 0] as const)))
      }
    }
  }

  return { sheets: [...colors, normals, surface, glow], isDone }
}

/** Puts the shares together, and makes the pictures. */
export function join(shares: readonly Painted[], size: number): Sheets {
  const [first, ...others] = shares as [Painted, ...Painted[]]
  for (const { sheets, isDone } of others) {
    for (let at = 0; at < isDone.length; at++) {
      if (isDone[at]! <= first.isDone[at]!) continue
      first.isDone[at] = isDone[at]!
      sheets.forEach((sheet, i) => {
        for (let a = at * 4; a < at * 4 + 4; a++) first.sheets[i]![a] = sheet[a]!
      })
    }
  }
  const pack = (sheet: Uint8Array) => {
    bleed(sheet, first.isDone, size)
    const png = new PNG({ width: size, height: size })
    png.data = Buffer.from(sheet.buffer)
    return PNG.sync.write(png, { colorType: 2, deflateLevel: 9 })
  }
  const light = first.sheets.pop()!
  const [surface, normal] = [first.sheets.pop()!, first.sheets.pop()!].map(pack) as [Buffer, Buffer]
  // The fourth channel is always full: it is no light.
  const isLit = light.some((value, i) => i % 4 !== 3 && value > 0)
  return { color: first.sheets.map(pack), normal, surface, ...(isLit && { glow: pack(light) }) }
}

function write(sheet: Uint8Array, at: number, r: number, g: number, b: number): void {
  sheet[at * 4] = Math.round(clamp(r) * 255)
  sheet[at * 4 + 1] = Math.round(clamp(g) * 255)
  sheet[at * 4 + 2] = Math.round(clamp(b) * 255)
  sheet[at * 4 + 3] = 255
}

/**
 * Gives to each empty pixel the colour of the nearest painted one: from afar, and
 * where the skin with few triangles cuts a border, what is empty would show black.
 */
export function bleed(data: Uint8Array, isDone: Uint8Array, size: number): void {
  const done = Uint8Array.from(isDone)
  const line = new Uint32Array(size * size)
  let end = 0
  for (let at = 0; at < done.length; at++) if (done[at]) line[end++] = at
  for (let next = 0; next < end; next++) {
    const at = line[next]!
    const x = at % size
    for (const to of [x > 0 ? at - 1 : -1, x < size - 1 ? at + 1 : -1, at - size, at + size]) {
      if (to < 0 || to >= done.length || done[to]) continue
      data.copyWithin(to * 4, at * 4, at * 4 + 4)
      done[to] = 1
      line[end++] = to
    }
  }
  for (let at = 0; at < done.length; at++) data[at * 4 + 3] = 255
}
