import { Frustum } from 'three'

/**
 * What the camera sees, written by the stage and read by the fighters: who is
 * far or out of sight moves its bones less often. One frame old, which is enough.
 */
export const view = {
  frustum: new Frustum(),
  /** The tile the camera looks at. */
  x: 0,
  z: 0,
  /** Round shadows in place of the real ones, when the machine is slow. */
  hasBlobs: false,
}
