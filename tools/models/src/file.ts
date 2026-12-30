import { NodeIO, type Texture } from '@gltf-transform/core'
import { KHRMaterialsEmissiveStrength } from '@gltf-transform/extensions'
import { prune, resample } from '@gltf-transform/functions'
import {
  BufferAttribute, BufferGeometry, Mesh, MeshStandardMaterial, Scene, SkinnedMesh, Vector3, type AnimationClip,
} from 'three'
import { GLTFExporter } from 'three/addons/exporters/GLTFExporter.js'
import type { Sheets } from './bake.ts'
import { makeClips } from './clips.ts'
import { BONES, makeSkeleton, segment } from './human.ts'
import type { Skin } from './mesh.ts'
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

/** How much each vertex follows its bones: four at most. */
function weigh(pieces: readonly Piece[], skin: Skin): { joints: Uint16Array; weights: Float32Array } {
  const count = skin.position.length / 3
  const [joints, weights] = [new Uint16Array(count * 4), new Float32Array(count * 4)]
  const fields = pieces.map(({ shapes }) => new Field(shapes))
  const ends = new Map(BONES.filter((name) => name !== 'weapon').map((name) => [name, segment(name)]))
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
      return { bone: BONES.indexOf(name), pull: 1 / (a.clone().addScaledVector(line, t).distanceTo(at) + 0.012) ** 5 }
    }).sort((a, b) => b.pull - a.pull).slice(0, 4)
    const sum = pulls.reduce((all, { pull }) => all + pull, 0)
    pulls.forEach(({ bone, pull }, i) => {
      joints[v * 4 + i] = bone
      weights[v * 4 + i] = pull / sum
    })
  }
  return { joints, weights }
}

/** Builds the model with Three.js and gives back the bytes of a GLB. */
export async function makeFile(name: string, pieces: readonly Piece[], skin: Skin, tangent: Float32Array, sheets: Sheets, isHuman: boolean): Promise<Uint8Array> {
  const geometry = new BufferGeometry()
  geometry.setAttribute('position', new BufferAttribute(skin.position, 3))
  geometry.setAttribute('normal', new BufferAttribute(skin.normal, 3))
  geometry.setAttribute('tangent', new BufferAttribute(tangent, 4))
  geometry.setAttribute('uv', new BufferAttribute(skin.uv, 2))
  geometry.setIndex(new BufferAttribute(skin.index, 1))
  const material = new MeshStandardMaterial({ name, metalness: 1, roughness: 1 })

  const scene = new Scene()
  scene.name = name
  let animations: AnimationClip[] = []
  if (isHuman) {
    const { joints, weights } = weigh(pieces, skin)
    geometry.setAttribute('skinIndex', new BufferAttribute(joints, 4))
    geometry.setAttribute('skinWeight', new BufferAttribute(weights, 4))
    const { root, skeleton, bones } = makeSkeleton()
    const mesh = new SkinnedMesh(geometry, material)
    mesh.name = name
    scene.add(root, mesh)
    mesh.bind(skeleton)
    animations = makeClips(bones)
  } else {
    const mesh = new Mesh(geometry, material)
    mesh.name = name
    scene.add(mesh)
  }
  const bytes = (await new GLTFExporter().parseAsync(scene, { binary: true, animations })) as ArrayBuffer

  // The pictures are added after: Three.js can only write them from a browser.
  const io = new NodeIO().registerExtensions([KHRMaterialsEmissiveStrength])
  const document = await io.readBinary(new Uint8Array(bytes))
  const picture = (kind: string, png: Buffer): Texture =>
    document.createTexture(`${name}-${kind}`).setImage(new Uint8Array(png)).setMimeType('image/png')
  const surface = picture('surface', sheets.surface)
  const strength = document.createExtension(KHRMaterialsEmissiveStrength).createEmissiveStrength().setEmissiveStrength(1.8)
  document.getRoot().listMaterials()[0]!
    .setBaseColorTexture(picture('color', sheets.color[0]!))
    .setNormalTexture(picture('normal', sheets.normal))
    .setMetallicRoughnessTexture(surface)
    .setOcclusionTexture(surface)
    .setEmissiveTexture(picture('glow', sheets.glow))
    .setEmissiveFactor([1, 1, 1])
    .setExtension('KHR_materials_emissive_strength', strength)
  await document.transform(resample(), prune({ keepLeaves: true, keepAttributes: true }))
  return io.writeBinary(document)
}
