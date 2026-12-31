import { Document, NodeIO, type Node } from '@gltf-transform/core'
import { prune, resample } from '@gltf-transform/functions'
import type { ToyModel } from './models.ts'
import type { Rig } from './rig.ts'

const io = new NodeIO()

/** A model made with `toy.ts`: one mesh with a colour on each point, and no pictures. */
export async function makeToy(name: string, { toy, scale = 1 }: ToyModel): Promise<{ bytes: Uint8Array; triangles: number }> {
  const made = toy()
  const { rig } = made
  const { position, normal, color, index, joints, weights } = made.build()
  const document = new Document()
  const buffer = document.createBuffer()
  const array = (type: 'VEC3' | 'VEC4' | 'MAT4', values: Float32Array | Uint16Array) =>
    document.createAccessor().setType(type).setArray(values as Float32Array<ArrayBuffer>).setBuffer(buffer)
  const skin = document.createPrimitive()
    .setAttribute('POSITION', array('VEC3', position.map((x) => x * scale))).setAttribute('NORMAL', array('VEC3', normal)).setAttribute('COLOR_0', array('VEC4', color))
    .setIndices(document.createAccessor().setType('SCALAR').setArray(position.length / 3 > 65_535 ? Uint32Array.from(index) : Uint16Array.from(index)).setBuffer(buffer))
    .setMaterial(document.createMaterial('toy').setMetallicFactor(0).setRoughnessFactor(1))
  const scene = document.createScene(name)
  const node = document.createNode(name).setMesh(document.createMesh(name).addPrimitive(skin))
  if (rig && joints && weights) {
    skin.setAttribute('JOINTS_0', array('VEC4', joints)).setAttribute('WEIGHTS_0', array('VEC4', weights))
    const { root, skeleton } = rig.skeleton()
    for (const bone of skeleton.bones) bone.position.multiplyScalar(scale)
    root.updateMatrixWorld(true)
    skeleton.calculateInverses()
    const nodes = new Map<string, Node>()
    root.traverse((bone) => {
      const made = document.createNode(bone.name)
        .setTranslation(bone.position.toArray()).setRotation(bone.quaternion.toArray()).setScale(bone.scale.toArray())
      nodes.set(bone.name, made)
      const parent = bone.parent && nodes.get(bone.parent.name)
      if (parent) parent.addChild(made)
      else scene.addChild(made)
    })
    const inverses = Float32Array.from(skeleton.boneInverses.flatMap((matrix) => matrix.toArray()))
    const bones = document.createSkin().setInverseBindMatrices(array('MAT4', inverses)).setSkeleton(nodes.get(root.name)!)
    for (const bone of skeleton.bones) bones.addJoint(nodes.get(bone.name)!)
    node.setSkin(bones)
  }
  scene.addChild(node)
  if (rig) addMoves(document, rig, scale)
  await document.transform(resample(), prune({ keepLeaves: true, keepAttributes: true }))
  return { bytes: await io.writeBinary(document), triangles: index.length / 3 }
}

function addMoves(document: Document, rig: Rig, scale: number): void {
  const root = document.getRoot()
  const buffer = root.listBuffers()[0]!
  const nodes = new Map(root.listNodes().map((node) => [node.getName(), node]))
  const paths = { quaternion: 'rotation', position: 'translation', scale: 'scale' } as const
  for (const [bone, by] of Object.entries(rig.larger ?? {})) nodes.get(bone)!.setScale([by, by, by])
  for (const { name, tracks } of rig.clips()) {
    const animation = document.createAnimation(name)
    for (const { name: target, times, values: made } of tracks) {
      const [bone, kind] = target.split('/') as [string, keyof typeof paths]
      const isTurn = kind === 'quaternion'
      const values = kind === 'position' ? made.map((x) => x * scale) : made
      const sampler = document.createAnimationSampler()
        .setInput(document.createAccessor().setType('SCALAR').setArray(Float32Array.from(times)).setBuffer(buffer))
        .setOutput(document.createAccessor().setType(isTurn ? 'VEC4' : 'VEC3').setArray(Float32Array.from(values)).setBuffer(buffer))
      const channel = document.createAnimationChannel()
        .setTargetNode(nodes.get(bone)!).setTargetPath(paths[kind]).setSampler(sampler)
      animation.addSampler(sampler).addChannel(channel)
    }
  }
}
