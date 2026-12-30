import {
  AnimationClip,
  type BufferGeometry,
  type KeyframeTrack,
  type Matrix4,
  type Mesh,
  type Object3D,
  type Quaternion,
  type SkinnedMesh,
  type Vector3,
} from 'three'
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js'
import { CLIPS, type ClipName } from './clips'
import { keepClips } from './glb'
import { firstMesh, paletteOf, type Palette } from './paint'
import { loadScenery } from './scenery'

const FOLDER = `${import.meta.env.BASE_URL}models/adventurers/`

const FILES = {
  knight: 'Knight.glb',
  barbarian: 'Barbarian.glb',
  mage: 'Mage.glb',
  rogue: 'Rogue_Hooded.glb',
} as const
export type BodyKind = keyof typeof FILES

/** The bones that move the skin or hold something. The others are for the animator. */
const LEGS = ['root', 'hips', 'upperleg.l', 'lowerleg.l', 'foot.l', 'toes.l', 'upperleg.r', 'lowerleg.r', 'foot.r', 'toes.r']
const TRUNK = [
  'spine', 'chest', 'head',
  'upperarm.l', 'lowerarm.l', 'wrist.l', 'hand.l', 'handslot.l',
  'upperarm.r', 'lowerarm.r', 'wrist.r', 'hand.r', 'handslot.r',
]
/** Parents come before their children. */
export const BONES: readonly string[] = [...LEGS, ...TRUNK]

export interface BoneRest {
  /** As the tracks of the clips call it. */
  name: string
  /** Index of the parent in `Models.bones`, or -1. */
  parent: number
  position: Vector3
  quaternion: Quaternion
  /** From the model to the bone, in the pose in which the skin was tied. */
  inverse: Matrix4
}

export interface Body {
  /** By the name in the file. */
  meshes: ReadonlyMap<string, Mesh>
  palette: Palette
  /** For each joint of the skins, its index in `Models.bones`. */
  joints: readonly number[]
}

/** The same clip in two halves, so that the legs can run while the arms cast. */
export interface Halves {
  legs: AnimationClip
  trunk: AnimationClip
}

export interface Models {
  bodies: Record<BodyKind, Body>
  /** The skeleton, the same for all the bodies. */
  bones: readonly BoneRest[]
  clips: ReadonlyMap<ClipName, Halves>
  quiver: Mesh
  /** The geometries already made, by look. Kept from a battle to the next. */
  made: Map<string, BufferGeometry>
}

/** The name in the file: the loader takes the dots away from `name`. */
const nameOf = (object: Object3D) => (object.userData.name as string | undefined) ?? object.name

export async function loadModels(): Promise<Models> {
  const loader = new GLTFLoader()
  const load = async (file: string, clips: ReadonlySet<string>) => {
    const answer = await fetch(FOLDER + file)
    if (!answer.ok) throw new Error(`${file}: ${answer.status}`)
    return loader.parseAsync(keepClips(await answer.arrayBuffer(), clips), FOLDER)
  }
  const none = new Set<string>()
  // The clips are the same in every file: only the first one keeps them.
  const [knight, barbarian, mage, rogue, quiver] = await Promise.all([
    load(FILES.knight, new Set(CLIPS)),
    load(FILES.barbarian, none),
    load(FILES.mage, none),
    load(FILES.rogue, none),
    loader.loadAsync(`${FOLDER}quiver.gltf`),
    loadScenery(loader),
  ])

  const bones = readBones(knight.scene)
  return {
    bodies: {
      knight: readBody(knight.scene),
      barbarian: readBody(barbarian.scene),
      mage: readBody(mage.scene),
      rogue: readBody(rogue.scene),
    },
    bones,
    clips: readClips(knight.animations, bones),
    quiver: firstMesh(quiver.scene),
    made: new Map(),
  }
}

function firstSkin(scene: Object3D): SkinnedMesh {
  let found: SkinnedMesh | undefined
  scene.traverse((object) => {
    if ((object as SkinnedMesh).isSkinnedMesh) found ??= object as SkinnedMesh
  })
  if (!found) throw new Error('A character has no skin')
  return found
}

function readBody(scene: Object3D): Body {
  const meshes = new Map<string, Mesh>()
  scene.traverse((object) => {
    if ((object as Mesh).isMesh) meshes.set(nameOf(object), object as Mesh)
  })
  const skin = firstSkin(scene)
  return {
    meshes,
    palette: paletteOf(skin),
    joints: skin.skeleton.bones.map((bone) => Math.max(0, BONES.indexOf(nameOf(bone)))),
  }
}

function readBones(scene: Object3D): BoneRest[] {
  const { bones, boneInverses } = firstSkin(scene).skeleton
  return BONES.map((name) => {
    const at = bones.findIndex((bone) => nameOf(bone) === name)
    const bone = bones[at]
    if (!bone) throw new Error(`The skeleton has no ${name}`)
    return {
      name: bone.name,
      parent: bone.parent ? BONES.indexOf(nameOf(bone.parent)) : -1,
      position: bone.position.clone(),
      quaternion: bone.quaternion.clone(),
      inverse: boneInverses[at]!.clone(),
    }
  })
}

function readClips(animations: readonly AnimationClip[], bones: readonly BoneRest[]): Map<ClipName, Halves> {
  const rests = new Map(bones.map((bone) => [bone.name, bone]))
  const legs = new Set(bones.slice(0, LEGS.length).map(({ name }) => name))
  const clips = new Map<ClipName, Halves>()
  for (const name of CLIPS) {
    const clip = animations.find((animation) => animation.name === name)
    if (!clip) throw new Error(`The characters have no clip ${name}`)
    const halves: { legs: KeyframeTrack[]; trunk: KeyframeTrack[] } = { legs: [], trunk: [] }
    for (const track of clip.tracks) {
      const bone = rests.get(track.name.slice(0, track.name.lastIndexOf('.')))
      if (!bone || isAtRest(track, bone)) continue
      halves[legs.has(bone.name) ? 'legs' : 'trunk'].push(track)
    }
    clips.set(name, {
      legs: new AnimationClip(`${name} legs`, clip.duration, halves.legs),
      trunk: new AnimationClip(`${name} trunk`, clip.duration, halves.trunk),
    })
  }
  return clips
}

/** Whether the track never leaves the pose at rest: more than half of them. */
function isAtRest({ name, values }: KeyframeTrack, bone: BoneRest): boolean {
  const rest = name.endsWith('.position')
    ? bone.position.toArray()
    : name.endsWith('.scale')
      ? [1, 1, 1]
      : bone.quaternion.toArray()
  const near = 1e-4
  for (let i = 0; i < values.length; i++) {
    if (Math.abs(values[i]! - rest[i % rest.length]!) > near) return false
  }
  return true
}
