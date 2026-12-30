import { DirectionalLight, Vector3 } from 'three'
import type { BattleInfo } from '../protocol'
import type { Terrain } from './ground'

/** Towards the sun: low on the left, and a little on the side of the camera. */
const SUNWARD = new Vector3(-0.32, 0.72, 0.81).normalize()
const MAP = 2048
/** Tiles around the field that still have shadows, and the tallest thing there. */
const MARGIN = 3
const TALLEST = 4
/** Tiles from the middle of the field to the light. */
const AWAY = 70

export function createSun(): DirectionalLight {
  const sun = new DirectionalLight(0xffcf9a, 2.7)
  sun.castShadow = true
  sun.shadow.mapSize.set(MAP, MAP)
  sun.shadow.bias = -0.0005
  sun.shadow.normalBias = 0.035
  return sun
}

/** Fits the shadow map to the field, which is turned by 45 degrees. */
export function aimSun(sun: DirectionalLight, terrain: Terrain): void {
  const { center, depth, width }: BattleInfo = terrain.info
  const middle = new Vector3(center[0], 0, center[1])
  sun.target.position.copy(middle)
  sun.position.copy(middle).addScaledVector(SUNWARD, AWAY)
  sun.updateMatrixWorld()
  sun.target.updateMatrixWorld()

  // The axes of the camera of the light, as `lookAt` makes them.
  const right = new Vector3(0, 1, 0).cross(SUNWARD).normalize()
  const up = SUNWARD.clone().cross(right)
  const { camera } = sun.shadow
  camera.left = camera.bottom = Infinity
  camera.right = camera.top = -Infinity
  const corner = new Vector3()
  for (const along of [-1, 1]) {
    for (const across of [-1, 1]) {
      for (const height of [0, TALLEST]) {
        terrain.at(along * (depth + MARGIN), across * (width + MARGIN), corner).sub(middle)
        corner.y = height
        camera.left = Math.min(camera.left, corner.dot(right))
        camera.right = Math.max(camera.right, corner.dot(right))
        camera.bottom = Math.min(camera.bottom, corner.dot(up))
        camera.top = Math.max(camera.top, corner.dot(up))
      }
    }
  }
  camera.near = 1
  camera.far = AWAY * 2
  camera.updateProjectionMatrix()
}
