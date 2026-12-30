/** What the hero is about to cast, before it is decided. */

import { FIELD, STRIDE, type Point } from '../protocol'
import { emptyAim, placeAim } from './aim'
import { areaOf, KIND } from './area'
import type { Kit } from './kit'
import { STYLE } from './layers/warnings'
import { emptyPlace } from './place'
import type { Style } from './spells'

type Aim = { spell: number; from: Point; at: Point; second: Point | null }

const STRENGTH = 0.85
/** Radius of the ring on a single character, or where a jump ends. */
const SINGLE = 0.6
/** Half width of the line that shows a jump. */
const THIN = 0.12

export class Preview {
  private spell = -1
  private readonly from: Point = [0, 0]
  private readonly at: Point = [0, 0]
  private readonly second: Point = [0, 0]
  private hasSecond = false
  private readonly facing: Point = [1, 0]
  private readonly aimed = emptyAim()
  private readonly place = emptyPlace()

  constructor(private readonly kit: Kit, private readonly styles: readonly Style[], private readonly hero: number | null) {}

  set(aim: Aim | null): void {
    this.spell = aim?.spell ?? -1
    if (!aim) return
    copy(aim.from, this.from)
    copy(aim.at, this.at)
    this.hasSecond = aim.second !== null
    if (aim.second) copy(aim.second, this.second)
  }

  draw(numbers: Float32Array): void {
    const style = this.styles[this.spell]
    if (!style || this.hero === null) return
    const { kit, from, at, place, aimed, facing } = this
    const { info, color } = style
    facing[0] = numbers[this.hero * STRIDE + FIELD.facingX]!
    facing[1] = numbers[this.hero * STRIDE + FIELD.facingY]!
    if (info.range > 0 && info.targeting !== 'caster') {
      kit.warnings.circle(STYLE.range, from[0], from[1], info.range, color, 0.6)
    }
    placeAim(info, from, facing, at, this.hasSecond ? this.second : null, aimed)
    if (!areaOf(info.shape, place.area)) {
      kit.warnings.circle(STYLE.aimed, aimed.x, aimed.z, SINGLE, color, STRENGTH)
      if (info.targeting !== 'direction' || info.range <= 0) return
      // A jump that hits nobody: its way is all there is to see.
      place.area.kind = KIND.line
      place.area.a = info.range
      place.area.b = THIN
      place.x = from[0]
      place.z = from[1]
    } else {
      place.x = aimed.x
      place.z = aimed.z
    }
    place.dirX = aimed.dirX
    place.dirZ = aimed.dirZ
    kit.warnings.put(STYLE.aimed, place, color, STRENGTH)
  }
}

function copy(from: Point, to: Point): void {
  to[0] = from[0]
  to[1] = from[1]
}
