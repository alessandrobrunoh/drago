import * as T from 'three'
import { maple } from './maple.js'
import { Statue, dice, shape } from './sculpt.js'
import { stone } from './stone.js'

// Keep vegetation in broken banks rather than scattering it across the fight.
export function outskirts() {
  const group = new T.Group()
  const random = T.MathUtils.seededRandom
  const tree = maple(98)
  tree.position.set(7, 0, 1.8)
  tree.rotation.y = 2.2
  tree.scale.setScalar(1.14)
  group.add(tree)
  random(91)
  const banks = [[-5.7,-3.3],[-4.7,-4.2],[-7,1.2],[-6,1.7],[-8,4],
    [7,1.8],[5.8,1.6],[7.6,3],[4,5.9],[-3.4,6],[-1.3,-6]]
  const chip = dice(5)
  const rocks = Array.from({length: 4}, () => {
    const statue = new Statue()
    stone(statue, chip, 0, 0, 1)
    const some = new T.InstancedMesh(shape(statue.bags.rocks), new T.MeshStandardMaterial({vertexColors:true, roughness:.88}), banks.length*4)
    some.name = 'rocks'
    some.castShadow = some.receiveShadow = true
    return some
  })
  const pose = new T.Object3D()
  const blades = [], colors = []
  let count = 0
  for (const [cx, cz] of banks) {
    for (let i = 0; i < 16; i++) {
      const r = (.44 + random()*.24)/(1+i*.7)
      const x = cx + (random()-.5)*2.5
      const z = cz + (random()-.5)*1.6
      pose.position.set(x, 0, z)
      pose.rotation.set(random()*.45, random()*6, random()*.35)
      pose.scale.set(r, r*(.6+random()*.4), r*.84)
      pose.updateMatrix()
      const [some, place] = [rocks[count%4], Math.floor(count++/4)]
      some.setMatrixAt(place, pose.matrix)
      some.setColorAt(place, new T.Color(0xfff0e4).multiplyScalar(.7+random()*.5))

      // Fold each leaf down its spine, with a warmer dry tip.
      for (let j = 0; j < 11; j++) {
        const a = random()*Math.PI*2
        const u = Math.cos(a), v = Math.sin(a)
        const h = .12+random()*.32
        const root = [x+.32, -.02, z]
        const mid = [root[0]+u*h*.42, h*.71, z+v*h*.42]
        const tip = [root[0]+u*h, h*.84, z+v*h]
        for (const side of [-.21,.21]) {
          const edge = [mid[0]-v*h*side, mid[1]*.83, mid[2]+u*h*side]
          blades.push(...root,...mid,...edge,...edge,...mid,...tip)
          const shade = random()*.4+.6
          for (const tint of [0x402631,0x948336,0x74602c,0x74602c,0x948336,0xdeb560])
            colors.push(...new T.Color(tint).multiplyScalar(shade).toArray())
        }
      }
    }
  }
  const grass = new T.BufferGeometry()
  grass.setAttribute('position', new T.Float32BufferAttribute(blades, 3))
  grass.setAttribute('color', new T.Float32BufferAttribute(colors, 3))
  grass.computeVertexNormals()
  const tufts = new T.Mesh(grass, new T.MeshLambertMaterial({vertexColors:true, side:T.DoubleSide}))
  tufts.name = 'tufts'
  tufts.receiveShadow = true
  group.add(...rocks, tufts)
  return group
}
