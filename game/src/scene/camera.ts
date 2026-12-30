import { MathUtils, PerspectiveCamera, Vector3 } from 'three'
import { view } from './view'

const FIELD_OF_VIEW = 30
const PITCH = MathUtils.degToRad(50)
/** Tiles from the camera to the point it looks at. */
const NEAREST = 13
const FARTHEST = 38
const START = 25
/** Share of the distance added by a step of the wheel. */
const ZOOM = 0.1
/** How quickly it reaches the hero and the new distance. */
const FOLLOWING = 9
const ZOOMING = 10
/** Seconds in which the strongest shake ends, and tiles it moves at most. */
const SHAKE_TIME = 0.35
const SHAKE_REACH = 0.25

/** From the point it looks at to the camera: blue is on the left. */
const BACK = new Vector3(
  Math.cos(PITCH) * Math.SQRT1_2,
  Math.sin(PITCH),
  Math.cos(PITCH) * Math.SQRT1_2,
)

/** The camera: always turned the same way, it only slides and comes closer. */
export class CameraMan {
  readonly camera = new PerspectiveCamera(FIELD_OF_VIEW, 1, 2, 160)
  distance = START
  private wanted = START
  private trauma = 0
  private time = 0
  private isPlaced = false
  private readonly right = new Vector3()
  private readonly up = new Vector3()

  constructor() {
    this.camera.position.copy(BACK)
    this.camera.lookAt(0, 0, 0)
    this.camera.matrix.compose(this.camera.position, this.camera.quaternion, this.camera.scale)
    this.camera.matrix.extractBasis(this.right, this.up, new Vector3())
  }

  /** The next point is reached at once: it belongs to another battle. */
  cut(): void {
    this.isPlaced = false
    this.trauma = 0
  }

  zoom(steps: number): void {
    this.wanted = MathUtils.clamp(this.wanted * (1 + ZOOM) ** steps, NEAREST, FARTHEST)
  }

  shake(strength: number): void {
    this.trauma = Math.max(this.trauma, Math.min(1, strength))
  }

  follow(x: number, y: number, delta: number): void {
    const share = this.isPlaced ? 1 - Math.exp(-FOLLOWING * delta) : 1
    this.isPlaced = true
    view.x += (x - view.x) * share
    view.z += (y - view.z) * share
    this.distance += (this.wanted - this.distance) * (1 - Math.exp(-ZOOMING * delta))

    const { position } = this.camera
    position.copy(BACK).multiplyScalar(this.distance)
    position.x += view.x
    position.z += view.z
    this.tremble(position, delta)
    this.camera.updateMatrixWorld()
  }

  /** Along the screen only: towards the ground it would look like a zoom. */
  private tremble(position: Vector3, delta: number): void {
    if (this.trauma <= 0) return
    this.time += delta
    // The square makes the end soft. Two waves on each side never repeat.
    const reach = SHAKE_REACH * Math.SQRT1_2 * this.trauma * this.trauma
    const t = this.time
    position.addScaledVector(this.right, reach * 0.5 * (Math.sin(t * 71) + Math.sin(t * 43 + 1)))
    position.addScaledVector(this.up, reach * 0.5 * (Math.sin(t * 59 + 2) + Math.sin(t * 37 + 4)))
    this.trauma = Math.max(0, this.trauma - delta / SHAKE_TIME)
  }
}
