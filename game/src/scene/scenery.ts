/** Trees, rocks, banners and all that stands around the field. */

import {
  BufferGeometry,
  Color,
  Euler,
  Float32BufferAttribute,
  Group,
  InstancedMesh,
  Matrix4,
  MeshBasicMaterial,
  Quaternion,
  Vector3,
  type Material,
} from 'three'
import type { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'
import { SIDE_COLORS } from '../contracts'
import type { Terrain } from './ground'
import { MATERIALS } from './materials'
import { createRandom } from './noise'
import { firstMesh, paletteOf } from './paint'
import { Shape } from './shape'

const FOLDER = `${import.meta.env.BASE_URL}models/hexagon/`
const FILES = [
  'tree_single_A', 'tree_single_B', 'rock_single_A', 'rock_single_C', 'rock_single_E',
  'mountain_A', 'mountain_B', 'flag_blue', 'flag_red', 'tent',
] as const
type Prop = (typeof FILES)[number]

/**
 * Filled by `loadModels`. The stage is made before the models and nobody passes
 * them to it, so it finds them here when it builds a field.
 */
const props = new Map<Prop, BufferGeometry>()

export async function loadScenery(loader: GLTFLoader): Promise<void> {
  await Promise.all(FILES.map(async (name) => {
    const mesh = firstMesh((await loader.loadAsync(`${FOLDER}${name}.gltf`)).scene)
    const paint = { palette: paletteOf(mesh), base: { color: 0xffffff } }
    props.set(name, new Shape().rigid(mesh.geometry, new Matrix4(), paint).build(false))
  }))
}

/** Turns that show the cloth of the banners to the camera, blowing to the right. */
const TO_CAMERA = -Math.PI / 4

interface Planting {
  along: number
  across: number
  scale: number
  yaw: number
  tint: Color
}

export function createScenery(terrain: Terrain): Group {
  const group = new Group()
  const { depth, width, center } = terrain.info
  const random = createRandom(Math.round(center[0] * 31 + center[1] * 17) + 7)
  const between = (from: number, to: number) => from + (to - from) * random()
  const charred = new Color(0x3a3433)

  /** Random places that `accepts` likes, each with a size of its own. */
  const scatter = (count: number, reach: number, small: number, large: number, accepts: (along: number, across: number) => boolean) => {
    const found: Planting[] = []
    for (let tries = 0; found.length < count && tries < count * 40; tries++) {
      const along = between(-depth - reach, depth + reach)
      const across = between(-width - reach, width + reach)
      if (!accepts(along, across)) continue
      const tint = new Color().setScalar(between(0.85, 1.08)).lerp(charred, terrain.ash(along, across) * 0.92)
      found.push({ along, across, scale: between(small, large), yaw: between(0, Math.PI * 2), tint })
    }
    return found
  }
  const plant = (geometry: BufferGeometry | undefined, material: Material, places: Planting[], hasShadow: boolean) => {
    if (!geometry || !places.length) return
    const mesh = new InstancedMesh(geometry, material, places.length)
    const [point, turn, size, matrix] = [new Vector3(), new Quaternion(), new Vector3(), new Matrix4()]
    places.forEach(({ along, across, scale, yaw, tint }, i) => {
      terrain.at(along, across, point)
      turn.setFromEuler(new Euler(0, yaw, 0))
      mesh.setMatrixAt(i, matrix.compose(point, turn, size.setScalar(scale)))
      mesh.setColorAt(i, tint)
    })
    mesh.castShadow = hasShadow
    mesh.receiveShadow = hasShadow
    mesh.matrixAutoUpdate = false
    group.add(mesh)
  }
  const stand = (name: Prop, places: Planting[], hasShadow = true) =>
    plant(props.get(name), MATERIALS.scenery, places, hasShadow)

  // Farther from the near edge, or the crowns would cover who fights there.
  const isWood = (along: number, across: number) =>
    terrain.outside(along, across) > (across > width ? 5 : 2.5) && random() > terrain.ash(along, across) * 0.75
  stand('tree_single_A', scatter(130, 26, 2.6, 4, isWood))
  stand('tree_single_B', scatter(110, 26, 2.4, 3.6, isWood))
  const isOut = (along: number, across: number) => terrain.outside(along, across) > 1.2
  stand('rock_single_C', scatter(45, 22, 2, 5, isOut))
  stand('rock_single_E', scatter(45, 22, 2, 5, isOut))
  // Low enough to walk over: the rules know no obstacles in the field.
  const isIn = (along: number, across: number) => terrain.outside(along, across) === 0
  stand('rock_single_A', scatter(70, 0, 0.6, 1.3, isIn), false)
  plant(tuft(), MATERIALS.scenery, scatter(520, 14, 0.7, 1.3, (along, across) =>
    terrain.ash(along, across) < 0.4 && Math.hypot(along / 9, across / 13) > 1), false)

  // The mountain of the dragon, behind the ash.
  const dark = new Color(0x4a4140)
  const peak = (along: number, back: number, scale: number): Planting =>
    ({ along, across: -width - back, scale, yaw: between(0, Math.PI * 2), tint: dark })
  stand('mountain_A', [peak(-30, 25, 7), peak(-9, 27, 8), peak(15, 24, 6.5), peak(38, 27, 8)], false)
  stand('mountain_B', [peak(-44, 29, 7), peak(-19, 31, 8), peak(3, 30, 9), peak(27, 30, 8)], false)
  const embers = new MeshBasicMaterial({ color: 0xff6a2a })
  plant(crack(), embers, scatter(55, 18, 0.7, 1.9, (along, across) =>
    terrain.outside(along, across) > 2.5 && terrain.ash(along, across) > 0.8)
    .map((place) => ({ ...place, tint: new Color().setScalar(between(0.45, 1)) })), false)

  for (const side of [0, 1] as const) {
    const end = (side === 0 ? -1 : 1) * depth
    const camp = (away: number, across: number, scale: number, yaw: number, tint: Color): Planting =>
      ({ along: end + Math.sign(end) * away, across, scale, yaw, tint })
    const white = new Color(0xffffff)
    const cloth = new Color(SIDE_COLORS[side]).lerp(white, 0.35)
    stand(side === 0 ? 'flag_blue' : 'flag_red', [-18, -12, -6, 0, 6, 12, 18].map((across) => camp(1.2, across, 9, TO_CAMERA, white)))
    stand('tent', [-13, -3, 8, 16].map((across) => camp(6 + 2 * random(), across, 5.5, random() * 6, cloth)))
  }
  return group
}

/** Frees a field. The shapes of the pack stay for the next one. */
export function clearScenery(group: Group): void {
  const kept = new Set(props.values())
  for (const mesh of group.children as InstancedMesh[]) {
    if (!kept.has(mesh.geometry)) mesh.geometry.dispose()
    if (mesh.material !== MATERIALS.scenery) (mesh.material as Material).dispose()
    mesh.dispose()
  }
}

/** Three blades of grass. */
function tuft(): BufferGeometry {
  const positions: number[] = []
  for (const [turn, lean] of [[0, 0.1], [2.1, 0.14], [4.2, 0.08]] as const) {
    const [x, z] = [Math.cos(turn), Math.sin(turn)]
    positions.push(-z * 0.035, 0, x * 0.035, z * 0.035, 0, -x * 0.035, x * lean, 0.24, z * lean)
  }
  const count = positions.length / 3
  const geometry = new BufferGeometry()
  geometry.setAttribute('position', new Float32BufferAttribute(positions, 3))
  // They take the light of the ground, or they would flicker while they turn.
  geometry.setAttribute('normal', new Float32BufferAttribute(Array.from({ length: count }, () => [0, 1, 0]).flat(), 3))
  const color = new Color(0x74803f)
  geometry.setAttribute('color', new Float32BufferAttribute(Array.from({ length: count }, () => color.toArray()).flat(), 3))
  geometry.setAttribute('glow', new Float32BufferAttribute(new Float32Array(count), 1))
  return geometry
}

/** A thin crooked split in the ground, with fire below. */
function crack(): BufferGeometry {
  const line = [[-1, 0.1, 0], [-0.45, -0.12, 0.05], [0.1, 0.1, 0.07], [0.5, -0.05, 0.04], [1, 0.12, 0]] as const
  const positions = line.flatMap(([x, z, half]) => [x, 0.06, z - half, x, 0.06, z + half])
  const index: number[] = []
  for (let i = 0; i < line.length - 1; i++) {
    const at = i * 2
    index.push(at, at + 1, at + 2, at + 2, at + 1, at + 3)
  }
  const geometry = new BufferGeometry()
  geometry.setAttribute('position', new Float32BufferAttribute(positions, 3))
  geometry.setIndex(index)
  return geometry
}
