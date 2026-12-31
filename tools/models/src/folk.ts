import { Quaternion, Vector3 } from 'three'
import { GIVER, GUIDE, RUNE_KEEPER, RUNE_MERCHANT } from '../sculptures/folk-elders.js'
import { GATE_MERCHANT, MERCHANT, SMUGGLER } from '../sculptures/folk-merchants.js'
import { REPAIRER, SMITH, STABLEMAN } from '../sculptures/folk-trades.js'
import { STRAIGHT } from '../sculptures/person.js'
import { breathe, GROUND, recordPoses } from './clips.ts'
import { Human, Poser, type Build, type Pose } from './human.ts'
import { buildOf, personModel, type Look } from './person.ts'
import type { Rig } from './rig.ts'
import type { Model } from './sculpted.ts'

/**
 * The people of the city. They wear the colour of nobody, and each is known from
 * above by the head and by what is in the hands. They only stand and breathe.
 * What they look like is in `../sculptures/folk-*.js`; here is how they stand.
 */

/** Relaxed, with the fists beside the legs. */
const STAND: Pose = {
  hips: [0, 0.745, 0], hipsTurn: [0, 0, 0], spine: [2, 0, 0], chest: [2, 0, 0], head: [2, 0, 0],
  left: [0.17, GROUND, 0.05, 0, 20], right: [-0.17, GROUND, -0.02, 0, -20],
  grip: [-0.37, 0.8, 0.1], aim: [0, 0.1, 1],
  isJoined: 0, second: 0, other: [0.37, 0.8, 0.1], otherAim: [0, 0.1, 1],
  cape: 4, tabard: 3,
}
/** The legs a little apart, for who wears no robe. */
const FIRM: Partial<Pose> = { left: [0.25, GROUND, 0.06, 0, 26], right: [-0.25, GROUND, -0.03, 0, -26], hips: [0, 0.735, 0] }
const LEFT_ON_HIP: Partial<Pose> = { other: [0.29, 0.9, 0.09], otherAim: [0.2, 0.4, 1], chest: [2, -5, 0], hipsTurn: [0, 6, -3] }

/** Only the breath: who stands in the city does nothing else. */
function calmRig(build: Build, pose: Pose): Rig {
  const human = new Human(build)
  const { time, pose: at } = breathe(pose)
  return {
    names: human.names,
    segment: (name) => human.segment(name),
    skeleton: () => human.skeleton(),
    clips: () => [recordPoses(human, 'idle', time, at)],
  }
}

/** Where a fist is in the sculpture, and which are there the axes of the world and of the stick once he stands in his posture. */
function grasp(human: Human, bones: Poser['bones'], side: 'L' | 'R') {
  const { reach, turn } = human.grip(side)
  const bone = bones.get(`hand.${side}`)!
  const back = bone.getWorldQuaternion(new Quaternion()).invert()
  const list = (x: number, y: number, z: number, by: Quaternion) => new Vector3(x, y, z).applyQuaternion(by).toArray()
  // The grip has x to the knuckles, y along the stick.
  const [y, z] = [list(1, 0, 0, turn), list(0, 1, 0, turn)]
  return {
    fist: human.rest(`hand.${side}`).add(reach).toArray(),
    world: reach.clone().applyMatrix4(bone.matrixWorld).toArray(),
    axes: { x: list(1, 0, 0, back), y: list(0, 1, 0, back), z: list(0, 0, 1, back) },
    stick: { x: new Vector3(...y).cross(new Vector3(...z)).toArray(), y, z },
  }
}

/** A look and a posture: what is held is sculpted as it stands in that posture. */
function dressed(look: Look, pose: Partial<Pose> = {}): { toy: () => Model } {
  const stand = { ...STAND, ...(look.stance === STRAIGHT ? {} : FIRM), ...pose }
  const human = new Human(buildOf(look))
  const poser = new Poser(human)
  poser.apply(breathe(stand).pose(0))
  const known = { shape: look.shape, grasp: { L: grasp(human, poser.bones, 'L'), R: grasp(human, poser.bones, 'R') } }
  return {
    toy: personModel({
      ...look,
      sculpt: (sketch) => look.sculpt(Object.assign(sketch, known)),
    }, { triangles: 10_000, rig: (build) => calmRig(build, stand) }),
  }
}

const BOTH_BEFORE = (x: number, y: number, z: number): Partial<Pose> => ({ grip: [-x, y, z], aim: [0, 1, 0.05], other: [x, y, z], otherAim: [0, 1, 0.05] })

/** By the name of their file. */
export const FOLK = {
  crafter: dressed(SMITH, { ...LEFT_ON_HIP, grip: [-0.25, 1.1, 0.27], aim: [-0.12, 0.72, -0.62] }),
  'free-crafter': dressed(GIVER, { ...BOTH_BEFORE(0.2, 0.93, 0.36), spine: [7, 0, 0] }),
  'dungeon-guide': dressed(GUIDE, { grip: [-0.38, 1.18, 0.34], aim: [1, 0, 0.1], other: [0.4, 1.0, 0.18], otherAim: [0.06, 1, 0], head: [8, -8, 0] }),
  merchant: dressed(MERCHANT, { ...LEFT_ON_HIP, grip: [-0.4, 1.12, 0.33], aim: [0, 1, 0], other: [0.36, 0.92, 0.12] }),
  'gate-merchant': dressed(GATE_MERCHANT, { ...BOTH_BEFORE(0.23, 0.92, 0.32), head: [0, 0, 6] }),
  smuggler: dressed(SMUGGLER, { grip: [-0.32, 1.08, 0.34], aim: [0, 1, 0], head: [10, 12, 0], other: [0.3, 0.9, 0.12], otherAim: [0.2, 0.4, 1] }),
  stableman: dressed(STABLEMAN, { ...LEFT_ON_HIP, grip: [-0.42, 1.0, 0.2], aim: [-0.06, 1, 0] }),
  'rune-merchant': dressed(RUNE_MERCHANT, { grip: [-0.34, 1.06, 0.32], aim: [0, 1, 0.1], other: [0.34, 1.02, 0.32], otherAim: [0, 1, 0.1], head: [-2, 0, -4] }),
  'rune-keeper': dressed(RUNE_KEEPER, { grip: [-0.36, 1.0, 0.3], aim: [0.1, 0.9, 0.4], other: [0.3, 1.02, 0.34], otherAim: [-0.3, -0.8, 0.4] }),
  repairer: dressed(REPAIRER, { ...LEFT_ON_HIP, grip: [-0.36, 1.04, 0.3], aim: [-0.25, 0.9, -0.1] }),
}
