import { Vector3, type Matrix4 } from 'three'
import type { Point, Rest } from './creature.ts'
import { sheet, trail, type Dye, type Knot, type Toy } from './toy.ts'

type Flat = readonly [x: number, z: number]

/** The wing of a dragon, seen from above: x goes out of the body and z to the front. */
export interface Plan {
  elbow: Flat
  wrist: Flat
  /** The ends of the fingers, from the first to the one near the body. */
  tips: readonly Flat[]
  /** Where the skin of the wing ends on the side of the body. */
  root: Flat
  /** How much the wing bends towards the ground at its border, in metres. */
  arch: number
  /** How thick the arm is. */
  arm: number
}

export interface WingLook {
  hide: Dye
  skin: Dye
  claw: Dye
}

const between = (a: Flat, b: Flat, t: number): Flat => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]

/** Bones, skin and fingers of a pair of wings. */
export class Wings {
  private readonly plan: Plan
  private readonly frame: Matrix4
  private readonly reach: number

  constructor(plan: Plan, frame: Matrix4) {
    this.plan = plan
    this.frame = frame
    this.reach = Math.max(...plan.tips.map((tip) => this.far(...tip)))
  }

  private far(x: number, z: number): number {
    return Math.hypot(x - this.plan.wrist[0], z - this.plan.wrist[1])
  }

  /** The skin is high near the arm, and falls towards its border. */
  private point([x, z]: Flat): Point {
    const far = this.far(x, z) / this.reach
    return new Vector3(x, -this.plan.arch * far * far * 0.9, z).applyMatrix4(this.frame).toArray()
  }

  /** `wing.1` and `wing.2` are the arm; each finger has two bones, `finger.N` and `tip.N`. */
  rests(parent: string): Rest[] {
    const { elbow, wrist, tips } = this.plan
    const middle = (tip: Flat) => this.point(between(wrist, tip, 0.52))
    return [
      ['wing.1.L', parent, this.point([0, 0])],
      ['wing.2.L', 'wing.1.L', this.point(elbow), this.point(wrist)],
      ...tips.flatMap((tip, i): Rest[] => [
        [`finger.${i + 1}.L`, 'wing.2.L', this.point(wrist), middle(tip)],
        [`tip.${i + 1}.L`, `finger.${i + 1}.L`, middle(tip), this.point(tip)],
      ]),
    ]
  }

  /** Where a sculpture of the left wing has its joints. */
  drawn(): { arm: Point[]; fingers: [middle: Point, tip: Point][]; root: Point } {
    const { elbow, wrist, tips, root } = this.plan
    return {
      arm: [[0, 0] as const, elbow, wrist].map((at) => this.point(at)),
      fingers: tips.map((tip) => [this.point(between(wrist, tip, 0.52)), this.point(tip)]),
      root: this.point(root),
    }
  }

  /** The border of the skin, with a deep arc between each finger and the next. */
  private border(): Flat[] {
    const { elbow, wrist, tips, root } = this.plan
    const points: Flat[] = []
    ;[...tips, root].forEach((tip, i, all) => {
      points.push(tip)
      const next = all[i + 1]
      if (!next) return
      const pull = between(between(tip, next, 0.5), wrist, 0.45)
      for (const t of [0.3, 0.7]) points.push(between(between(tip, pull, t), between(pull, next, t), t))
    })
    return [...points, [0, 0], elbow]
  }

  put(toy: Toy, anchors: readonly string[], { hide, skin, claw }: WingLook): void {
    const { elbow, wrist, tips, arm } = this.plan
    const border = this.border()
    const fingers = tips.map((_, i) => [`finger.${i + 1}.L`, `tip.${i + 1}.L`] as const)
    const knot = (at: Flat, r: number): Knot => [...this.point(at), r]
    const last = border.length - 1
    toy.pair(sheet((u, t) => this.point(between(wrist, border[Math.round(((u + 1) / 2) * last)]!, 0.03 + 0.97 * t)), last, 3, 0.02), skin, {
      on: [...anchors, 'wing.1.L', 'wing.2.L', ...fingers.flat()],
    })
    toy.pair(trail([knot([0, 0], arm * 1.5), knot(elbow, arm), knot(wrist, arm * 0.95)], { sides: 6 }), hide, { on: [...anchors, 'wing.1.L', 'wing.2.L'] })
    tips.forEach((tip, i) => {
      const thick = arm * (0.62 - i * 0.07)
      // It bends where the rows of the skin do, or it would sink into it.
      const bends = [[0.03, 1], [0.35, 0.85], [0.68, 0.62], [1.05, 0.02]] as const
      toy.pair(trail(bends.map(([t, r]) => knot(between(wrist, tip, t), thick * r)), { sides: 4 }), hide, { on: ['wing.2.L', ...fingers[i]!] })
    })
    // A hook on the wrist, the highest point of the wing.
    const [x, y, z] = this.point(wrist)
    toy.pair(trail([[x, y, z, arm * 0.9], [x + arm * 0.4, y + arm * 1.5, z + arm * 1.3, arm * 0.6], [x + arm * 0.2, y + arm * 3, z + arm * 3, 0.002]], { sides: 6 }), claw, { on: 'wing.2.L' })
  }
}
