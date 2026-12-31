import { Document, NodeIO, type Node, type Texture } from '@gltf-transform/core'
import { KHRMaterialsEmissiveStrength } from '@gltf-transform/extensions'
import { prune, resample } from '@gltf-transform/functions'
import { MeshoptSimplifier } from 'meshoptimizer'
import {
  BufferAttribute, BufferGeometry, Mesh, MeshStandardMaterial, Scene, SkinnedMesh, Vector3,
} from 'three'
import { GLTFExporter } from 'three/addons/exporters/GLTFExporter.js'
import type { Sheets } from './bake.ts'
import { characterRig } from './clips.ts'
import type { Skin } from './mesh.ts'
import type { Model, ToyModel } from './models.ts'
import type { Rig } from './rig.ts'
import { Field, type Piece } from './sculpture.ts'

/** The exporter was written for browsers: Node only lacks this. */
class FileReader {
  result: ArrayBuffer | null = null
  onloadend: (() => void) | null = null
  readAsArrayBuffer(blob: Blob): void {
    void blob.arrayBuffer().then((bytes) => {
      this.result = bytes
      this.onloadend?.()
    })
  }
}
Object.assign(globalThis, { FileReader })

const io = new NodeIO().registerExtensions([KHRMaterialsEmissiveStrength])

/** How much each vertex follows its bones: four at most. */
function weigh(rig: Rig, pieces: readonly Piece[], skin: Skin): { joints: Uint16Array; weights: Float32Array } {
  const count = skin.position.length / 3
  const [joints, weights] = [new Uint16Array(count * 4), new Float32Array(count * 4)]
  const fields = pieces.map(({ shapes }) => new Field(shapes))
  const used = new Set(pieces.flatMap(({ shapes }) => shapes.flatMap(({ bones }) => bones)))
  const ends = new Map([...used].map((name) => [name, rig.segment(name)]))
  const at = new Vector3()
  for (let v = 0; v < count; v++) {
    at.fromArray(skin.position, v * 3)
    const field = fields[skin.piece[v]!]!
    field.plain(at.x, at.y, at.z)
    const { bones } = field.nearest
    const pulls = bones.map((name) => {
      const [a, b] = ends.get(name)!
      const line = b.clone().sub(a)
      const t = Math.max(0, Math.min(1, at.clone().sub(a).dot(line) / line.lengthSq()))
      return { bone: rig.names.indexOf(name), pull: 1 / (a.clone().addScaledVector(line, t).distanceTo(at) + 0.012) ** 5 }
    }).sort((a, b) => b.pull - a.pull).slice(0, 4)
    const sum = pulls.reduce((all, { pull }) => all + pull, 0)
    pulls.forEach(({ bone, pull }, i) => {
      joints[v * 4 + i] = bone
      weights[v * 4 + i] = pull / sum
    })
  }
  return { joints, weights }
}

/** The bones and the movements, if it has them. */
const rigOf = ({ rig, body }: Pick<Model, 'rig' | 'body'>): Rig | undefined => rig?.() ?? (body && characterRig(body))

/** Adds `name-leaves`, and `name-leaves-far` if it has a skin for who is far. */
function addLeaves(document: Document, name: string, { leaves, far }: Model): void {
  const root = document.getRoot()
  const isLeaf = (other: string) => /-leaves(-far)?$/.test(other)
  for (const old of [...root.listNodes(), ...root.listMeshes(), ...root.listMaterials()]) if (isLeaf(old.getName())) old.dispose()
  if (!leaves) return
  const buffer = root.listBuffers()[0]!
  const material = document.createMaterial(`${name}-leaves`).setMetallicFactor(0).setRoughnessFactor(0.85)
  for (const isFar of far === 0 ? [false] : [false, true]) {
    const { position, normal, color, index } = leaves(isFar)
    const corners = (values: readonly number[]) =>
      document.createAccessor().setType('VEC3').setArray(Float32Array.from(values)).setBuffer(buffer)
    const sheets = document.createPrimitive()
      .setAttribute('POSITION', corners(position)).setAttribute('NORMAL', corners(normal)).setAttribute('COLOR_0', corners(color))
      .setIndices(document.createAccessor().setType('SCALAR').setArray(Uint16Array.from(index)).setBuffer(buffer))
      .setMaterial(material)
    const own = `${name}-leaves${isFar ? '-far' : ''}`
    root.listScenes()[0]!.addChild(document.createNode(own).setMesh(document.createMesh(own).addPrimitive(sheets)))
    console.log(`  ${index.length / 3} triangles in ${own}`)
  }
}

/** A plant without wood: colours on the vertices, and no pictures. */
export async function makeLeaves(name: string, model: Model): Promise<Uint8Array> {
  const document = new Document()
  document.createBuffer()
  document.createScene(name)
  addLeaves(document, name, model)
  return io.writeBinary(document)
}

/** Builds the model with Three.js and gives back the bytes of a GLB. */
export async function makeFile(name: string, pieces: readonly Piece[], skin: Skin, tangent: Float32Array, sheets: Sheets, model: Model): Promise<Uint8Array> {
  const { scale = 1 } = model
  const rig = rigOf(model)
  const geometry = new BufferGeometry()
  geometry.setAttribute('position', new BufferAttribute(skin.position.map((x) => x * scale), 3))
  geometry.setAttribute('normal', new BufferAttribute(skin.normal, 3))
  geometry.setAttribute('tangent', new BufferAttribute(tangent, 4))
  geometry.setAttribute('uv', new BufferAttribute(skin.uv, 2))
  geometry.setIndex(new BufferAttribute(skin.index, 1))
  const material = new MeshStandardMaterial({ name, metalness: 1, roughness: 1 })

  const scene = new Scene()
  scene.name = name
  if (rig) {
    const { joints, weights } = weigh(rig, pieces, skin)
    geometry.setAttribute('skinIndex', new BufferAttribute(joints, 4))
    geometry.setAttribute('skinWeight', new BufferAttribute(weights, 4))
    const { root, skeleton } = rig.skeleton()
    for (const bone of skeleton.bones) bone.position.multiplyScalar(scale)
    root.updateMatrixWorld(true)
    skeleton.calculateInverses()
    const mesh = new SkinnedMesh(geometry, material)
    mesh.name = name
    scene.add(root, mesh)
    mesh.bind(skeleton)
  } else {
    const mesh = new Mesh(geometry, material)
    mesh.name = name
    scene.add(mesh)
  }
  const bytes = (await new GLTFExporter().parseAsync(scene, { binary: true })) as ArrayBuffer

  // The pictures are added after: Three.js can only write them from a browser.
  const document = await io.readBinary(new Uint8Array(bytes))
  const picture = (kind: string, png: Buffer): Texture =>
    document.createTexture(`${name}-${kind}`).setImage(new Uint8Array(png)).setMimeType('image/png')
  const surface = picture('surface', sheets.surface)
  const painted = document.getRoot().listMaterials().find((one) => one.getName() === name)!
  painted
    .setBaseColorTexture(picture('color', sheets.color[0]!))
    .setNormalTexture(picture('normal', sheets.normal))
    .setMetallicRoughnessTexture(surface)
    .setOcclusionTexture(surface)
  if (sheets.glow) {
    const strength = document.createExtension(KHRMaterialsEmissiveStrength).createEmissiveStrength().setEmissiveStrength(1.8)
    painted
      .setEmissiveTexture(picture('glow', sheets.glow))
      .setEmissiveFactor([1, 1, 1])
      .setExtension('KHR_materials_emissive_strength', strength)
  }
  return write(document, name, model)
}

/**
 * Adds `name-far`: the same skin with few triangles, for the battles. It has the
 * same points and pictures, so that the change from one to the other is not seen.
 */
async function addFar(document: Document, triangles?: number): Promise<void> {
  await MeshoptSimplifier.ready
  const root = document.getRoot()
  const isFar = (name: string) => name.endsWith('-far') && !name.endsWith('-leaves-far')
  for (const old of [...root.listNodes(), ...root.listMeshes()]) if (isFar(old.getName())) old.dispose()
  if (triangles === 0) return
  const mesh = root.listMeshes().find((one) => !one.getName().includes('-leaves'))!
  const near = root.listNodes().find((node) => node.getMesh() === mesh)!
  // The exporter of Three.js gives the name to the node only.
  mesh.setName(near.getName())
  const [skin] = mesh.listPrimitives()
  const array = (name: string) => Float32Array.from(skin!.getAttribute(name)!.getArray()!)
  const index = Uint32Array.from(skin!.getIndices()!.getArray()!)
  const wanted = triangles ? triangles * 3 : Math.floor(index.length / 15) * 3
  const points = array('POSITION')
  const normals = array('NORMAL')
  let [few] = MeshoptSimplifier.simplifyWithAttributes(index, points, 3, normals, 3, [0.4, 0.4, 0.4], null, wanted, 1)
  // With a picture in many parts it stops too soon: then a seam may move, but it costs a lot.
  if (few.length > wanted * 1.1) {
    const uv = array('TEXCOORD_0')
    const both = new Float32Array((points.length / 3) * 5)
    for (let i = 0; i * 5 < both.length; i++) both.set([normals[i * 3]!, normals[i * 3 + 1]!, normals[i * 3 + 2]!, uv[i * 2]!, uv[i * 2 + 1]!], i * 5)
    ;[few] = MeshoptSimplifier.simplifyWithAttributes(index, points, 3, both, 5, [0.4, 0.4, 0.4, 400, 400], null, wanted, 1, ['Permissive'])
  }
  if (!few.length) throw new Error(`Nothing is left of ${near.getName()} from far`)
  const far = skin!.clone().setIndices(document.createAccessor().setType('SCALAR').setArray(few).setBuffer(root.listBuffers()[0]!))
  const name = `${near.getName()}-far`
  const node = document.createNode(name).setMesh(document.createMesh(name).addPrimitive(far)).setSkin(near.getSkin())
  root.listScenes()[0]!.addChild(node)
  console.log(`  ${few.length / 3} triangles from far`)
}

/** The same file with its movements, leaves and far skin made again: seconds, not minutes. */
export async function remakeMoves(file: Uint8Array, name: string, model: Model): Promise<Uint8Array> {
  return write(await io.readBinary(file), name, model)
}

async function write(document: Document, name: string, model: Model): Promise<Uint8Array> {
  addMoves(document, model)
  await addFar(document, model.far)
  addLeaves(document, name, model)
  await document.transform(resample(), prune({ keepLeaves: true, keepAttributes: true }))
  return io.writeBinary(document)
}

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
  addMoves(document, { rig: rig && (() => rig), scale })
  await document.transform(resample(), prune({ keepLeaves: true, keepAttributes: true }))
  return { bytes: await io.writeBinary(document), triangles: index.length / 3 }
}

function addMoves(document: Document, model: Pick<Model, 'body' | 'rig' | 'scale'>): void {
  const { scale = 1 } = model
  const root = document.getRoot()
  for (const old of root.listAnimations()) old.dispose()
  const buffer = root.listBuffers()[0]!
  const nodes = new Map(root.listNodes().map((node) => [node.getName(), node]))
  const paths = { quaternion: 'rotation', position: 'translation', scale: 'scale' } as const
  // Only the characters: a creature is sculpted with its own measures.
  const rig = rigOf(model)
  for (const [bone, by] of Object.entries(rig?.larger ?? {})) nodes.get(bone)!.setScale([by, by, by])
  for (const { name, tracks } of rig?.clips() ?? []) {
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
