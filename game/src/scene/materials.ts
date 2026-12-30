import { BackSide, Color, DoubleSide, MeshBasicMaterial, MeshLambertMaterial } from 'three'

/** Colours from the vertices, and light of its own where `glow` asks for it. */
function painted(tint: number): MeshLambertMaterial {
  const material = new MeshLambertMaterial({ vertexColors: true, color: tint, side: DoubleSide })
  material.onBeforeCompile = (shader) => {
    shader.vertexShader = shader.vertexShader
      .replace('#include <common>', '#include <common>\nattribute float glow;\nvarying float vGlow;')
      .replace('#include <begin_vertex>', '#include <begin_vertex>\nvGlow = glow;')
    shader.fragmentShader = shader.fragmentShader
      .replace('#include <common>', '#include <common>\nvarying float vGlow;')
      .replace(
        '#include <emissivemap_fragment>',
        '#include <emissivemap_fragment>\ntotalEmissiveRadiance += diffuseColor.rgb * vGlow;',
      )
  }
  material.customProgramCacheKey = () => 'painted'
  return material
}

/** Tiles that the outline sticks out, in the measure of the models. */
const OUTLINE = '0.05'

function outline(): MeshBasicMaterial {
  const material = new MeshBasicMaterial({ side: BackSide, color: new Color(0xffffff) })
  material.onBeforeCompile = (shader) => {
    shader.vertexShader = shader.vertexShader.replace(
      '#include <begin_vertex>',
      `vec3 transformed = position + normal * ${OUTLINE};`,
    )
  }
  material.customProgramCacheKey = () => 'outline'
  return material
}

/** Made once, and shared by every battle. */
export const MATERIALS = {
  living: painted(0xffffff),
  /** The fallen are darker, so that the living stand out. */
  fallen: painted(0x77706c),
  scenery: painted(0xffffff),
  outline: outline(),
}
