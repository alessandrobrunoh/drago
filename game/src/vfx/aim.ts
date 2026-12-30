/** Where the area of a spell would fall, before it is cast. */

import type { Point, SpellInfo } from '../protocol'

export interface Aimed {
  x: number
  z: number
  dirX: number
  dirZ: number
}

export const emptyAim = (): Aimed => ({ x: 0, z: 0, dirX: 1, dirZ: 0 })

/**
 * Tiles ahead of the caster at which an area starts. The page is not told, so
 * those of the weapons are repeated here. `cast` and `step` have the real place.
 */
const AHEAD: Partial<Record<string, number>> = { runic_barrier: 1 }
/** It jumps back and strikes forward: the area stays where the jump began. */
const JUMPS_BACK = 'runic_backflip'

type Aiming = Pick<SpellInfo, 'key' | 'targeting' | 'range' | 'shape'>

/** The same choices as `lock_aim` and `step_area` of the rules. */
export function placeAim(spell: Aiming, from: Point, facing: Point, at: Point, second: Point | null, out: Aimed): Aimed {
  const { key, targeting, range, shape } = spell
  let x = at[0] - from[0]
  let z = at[1] - from[1]
  const away = Math.hypot(x, z)
  if (away > 0.001 && key !== JUMPS_BACK) {
    out.dirX = x / away
    out.dirZ = z / away
  } else {
    out.dirX = facing[0]
    out.dirZ = facing[1]
  }

  if (targeting === 'ground' || targeting === 'twoPoints') {
    const share = away > range ? range / away : 1
    x = from[0] + x * share
    z = from[1] + z * share
    if (targeting === 'twoPoints' && second) {
      const [turnX, turnZ] = [second[0] - at[0], second[1] - at[1]]
      const long = Math.hypot(turnX, turnZ)
      if (long > 0.001) {
        out.dirX = turnX / long
        out.dirZ = turnZ / long
      }
    }
  } else if (targeting === 'enemy' || targeting === 'ally') {
    x = at[0]
    z = at[1]
  } else {
    // For who dashes the range is its way, and the blow falls where it ends. A
    // line covers the way itself, and what flies has a shape as long as it.
    const isWay = shape.kind === 'line' || (shape.kind === 'cone' && shape.length === range)
    const moves = targeting === 'direction' && !isWay && key !== JUMPS_BACK
    const ahead = (moves ? range : 0) + (AHEAD[key] ?? 0)
    x = from[0] + out.dirX * ahead
    z = from[1] + out.dirZ * ahead
  }
  out.x = x
  out.z = z
  return out
}
