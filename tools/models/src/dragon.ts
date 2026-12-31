import { Vector3 } from 'three'
import { RESTS } from '../sculptures/dragon-pose.js'
import { dragon as sculpture } from '../sculptures/dragon.js'
import { Creature, type Rest } from './creature.ts'
import { DRAGON_CLIPS } from './dragon-clips.ts'
import { gathered, slim, type Model } from './sculpted.ts'

/**
 * Vharok. Made three times smaller than it is: the shoulders are one metre tall
 * here. From above it is a head with horns between two wings.
 */

const dragonRig = () => new Creature({
  rests: RESTS as unknown as readonly Rest[],
  legs: {
    'fore.L': ['fore.1.L', 'fore.2.L', 'fore.3.L'], 'fore.R': ['fore.1.R', 'fore.2.R', 'fore.3.R'],
    'hind.L': ['hind.1.L', 'hind.2.L', 'hind.3.L', 'hind.4.L'], 'hind.R': ['hind.1.R', 'hind.2.R', 'hind.3.R', 'hind.4.R'],
  },
  late: {
    'neck.2': 0.03, 'neck.3': 0.06, 'tail.2': 0.06, 'tail.3': 0.12, 'tail.4': 0.18, 'tail.5': 0.24, 'tail.6': 0.3,
    'wing.2.L': 0.04, 'finger.1.L': 0.07, 'finger.2.L': 0.08, 'finger.3.L': 0.09, 'finger.4.L': 0.09,
    'tip.1.L': 0.14, 'tip.2.L': 0.15, 'tip.3.L': 0.16, 'tip.4.L': 0.16,
  },
  clips: DRAGON_CLIPS,
})

const TRIANGLES = 24_500

/** The bones that hold a point, with how much each of them does. */
type Follow = (at: readonly number[]) => readonly (readonly [bone: string, weight: number])[]

export function dragon(): Model {
  const rig = dragonRig()
  return {
    rig,
    build() {
      const group = sculpture()
      const follow = group.userData.follow as Follow
      const built = slim(gathered(group), TRIANGLES)
      const count = built.position.length / 3
      const [joints, weights] = [new Uint16Array(count * 4), new Float32Array(count * 4)]
      const at = new Vector3()
      for (let i = 0; i < count; i++) {
        at.fromArray(built.position, i * 3)
        const pulls = new Map<number, number>()
        for (const [name, weight] of follow(at.toArray())) {
          const bone = rig.names.indexOf(at.x < 0 ? name.replace(/\.L$/, '.R') : name)
          if (bone < 0) throw new Error(`No bone is called ${name}`)
          pulls.set(bone, (pulls.get(bone) ?? 0) + weight)
        }
        const most = [...pulls].sort(([, a], [, b]) => b - a).slice(0, 4)
        const sum = most.reduce((all, [, weight]) => all + weight, 0)
        most.forEach(([bone, weight], n) => {
          joints[i * 4 + n] = bone
          weights[i * 4 + n] = weight / sum
        })
      }
      return { ...built, joints, weights }
    },
  }
}
