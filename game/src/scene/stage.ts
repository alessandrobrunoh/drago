import {
  Color,
  Fog,
  HemisphereLight,
  Matrix4,
  NeutralToneMapping,
  PCFShadowMap,
  Plane,
  Raycaster,
  Scene,
  Vector2,
  Vector3,
  WebGLRenderer,
  type Group,
  type Material,
  type Mesh,
} from 'three'
import type { Stage } from '../contracts'
import type { BattleInfo, Point } from '../protocol'
import { CameraMan } from './camera'
import { Governor } from './governor'
import { createGround, Terrain } from './ground'
import { clearScenery, createScenery } from './scenery'
import { aimSun, createSun } from './sun'
import { view } from './view'

/** The dust in the light of the late afternoon. */
const HAZE = 0xc7a583
/** Tiles beyond the point looked at where the haze begins, and where it is all. */
const CLEAR = 16
const THICK = 75
const SHARPEST = 2

export function createStage(canvas: HTMLCanvasElement): Stage {
  const renderer = new WebGLRenderer({ canvas, antialias: true, powerPreference: 'high-performance' })
  renderer.toneMapping = NeutralToneMapping
  renderer.shadowMap.enabled = true
  renderer.shadowMap.type = PCFShadowMap

  const scene = new Scene()
  const fog = new Fog(HAZE, CLEAR, THICK)
  scene.fog = fog
  scene.background = new Color(HAZE)
  const sun = createSun()
  scene.add(sun, sun.target, new HemisphereLight(0xcfd8ea, 0x6b5a48, 1.5))

  const man = new CameraMan()
  const { camera } = man
  const governor = new Governor(Math.min(devicePixelRatio, SHARPEST))
  renderer.setPixelRatio(governor.ratio)
  // `?ombre=leggere` asks for the round shadows from the start.
  const setLightShadows = () => {
    sun.castShadow = false
    view.hasBlobs = true
  }
  if (new URLSearchParams(location.search).get('ombre') === 'leggere') setLightShadows()

  const size = { left: 0, top: 0, width: 1, height: 1 }
  const resize = () => {
    const box = canvas.getBoundingClientRect()
    size.left = box.left
    size.top = box.top
    size.width = Math.max(1, box.width)
    size.height = Math.max(1, box.height)
    renderer.setSize(size.width, size.height, false)
    camera.aspect = size.width / size.height
    camera.updateProjectionMatrix()
  }
  new ResizeObserver(resize).observe(canvas)
  resize()

  let field: { ground: Mesh; scenery: Group } | null = null
  const clearField = () => {
    if (!field) return
    const { ground, scenery } = field
    scene.remove(ground, scenery)
    ground.geometry.dispose()
    ;(ground.material as Material).dispose()
    clearScenery(scenery)
    field = null
  }

  const caster = new Raycaster()
  const pointer = new Vector2()
  const floor = new Plane(new Vector3(0, 1, 0), 0)
  const hit = new Vector3()
  const seen = new Vector3()
  const lens = new Matrix4()
  const stats = { drawCalls: 0, triangles: 0 }
  let before = 0

  return {
    scene,
    camera,
    stats,

    setField(info: BattleInfo) {
      clearField()
      const terrain = new Terrain(info)
      field = { ground: createGround(terrain), scenery: createScenery(terrain) }
      scene.add(field.ground, field.scenery)
      aimSun(sun, terrain)
      man.cut()
      before = 0
    },

    follow(x, y, delta) {
      man.follow(x, y, delta)
      fog.near = man.distance + CLEAR
      fog.far = man.distance + THICK
      view.frustum.setFromProjectionMatrix(lens.multiplyMatrices(camera.projectionMatrix, camera.matrixWorldInverse))
    },
    zoom: (steps) => man.zoom(steps),
    shake: (strength) => man.shake(strength),

    groundAt(clientX, clientY): Point | null {
      pointer.set(((clientX - size.left) / size.width) * 2 - 1, 1 - ((clientY - size.top) / size.height) * 2)
      caster.setFromCamera(pointer, camera)
      return caster.ray.intersectPlane(floor, hit) ? [hit.x, hit.z] : null
    },

    toScreen(point) {
      seen.copy(point).applyMatrix4(camera.matrixWorldInverse)
      // The camera looks along its own -z.
      if (seen.z > -camera.near) return null
      seen.applyMatrix4(camera.projectionMatrix)
      return {
        x: size.left + (seen.x * 0.5 + 0.5) * size.width,
        y: size.top + (0.5 - seen.y * 0.5) * size.height,
      }
    },

    render() {
      const now = performance.now()
      if (before && governor.sample((now - before) / 1000)) renderer.setPixelRatio(governor.ratio)
      if (governor.isExhausted && !view.hasBlobs) setLightShadows()
      before = now
      renderer.render(scene, camera)
      stats.drawCalls = renderer.info.render.calls
      stats.triangles = renderer.info.render.triangles
    },
  }
}
