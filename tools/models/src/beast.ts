import { Matrix4, type BufferGeometry } from 'three'
import type { Creature } from './creature.ts'
import { IVORY } from './heroes.ts'
import { ball, plate, put, spike, Toy, trail, type Dye, type Knot, type Place, type Point } from './toy.ts'

/** A toy with a part made larger than its skeleton says: heads, as a rule. */
export class Grown extends Toy {
  private grow: Matrix4 | undefined

  /** All that `draw` puts is `by` times larger, around a point that stays where it is. */
  larger(by: number, [x, y, z]: Point, draw: () => void): this {
    this.grow = put([x * (1 - by), y * (1 - by), z * (1 - by)], [0, 0, 0], by)
    draw()
    this.grow = undefined
    return this
  }

  override put(shape: BufferGeometry, dye: Dye, place: Place = {}): this {
    if (!this.grow) return super.put(shape, dye, place)
    const { at = [] } = place
    return super.put(shape, dye, { ...place, at: [this.grow, ...(Array.isArray(at) ? at as readonly Matrix4[] : [at as Matrix4])] })
  }
}

/** What the bodies on four legs have in common. */
export class Beast extends Grown {
  readonly bones: Creature

  /** `tall` is the height where the light is full. */
  constructor(bones: Creature, line: number, tall: number) {
    super({
      rig: bones, line,
      shade: ({ y }) => {
        const t = Math.max(0, Math.min(1, y / tall))
        return 0.74 + 0.32 * t * t * (3 - 2 * t)
      },
    })
    this.bones = bones
  }

  /** The bones of both `fore` or both `hind` legs, from the body to the ankle, with how thick each is. */
  leg(name: 'fore' | 'hind', thick: readonly number[], dye: Dye): this {
    const names = thick.map((_, i) => `${name}.${i + 1}.L`)
    const knots = names.map((bone, i): Knot => [...this.bones.rest(bone).toArray(), thick[i]!])
    // It begins inside the body, with a round shoulder.
    const [x, y, z, r] = knots[0]!
    const first: Knot = [x * 0.55, y + r * 0.75, z, r * 0.5]
    return this.pair(trail([first, ...knots], { sides: 7 }), dye, { on: [name === 'fore' ? 'chest' : 'hips', ...names] })
  }

  /** A paw larger than it needs, with three nails. */
  paw(bone: string, size: number, dye: Dye, nail: Dye = IVORY): this {
    const [x, , z] = this.bones.rest(bone).toArray()
    this.pair(ball(size, size * 0.66, size * 1.25, 7), dye, { at: put([x, size * 0.64, z + size * 0.45]), on: bone })
    for (const side of [-1, 0, 1]) {
      this.pair(spike(size * 0.2, size * 0.62, 4), nail, { at: put([x + side * size * 0.52, size * 0.42, z + size * (1.5 - 0.2 * Math.abs(side))], [104, side * 18, 0]), on: bone, isBare: true })
    }
    return this
  }

  /** A fin that stands along the back at `[y, z]`, with its point to the tail. */
  fin([y, z]: readonly [number, number], tall: number, dye: Dye, on: string | readonly string[], lean = 0): this {
    return this.put(plate([[-tall * 0.5, -tall * 0.25], [tall * 0.5, -tall * 0.25], [tall * 0.1, tall * 0.55], [-tall * 0.5, tall]], tall * 0.28, { cut: tall * 0.1 }), dye, { at: [put([0, y, z], [lean, 0, 0]), put([0, 0, 0], [0, -90, 0])], on })
  }
}
