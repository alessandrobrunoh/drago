/** Where the bones of Vharok are when it stands still: its sculpture and its skeleton share them. */
import { Euler, Matrix4, Quaternion, Vector3 } from 'three'

const turn = (x, y, z) => new Quaternion().setFromEuler(new Euler(...[x, y, z].map((a) => (a * Math.PI) / 180), 'YXZ'))

/** The left wing seen from above, open: x goes out of the body and z to the front. */
const FRAME = new Matrix4().compose(new Vector3(0.13, 1.12, 0.16), turn(-8, 12, 36), new Vector3(1, 1, 1))
const ELBOW = [0.36, -0.2]
const WRIST = [0.78, 0.16]
const TIPS = [[1.98, -0.34], [1.8, -1.04], [1.26, -1.5], [0.66, -1.5]]
/** How much the wing bends towards the ground at its border. */
const ARCH = 0.5
const far = ([x, z]) => Math.hypot(x - WRIST[0], z - WRIST[1])
const REACH = Math.max(...TIPS.map(far))

/** A place on the wing, `high` over it. */
const onWing = (at, high = 0) => {
  const bend = far(at) / REACH
  return new Vector3(at[0], high - ARCH * bend * bend, at[1]).applyMatrix4(FRAME).toArray()
}
/** A place along the finger `i`, from the wrist (0) to its end (1). */
export const onFinger = (i, t, high) => onWing(WRIST.map((from, n) => from + (TIPS[i][n] - from) * t), high)
export const FINGERS = TIPS.length
/** Where a finger bends. */
export const KNUCKLE = 0.52
export const WING = { shoulder: onWing([0, 0]), elbow: onWing(ELBOW), wrist: onWing(WRIST) }
/** Out of the upper side of the wing. */
export const WING_UP = new Vector3(0, 1, 0).transformDirection(FRAME).toArray()

/** Name, parent, place and, where no other bone says it, the end. Only the left of each pair. */
export const RESTS = [
  ['root', null, [0, 0, 0]],
  ['hips', 'root', [0, 0.86, -0.34], [0, 0.86, -0.56]],
  ['spine', 'hips', [0, 0.88, -0.1], [0, 0.88, 0.1]],
  ['chest', 'spine', [0, 0.88, 0.14], [0, 0.92, 0.42]],
  ['neck.1', 'chest', [0, 1.02, 0.46]],
  ['neck.2', 'neck.1', [0, 1.2, 0.66]],
  ['neck.3', 'neck.2', [0, 1.37, 0.8]],
  ['head', 'neck.3', [0, 1.49, 0.92], [0, 1.47, 1.3]],
  ['jaw', 'head', [0, 1.43, 0.94], [0, 1.33, 1.26]],
  ['tail.1', 'hips', [0, 0.84, -0.6]],
  ['tail.2', 'tail.1', [0, 0.66, -0.88]],
  ['tail.3', 'tail.2', [0, 0.45, -1.15]],
  ['tail.4', 'tail.3', [0, 0.3, -1.44]],
  ['tail.5', 'tail.4', [0, 0.24, -1.73]],
  ['tail.6', 'tail.5', [0, 0.28, -2.0], [0, 0.4, -2.26]],
  ['fore.1.L', 'chest', [0.24, 0.9, 0.3]],
  ['fore.2.L', 'fore.1.L', [0.33, 0.54, 0.17]],
  ['fore.3.L', 'fore.2.L', [0.32, 0.13, 0.32], [0.32, 0.05, 0.5]],
  ['hind.1.L', 'hips', [0.18, 0.84, -0.38]],
  ['hind.2.L', 'hind.1.L', [0.28, 0.52, -0.2]],
  ['hind.3.L', 'hind.2.L', [0.27, 0.31, -0.55]],
  ['hind.4.L', 'hind.3.L', [0.27, 0.1, -0.46], [0.27, 0.05, -0.28]],
  ['wing.1.L', 'chest', WING.shoulder],
  ['wing.2.L', 'wing.1.L', WING.elbow, WING.wrist],
  ...TIPS.flatMap((_, i) => [
    [`finger.${i + 1}.L`, 'wing.2.L', WING.wrist, onFinger(i, KNUCKLE)],
    [`tip.${i + 1}.L`, `finger.${i + 1}.L`, onFinger(i, KNUCKLE), onFinger(i, 1)],
  ]),
]

export const BONES = Object.fromEntries(RESTS.map(([name, , at, end], i) => [name, [at, end ?? RESTS[i + 1]?.[2] ?? at]]))
