import { Bone, Matrix4, Quaternion, Skeleton, Vector3 } from 'three'
import { along, euler } from './rig.ts'

/** The arms are half open, so that they touch nothing. */
const HALF = Math.SQRT1_2
const DOWN = new Vector3(HALF, -HALF, 0)
const UPPER = 0.25
const FORE = 0.26
/** From the wrist to the middle of the fist, along the forearm. */
export const PALM = 0.115

const v = (x: number, y: number, z: number) => new Vector3(x, y, z)
const mirror = ({ x, y, z }: Vector3) => v(-x, y, z)

export interface Build {
  /** Half the distance between the shoulders, and between the thighs. */
  shoulders: number
  thighs: number
  /** Metres taken from the legs: for goblins, not for heroes. */
  low?: number
  /** Bones that only this body has: ears, a lantern. Their names say the side. */
  more?: readonly (readonly [name: string, parent: string, at: Triple, tip: Triple])[]
  /** The joints of a sculpture, that has the proportions of a man: the rest of the body is made on them. */
  stance?: Stance
}

/** Where a sculpture has its joints (the left ones, without `.L`), and the ends of its last bones. */
export interface Stance {
  joints: Readonly<Record<string, readonly number[]>>
  tips: Readonly<Record<string, readonly number[]>>
  /** Where the left foot points. */
  toward: readonly number[]
  /** The left hand closed on a stick: where it passes, where the palm looks, the way to the knuckles, the way of the stick. */
  grip: { at: readonly number[]; x: readonly number[]; y: readonly number[]; z: readonly number[] }
}
export const HEAVY: Build = { shoulders: 0.29, thighs: 0.145 }
export const LIGHT: Build = { shoulders: 0.215, thighs: 0.105 }

/**
 * Bones larger than their skeleton, as in a cartoon: a weapon has to be read when
 * the whole body is as tall as a finger, and it grows with the hand that holds it.
 */
export const LARGER: Readonly<Record<string, number>> = { 'hand.L': 1.3, 'hand.R': 1.3 }

type Rest = readonly [name: string, parent: string | null, at: Vector3]

const point = ([x, y, z]: readonly number[]) => v(x!, y!, z!)
/** The turn of a body part that has its axes along these three. */
const axes = (x: Vector3, y: Vector3, z: Vector3) => new Quaternion().setFromRotationMatrix(new Matrix4().makeBasis(x, y, z))
/** A turn that takes y along `way` and z as near as it can to `front`. */
function facing(way: Vector3, front: Vector3): Quaternion {
  const y = way.clone().normalize()
  const z = front.clone().addScaledVector(y, -front.dot(y)).normalize()
  return axes(y.clone().cross(z), y, z)
}

/** How long the limbs of a cartoon are: the postures are written for them. */
const CARTOON = { hips: 0.78, thigh: 0.74, ankle: 0.115, leg: 0.628, arm: UPPER + FORE + PALM }

/**
 * A skeleton at rest. It looks along +z, and its left is +x. Heroic, not true: a
 * big head, big hands and short legs; with a `stance` it is instead that of a
 * sculpture. All the bodies have the same bones.
 */
export class Human {
  readonly names: readonly string[]
  readonly stance: Stance | undefined
  private readonly rests: readonly Rest[]
  private readonly tips: ReadonlyMap<string, Vector3>

  constructor({ shoulders, thighs, low = 0, more = [], stance }: Build) {
    this.stance = stance
    const shoulder = v(shoulders, 1.27 - low, -0.01)
    const elbow = shoulder.clone().addScaledVector(DOWN, UPPER)
    const wrist = elbow.clone().addScaledVector(DOWN, FORE)
    const left: readonly Rest[] = [
      ['shoulder', 'chest', v(shoulders * 0.35, 1.27 - low, -0.01)],
      ['arm', 'shoulder', shoulder],
      ['forearm', 'arm', elbow],
      ['hand', 'forearm', wrist],
      ['thigh', 'hips', v(thighs, 0.74 - low, 0)],
      ['calf', 'thigh', v(thighs + 0.025, 0.43 - low / 2, 0.012)],
      ['foot', 'calf', v(thighs + 0.04, 0.115, -0.02)],
      ['toes', 'foot', v(thighs + 0.05, 0.04, 0.15)],
    ]
    const rests: readonly Rest[] = [
      ['root', null, v(0, 0, 0)],
      ['hips', 'root', v(0, 0.78 - low, 0)],
      ['spine', 'hips', v(0, 0.89 - low, 0)],
      ['chest', 'spine', v(0, 1.05 - low, 0)],
      ['neck', 'chest', v(0, 1.31 - low, -0.01)],
      ['head', 'neck', v(0, 1.38 - low, 0)],
      ['cape.1', 'chest', v(0, 1.26 - low, -0.23)],
      ['cape.2', 'cape.1', v(0, 0.92 - low * 0.8, -0.31)],
      ['cape.3', 'cape.2', v(0, 0.55 - low * 0.5, -0.37)],
      ['tabard.1', 'hips', v(0, 0.82 - low, 0.22)],
      ['tabard.2', 'tabard.1', v(0, 0.6 - low * 0.8, 0.26)],
      ...(['L', 'R'] as const).flatMap((side) =>
        left.map(([name, parent, at]): Rest => [
          `${name}.${side}`,
          parent && (left.some(([other]) => other === parent) ? `${parent}.${side}` : parent),
          side === 'L' ? at : mirror(at),
        ]),
      ),
      ...more.map(([name, parent, at]): Rest => [name, parent, v(...at)]),
    ]
    /** A joint of the sculpture, on the side that the name says. */
    const placed = (name: string, all: Stance['joints'] = {}): Vector3 | undefined => {
      const at = all[name.replace(/\.[LR]$/, '')]
      return at && (name.endsWith('.R') ? mirror(point(at)) : point(at))
    }
    this.rests = rests.map(([name, parent, at]) => [name, parent, placed(name, stance?.joints) ?? at])
    const hand = wrist.clone().addScaledVector(DOWN, 0.17)
    const toes = v(thighs + 0.055, 0.04, 0.26)
    const tips: readonly (readonly [string, Vector3])[] = [
      ['head', v(0, 1.8 - low, 0)], ['cape.3', v(0, 0.14, -0.43)], ['tabard.2', v(0, 0.36 - low / 2, 0.29)],
      ['hand.L', hand], ['hand.R', mirror(hand)], ['toes.L', toes], ['toes.R', mirror(toes)],
      ...more.map(([name, , , tip]) => [name, v(...tip)] as const),
    ]
    this.tips = new Map(tips.map(([name, at]) => [name, placed(name, stance?.tips) ?? at]))
    this.names = [...this.rests.map(([name]) => name), 'weapon']
  }

  /**
   * A closed hand at rest: from the wrist to the middle of what it holds, and the axes of
   * the hand, that are the way of the fingers, the way of the stick, and the third one.
   */
  grip(side: 'L' | 'R'): { reach: Vector3; turn: Quaternion } {
    const { stance } = this
    const sign = side === 'L' ? 1 : -1
    if (!stance) {
      const way = v(sign * HALF, -HALF, 0)
      return { reach: way.clone().multiplyScalar(PALM), turn: axes(way, v(0, 0, 1), v(-HALF, -sign * HALF, 0)) }
    }
    const put = (p: readonly number[]) => (side === 'L' ? point(p) : mirror(point(p)))
    const [way, stick] = [put(stance.grip.y), put(stance.grip.z)]
    return { reach: put(stance.grip.at).sub(this.rest(`hand.${side}`)), turn: axes(way, stick, way.clone().cross(stick)) }
  }

  /** How much a left foot is turned outwards at rest, in radians. */
  get outward(): number {
    const { toward } = this.stance ?? {}
    return toward ? Math.atan2(toward[0]!, toward[2]!) : 0
  }

  /** A posture written for a cartoon, on a body of other proportions: the feet stay on the ground, the hands as far from the hips. */
  suit(pose: Pose): Pose {
    if (!this.stance || pose.isSeated) return pose
    const [hips, thigh, calf, foot] = [this.rest('hips'), this.rest('thigh.L'), this.rest('calf.L'), this.rest('foot.L')]
    const [arm, fore, hand] = [this.rest('arm.L'), this.rest('forearm.L'), this.rest('hand.L')]
    const legs = (thigh.distanceTo(calf) + calf.distanceTo(foot)) / CARTOON.leg
    const arms = (arm.distanceTo(fore) + fore.distanceTo(hand) + this.grip('L').reach.length()) / CARTOON.arm
    // The thighs, not the hips, are what the legs carry.
    const up = (y: number) => foot.y + (y - (CARTOON.hips - CARTOON.thigh) - CARTOON.ankle) * legs + hips.y - thigh.y
    const step = (legs + 1) / 2
    const tread = ([x, y, z, ...turns]: Pose['left']): Pose['left'] => [x * step, foot.y + (y - CARTOON.ankle) * legs, z * step, ...turns]
    const middle = up(pose.hips[1])
    const held = ([x, y, z]: Triple): Triple => [x * arms, middle + (y - pose.hips[1]) * arms, z * arms]
    return {
      ...pose,
      hips: [pose.hips[0] * step, middle, pose.hips[2] * step], left: tread(pose.left), right: tread(pose.right),
      grip: held(pose.grip), other: held(pose.other), second: pose.second * arms,
    }
  }

  rest(name: string): Vector3 {
    return this.rests.find(([other]) => other === name)![2].clone()
  }

  /** The segment covered by a bone: used to share out the skin. */
  segment(name: string): [Vector3, Vector3] {
    const from = this.rest(name)
    const next = this.rests.find(([, parent]) => parent === name)
    return [from, this.tips.get(name)?.clone() ?? next?.[2].clone() ?? from.clone().add(v(0, 0.05, 0))]
  }

  /** The frame of a limb, with y along it. The left limbs have x towards the body. */
  frame(name: string): Matrix4 {
    return along(...this.segment(name))
  }

  skeleton(): { root: Bone; skeleton: Skeleton; bones: Map<string, Bone> } {
    const bones = new Map<string, Bone>()
    for (const [name, parent, at] of this.rests) {
      const bone = new Bone()
      bone.name = name
      bone.position.copy(at)
      if (parent) {
        bone.position.sub(this.rest(parent))
        bones.get(parent)!.add(bone)
      }
      bones.set(name, bone)
    }
    // A hand closed on a stick: from its rest, the stick goes along +z.
    const weapon = new Bone()
    weapon.name = 'weapon'
    const { reach, turn } = this.grip('R')
    weapon.position.copy(reach)
    weapon.quaternion.copy(turn)
    bones.get('hand.R')!.add(weapon)
    bones.set('weapon', weapon)
    const root = bones.get('root')!
    root.updateMatrixWorld(true)
    return { root, bones, skeleton: new Skeleton(this.names.map((name) => bones.get(name)!)) }
  }
}

export type Triple = [number, number, number]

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
  /** Where the right fist is, and where the weapon points. */
  grip: Triple
  aim: Triple
  /** The left fist: along the weapon, or free if `isJoined` is 0. */
  isJoined: number
  second: number
  other: Triple
  otherAim: Triple
  /** How much the cape and the tabard are lifted. */
  cape: number
  tabard: number
  /** The turn of each of the three bones of the cape, in place of `cape`: it can lie on something. */
  drape?: Triple
  /** The same for the two bones of the tabard. */
  lap?: readonly [number, number]
  /** Share of its height that the body gains or loses, as rubber does. */
  squash?: number
  /** Share of its length that the weapon gains while it cuts the air. */
  smear?: number
  /** In a saddle: every place is true as it is written, whoever sits there. */
  isSeated?: boolean
}

/** The rotations of all the bones for a posture. */
export class Poser {
  readonly bones: Map<string, Bone>
  private readonly root: Bone
  private readonly human: Human

  constructor(human: Human) {
    const { root, bones } = human.skeleton()
    this.root = root
    this.bones = bones
    this.human = human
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
    const { human } = this
    const from = this.bone(first).getWorldPosition(new Vector3())
    const one = human.rest(second).sub(human.rest(first))
    const two = human.rest(last).sub(human.rest(second))
    const [a, b] = [one.length(), two.length()]
    const line = target.clone().sub(from)
    const long = Math.min(line.length(), (a + b) * 0.998)
    line.normalize()
    const side = pole.clone().addScaledVector(line, -pole.dot(line)).normalize()
    const near = (a * a - b * b + long * long) / (2 * long)
    const high = Math.sqrt(Math.max(0, a * a - near * near))
    const middle = from.clone().addScaledVector(line, near).addScaledVector(side, high)
    const end = from.clone().addScaledVector(line, long)
    const way = end.sub(middle).normalize()
    if (human.stance && first.startsWith('thigh')) {
      // The knee looks where the foot does, or the cloth would be wrung.
      const out = human.outward * (first.endsWith('.L') ? 1 : -1)
      const front = v(Math.sin(out), 0, Math.cos(out))
      this.setWorld(first, facing(middle.clone().sub(from), pole).multiply(facing(one, front).invert()))
      this.setWorld(second, facing(way, pole).multiply(facing(two, front).invert()))
      return way
    }
    this.point(first, one.normalize(), middle.clone().sub(from))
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
    const { reach, turn: rest } = this.human.grip(side)
    rest.invert()
    let way = v(-sign * 0.3, 0, 1)
    const hand = new Quaternion()
    for (let turn = 0; turn < 6; turn++) {
      // The fist is square to the stick, and as straight on the forearm as it can.
      const across = way.clone().addScaledVector(aim, -way.dot(aim)).normalize()
      hand.copy(axes(across, aim, across.clone().cross(aim))).multiply(rest)
      way = this.reach(`arm.${side}`, `forearm.${side}`, `hand.${side}`, fist.clone().sub(reach.clone().applyQuaternion(hand)), pole)
    }
    this.setWorld(`hand.${side}`, hand)
    if (this.human.stance) this.wring(side, hand)
  }

  /** The forearm turns with the hand, as the bones in it do: the wrist alone would be wrung. */
  private wring(side: 'L' | 'R', hand: Quaternion): void {
    const { human } = this
    const axis = human.rest(`hand.${side}`).sub(human.rest(`forearm.${side}`)).normalize()
    const { x, y, z, w } = this.bone(`hand.${side}`).quaternion
    // The part of the turn of the hand that is around the forearm.
    let angle = 2 * Math.atan2(x * axis.x + y * axis.y + z * axis.z, w)
    if (angle > Math.PI) angle -= Math.PI * 2
    if (angle < -Math.PI) angle += Math.PI * 2
    this.bone(`forearm.${side}`).quaternion.multiply(new Quaternion().setFromAxisAngle(axis, angle * 0.6))
    this.bone(`forearm.${side}`).updateMatrixWorld(true)
    this.setWorld(`hand.${side}`, hand)
  }

  apply(written: Pose): void {
    const pose = this.human.suit(written)
    // The bones are placed on a body of the right size, that is squashed at the end.
    this.root.scale.setScalar(1)
    const hips = this.bone('hips')
    hips.position.set(...pose.hips)
    euler(pose.hipsTurn, hips.quaternion)
    euler(pose.spine, this.bone('spine').quaternion)
    euler(pose.chest, this.bone('chest').quaternion)
    const half: Triple = [pose.head[0] / 2, pose.head[1] / 2, pose.head[2] / 2]
    euler(half, this.bone('neck').quaternion)
    euler(half, this.bone('head').quaternion)
    const drape = pose.drape ?? [pose.cape * 0.5, pose.cape * 0.8, pose.cape * 0.6]
    drape.forEach((angle, i) => euler([angle, 0, 0], this.bone(`cape.${i + 1}`).quaternion))
    const lap = pose.lap ?? [pose.tabard * 0.7, pose.tabard * 0.5]
    lap.forEach((angle, i) => euler([-angle, 0, 0], this.bone(`tabard.${i + 1}`).quaternion))
    this.root.updateMatrixWorld(true)

    for (const [side, [x, y, z, up, out]] of [['L', pose.left], ['R', pose.right]] as const) {
      const yaw = (out * Math.PI) / 180
      this.reach(`thigh.${side}`, `calf.${side}`, `foot.${side}`, v(x, y, z), v(Math.sin(yaw) * 0.6, 0.1, 1))
      const rest = new Quaternion().setFromAxisAngle(v(0, 1, 0), this.human.outward * (side === 'L' ? 1 : -1))
      const back = rest.clone().invert()
      this.setWorld(`foot.${side}`, euler([-up, out, 0], new Quaternion()).multiply(back))
      // The toes stay on the ground while the heel goes up.
      const toes = this.bone(`toes.${side}`).quaternion
      euler([up < 0 ? up * 0.6 : 0, 0, 0], toes)
      toes.premultiply(rest).multiply(back)
    }

    const aim = v(...pose.aim).normalize()
    const fist = v(...pose.grip)
    this.hold('R', fist, aim)
    if (pose.isJoined > 0.5) this.hold('L', fist.clone().addScaledVector(aim, pose.second), aim)
    else this.hold('L', v(...pose.other), v(...pose.otherAim).normalize())
    const { squash = 0, smear = 0 } = pose
    this.root.scale.set(1 - squash * 0.6, 1 + squash, 1 - squash * 0.6)
    this.bone('weapon').scale.set(1 + smear * 0.35, 1 + smear, 1)
  }
}
