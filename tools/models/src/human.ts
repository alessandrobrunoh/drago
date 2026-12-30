import { Bone, Matrix4, Quaternion, Skeleton, Vector3 } from 'three'
import { along } from './solid.ts'

/** Where each bone starts, standing with the arms half open. It looks along +z, and its left is +x. */
const HALF = Math.SQRT1_2
// Heroic, not true: big shoulders, big hands, a big head and short legs.
const [SHOULDER, UPPER, FORE] = [new Vector3(0.29, 1.27, -0.01), 0.25, 0.26]
const down = new Vector3(HALF, -HALF, 0)
const elbow = SHOULDER.clone().addScaledVector(down, UPPER)
const wrist = elbow.clone().addScaledVector(down, FORE)

type Rest = readonly [name: string, parent: string | null, at: Vector3]

const v = (x: number, y: number, z: number) => new Vector3(x, y, z)
const LEFT: readonly Rest[] = [
  ['shoulder', 'chest', v(0.1, 1.27, -0.01)],
  ['arm', 'shoulder', SHOULDER],
  ['forearm', 'arm', elbow],
  ['hand', 'forearm', wrist],
  ['thigh', 'hips', v(0.145, 0.74, 0)],
  ['calf', 'thigh', v(0.17, 0.43, 0.012)],
  ['foot', 'calf', v(0.185, 0.115, -0.02)],
  ['toes', 'foot', v(0.195, 0.04, 0.15)],
]
const RESTS: readonly Rest[] = [
  ['root', null, v(0, 0, 0)],
  ['hips', 'root', v(0, 0.78, 0)],
  ['spine', 'hips', v(0, 0.89, 0)],
  ['chest', 'spine', v(0, 1.05, 0)],
  ['neck', 'chest', v(0, 1.31, -0.01)],
  ['head', 'neck', v(0, 1.38, 0)],
  ['cape.1', 'chest', v(0, 1.26, -0.23)],
  ['cape.2', 'cape.1', v(0, 0.92, -0.31)],
  ['cape.3', 'cape.2', v(0, 0.55, -0.37)],
  ['tabard.1', 'hips', v(0, 0.82, 0.22)],
  ['tabard.2', 'tabard.1', v(0, 0.6, 0.26)],
  ...(['L', 'R'] as const).flatMap((side) =>
    LEFT.map(([name, parent, at]): Rest => [
      `${name}.${side}`,
      parent && (LEFT.some(([other]) => other === parent) ? `${parent}.${side}` : parent),
      side === 'L' ? at : v(-at.x, at.y, at.z),
    ]),
  ),
]

/** Where a bone ends, if no other bone says it: used to share out the skin. */
const TIPS: Record<string, Vector3> = {
  head: v(0, 1.8, 0),
  'cape.3': v(0, 0.14, -0.43),
  'tabard.2': v(0, 0.36, 0.29),
  'hand.L': wrist.clone().addScaledVector(down, 0.17),
  'hand.R': wrist.clone().addScaledVector(down, 0.17).multiply(v(-1, 1, 1)),
  'toes.L': v(0.2, 0.04, 0.26),
  'toes.R': v(-0.2, 0.04, 0.26),
}

/** From the wrist to the middle of the fist, along the forearm. */
export const PALM = 0.115

export const BONES = [...RESTS.map(([name]) => name), 'weapon']
const restOf = new Map(RESTS.map(([name, , at]) => [name, at]))
export const rest = (name: string) => restOf.get(name)!.clone()

/** The segment covered by a bone. */
export function segment(name: string): [Vector3, Vector3] {
  const from = rest(name)
  const next = RESTS.find(([, parent]) => parent === name)
  return [from, TIPS[name]?.clone() ?? next?.[2].clone() ?? from.clone().add(v(0, 0.05, 0))]
}

/** The frame of a limb, with y along it. */
export const limbFrame = (name: string): Matrix4 => along(...segment(name))

/** A hand closed on a stick: from its rest, the stick goes along +z. */
function weaponRest(): Quaternion {
  const x = v(-HALF, -HALF, 0)
  const y = v(0, 0, 1)
  return new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(x, y, x.clone().cross(y)))
}

export function makeSkeleton(): { root: Bone; skeleton: Skeleton; bones: Map<string, Bone> } {
  const bones = new Map<string, Bone>()
  for (const [name, parent, at] of RESTS) {
    const bone = new Bone()
    bone.name = name
    bone.position.copy(at)
    if (parent) {
      bone.position.sub(rest(parent))
      bones.get(parent)!.add(bone)
    }
    bones.set(name, bone)
  }
  const weapon = new Bone()
  weapon.name = 'weapon'
  weapon.position.set(-HALF * PALM, -HALF * PALM, 0)
  weapon.quaternion.copy(weaponRest())
  bones.get('hand.R')!.add(weapon)
  bones.set('weapon', weapon)
  const root = bones.get('root')!
  root.updateMatrixWorld(true)
  return { root, bones, skeleton: new Skeleton(BONES.map((name) => bones.get(name)!)) }
}

type Triple = [number, number, number]

/** A posture. Angles are in degrees, places in metres from the feet. */
export interface Pose {
  hips: Triple
  hipsTurn: Triple
  spine: Triple
  chest: Triple
  head: Triple
  /** Where each ankle is, and how the foot is turned: `[x, y, z, up, out]`. */
  left: [number, number, number, number, number]
  right: [number, number, number, number, number]
  /** Where the right fist is, where the weapon points, and where the left fist is along it. */
  grip: Triple
  aim: Triple
  second: number
  /** How much the cape and the tabard are lifted. */
  cape: number
  tabard: number
}

const euler = ([x, y, z]: Triple, out: Quaternion) => {
  const k = Math.PI / 360
  const turn = (axis: Vector3, angle: number) => new Quaternion().setFromAxisAngle(axis, angle * 2 * k)
  return out.copy(turn(v(0, 1, 0), y)).multiply(turn(v(1, 0, 0), x)).multiply(turn(v(0, 0, 1), z))
}

/** The rotations of all the bones for a posture. */
export class Poser {
  readonly bones: Map<string, Bone>
  private readonly root: Bone

  constructor() {
    const { root, bones } = makeSkeleton()
    this.root = root
    this.bones = bones
  }

  private bone(name: string): Bone {
    return this.bones.get(name)!
  }

  /** Points a bone along `direction`, turning as little as possible. */
  private point(name: string, restDirection: Vector3, direction: Vector3): void {
    const bone = this.bone(name)
    const parent = bone.parent!.getWorldQuaternion(new Quaternion()).invert()
    bone.quaternion.setFromUnitVectors(restDirection, direction.clone().applyQuaternion(parent).normalize())
    bone.updateMatrixWorld(true)
  }

  /** Bends two bones to reach a point, with the middle joint towards `pole`. */
  private reach(first: string, second: string, last: string, target: Vector3, pole: Vector3): Vector3 {
    const from = this.bone(first).getWorldPosition(new Vector3())
    const [one, two] = [rest(second).sub(rest(first)), rest(last).sub(rest(second))]
    const [a, b] = [one.length(), two.length()]
    const line = target.clone().sub(from)
    const long = Math.min(line.length(), (a + b) * 0.998)
    line.normalize()
    const side = pole.clone().addScaledVector(line, -pole.dot(line)).normalize()
    const near = (a * a - b * b + long * long) / (2 * long)
    const high = Math.sqrt(Math.max(0, a * a - near * near))
    const middle = from.clone().addScaledVector(line, near).addScaledVector(side, high)
    const end = from.clone().addScaledVector(line, long)
    this.point(first, one.normalize(), middle.clone().sub(from))
    const way = end.sub(middle).normalize()
    this.point(second, two.normalize(), way)
    return way
  }

  private setWorld(name: string, turn: Quaternion): void {
    const bone = this.bone(name)
    bone.quaternion.copy(bone.parent!.getWorldQuaternion(new Quaternion()).invert().multiply(turn))
    bone.updateMatrixWorld(true)
  }

  private hold(side: 'L' | 'R', fist: Vector3, aim: Vector3): void {
    const sign = side === 'L' ? 1 : -1
    const pole = v(sign * 0.75, -0.8, -0.35)
    let way = v(-sign * 0.3, 0, 1)
    let across = way
    for (let turn = 0; turn < 6; turn++) {
      // The fist is square to the stick, and as straight on the forearm as it can.
      across = way.clone().addScaledVector(aim, -way.dot(aim)).normalize()
      way = this.reach(`arm.${side}`, `forearm.${side}`, `hand.${side}`, fist.clone().addScaledVector(across, -PALM), pole)
    }
    const from = new Matrix4().makeBasis(v(sign * HALF, -HALF, 0), v(0, 0, 1), v(-HALF, -sign * HALF, 0))
    const to = new Matrix4().makeBasis(across, aim, across.clone().cross(aim))
    this.setWorld(`hand.${side}`, new Quaternion().setFromRotationMatrix(to.multiply(from.invert())))
  }

  apply(pose: Pose): void {
    const hips = this.bone('hips')
    hips.position.set(...pose.hips)
    euler(pose.hipsTurn, hips.quaternion)
    euler(pose.spine, this.bone('spine').quaternion)
    euler(pose.chest, this.bone('chest').quaternion)
    euler([pose.head[0] / 2, pose.head[1] / 2, pose.head[2] / 2], this.bone('neck').quaternion)
    euler([pose.head[0] / 2, pose.head[1] / 2, pose.head[2] / 2], this.bone('head').quaternion)
    euler([pose.cape * 0.5, 0, 0], this.bone('cape.1').quaternion)
    euler([pose.cape * 0.8, 0, 0], this.bone('cape.2').quaternion)
    euler([pose.cape * 0.6, 0, 0], this.bone('cape.3').quaternion)
    euler([-pose.tabard * 0.7, 0, 0], this.bone('tabard.1').quaternion)
    euler([-pose.tabard * 0.5, 0, 0], this.bone('tabard.2').quaternion)
    this.root.updateMatrixWorld(true)

    for (const [side, [x, y, z, up, out]] of [['L', pose.left], ['R', pose.right]] as const) {
      const yaw = (out * Math.PI) / 180
      this.reach(`thigh.${side}`, `calf.${side}`, `foot.${side}`, v(x, y, z), v(Math.sin(yaw) * 0.6, 0.1, 1))
      this.setWorld(`foot.${side}`, euler([-up, out, 0], new Quaternion()))
      // The toes stay on the ground while the heel goes up.
      euler([up < 0 ? up * 0.6 : 0, 0, 0], this.bone(`toes.${side}`).quaternion)
    }

    const aim = v(...pose.aim).normalize()
    const fist = v(...pose.grip)
    this.hold('R', fist, aim)
    this.hold('L', fist.clone().addScaledVector(aim, pose.second), aim)
  }
}
