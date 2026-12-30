import { Color, Float32BufferAttribute, Mesh, MeshLambertMaterial, PlaneGeometry, Vector3 } from 'three'
import type { BattleInfo } from '../protocol'
import { noise, ramp } from './noise'

/** Tiles of land beyond the field, up to where the fog hides everything. */
export const BEYOND = 36
const CELL = 0.8

// Dull on purpose: the coloured warnings of the spells must stand out.
const GRASS = new Color(0x66733f)
const DRY = new Color(0x7d7b48)
const PATH = new Color(0x9b8259)
const EARTH = new Color(0x84694a)
const ASH = new Color(0x4b4644)
const BURNT = new Color(0x2f2b2b)

/**
 * The field seen along its own axes: `along` from the blue side to the red one,
 * `across` down the screen, both from the middle.
 */
export class Terrain {
  constructor(readonly info: BattleInfo) {}

  /** The point of the scene, on the ground. */
  at(along: number, across: number, out: Vector3): Vector3 {
    const [x, y] = this.info.center
    return out.set(x + (along + across) * Math.SQRT1_2, this.height(along, across), y + (across - along) * Math.SQRT1_2)
  }

  /** Tiles outside the field, 0 inside. */
  outside(along: number, across: number): number {
    return Math.max(0, Math.abs(along) - this.info.depth, Math.abs(across) - this.info.width)
  }

  /** How burnt the land is, from 0 to 1: the dragon lives beyond the far edge. */
  ash(along: number, across: number): number {
    const edge = -this.info.width - 1 + 7 * (noise(along * 0.13 + 40, across * 0.13) - 0.5)
    return ramp(edge + 1, edge - 7, across)
  }

  /** Flat where one fights, low hills around. */
  height(along: number, across: number): number {
    const rise = ramp(3, 20, this.outside(along, across))
    // Lower towards the camera, or the hills would hide the field.
    const side = across > 0 ? 0.6 : 1.4
    return rise * side * (0.5 + 2.4 * noise(along * 0.11, across * 0.11 + 9))
  }

  tint(along: number, across: number, out: Color): Color {
    const spots = noise(along * 0.35, across * 0.35)
    const wide = noise(along * 0.08 + 70, across * 0.08)
    out.copy(GRASS).lerp(DRY, 0.75 * ramp(0.35, 0.8, wide) + 0.2 * spots)

    // Three paths, where the squads walk, and the worn earth where they meet.
    const wind = 1.6 * Math.sin(along * 0.17) + 1.2 * (noise(along * 0.3, 5) - 0.5)
    const main = ramp(2.1, 0.9, Math.abs(across - wind))
    const lane = ramp(1.5, 0.5, Math.abs(Math.abs(across - wind * 0.5) - 9.3))
    out.lerp(PATH, Math.max(main * 0.75, lane * 0.45) * (0.7 + 0.3 * spots))
    const middle = Math.hypot(along / 8.5, across / 12.5) + 0.45 * (spots - 0.5)
    out.lerp(EARTH, 0.85 * ramp(1.1, 0.6, middle))

    const ash = this.ash(along, across)
    out.lerp(ASH, ash).lerp(BURNT, ash * ramp(0.4, 0.75, spots) * 0.8)
    return out.multiplyScalar(0.93 + 0.14 * noise(along * 1.1, across * 1.1))
  }
}

export function createGround(terrain: Terrain): Mesh {
  const { depth, width } = terrain.info
  const long = 2 * (depth + BEYOND)
  const wide = 2 * (width + BEYOND)
  const geometry = new PlaneGeometry(long, wide, Math.round(long / CELL), Math.round(wide / CELL))
  const position = geometry.getAttribute('position')
  const colors = new Float32Array(position.count * 3)
  const point = new Vector3()
  const color = new Color()
  for (let i = 0; i < position.count; i++) {
    const along = position.getX(i)
    // Opposite, so that the faces look up.
    const across = -position.getY(i)
    terrain.at(along, across, point)
    position.setXYZ(i, point.x, point.y, point.z)
    terrain.tint(along, across, color).toArray(colors, i * 3)
  }
  geometry.setAttribute('color', new Float32BufferAttribute(colors, 3))
  geometry.computeVertexNormals()
  const ground = new Mesh(geometry, new MeshLambertMaterial({ vertexColors: true }))
  ground.receiveShadow = true
  return ground
}
