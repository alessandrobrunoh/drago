import { Matrix4, Vector3 } from 'three'
import { fang, mirrored } from './anatomy.ts'
import type { Point, Rest } from './creature.ts'
import { membrane } from './hides.ts'
import type { Tones } from './materials.ts'
import { endOf, type Side } from './parts.ts'
import type { Material, Piece } from './sculpture.ts'
import { hypot, Solid, trail } from './solid.ts'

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
  hide: Material
  claw: Material
  skin?: Tones
}

/** Bones, skin and fingers of a pair of wings. */
export class Wings {
  private readonly plan: Plan
  private readonly frame: Matrix4
  private readonly reach: number
  private readonly angles: readonly number[]

  constructor(plan: Plan, frame: Matrix4) {
    this.plan = plan
    this.frame = frame
    this.reach = Math.max(...plan.tips.map((tip) => this.far(...tip)))
    this.angles = [...plan.tips, plan.root].map((tip) => this.ray(...tip))
  }

  private far(x: number, z: number): number {
    return hypot(x - this.plan.wrist[0], z - this.plan.wrist[1])
  }

  /** 0 straight out of the body, growing towards the back and then the body. */
  private ray(x: number, z: number): number {
    const angle = Math.atan2(this.plan.wrist[1] - z, x - this.plan.wrist[0])
    return angle < -1.2 ? angle + Math.PI * 2 : angle
  }

  /** The skin is high near the arm, and swollen between two fingers. */
  private high(x: number, z: number): number {
    const far = this.far(x, z) / this.reach
    const angle = this.ray(x, z)
    let swollen = 0
    for (let i = 0; i + 1 < this.angles.length; i++) {
      const [a, b] = [this.angles[i]!, this.angles[i + 1]!]
      if (angle <= a || angle >= b) continue
      swollen = Math.sin((Math.PI * (angle - a)) / (b - a)) ** 2 * Math.min(1, far * 1.4)
    }
    return this.plan.arch * (0.18 * swollen - far * far * 0.9)
  }

  private point([x, z]: Flat): Point {
    return new Vector3(x, this.high(x, z), z).applyMatrix4(this.frame).toArray()
  }

  private middle([x, z]: Flat): Flat {
    const { wrist } = this.plan
    return [wrist[0] + (x - wrist[0]) * 0.52, wrist[1] + (z - wrist[1]) * 0.52]
  }

  /** `wing.1` and `wing.2` are the arm; each finger has two bones, `finger.N` and `tip.N`. */
  rests(parent: string): Rest[] {
    const { elbow, wrist, tips } = this.plan
    return [
      ['wing.1.L', parent, this.point([0, 0])],
      ['wing.2.L', 'wing.1.L', this.point(elbow), this.point(wrist)],
      ...tips.flatMap((tip, i): Rest[] => [
        [`finger.${i + 1}.L`, 'wing.2.L', this.point(wrist), this.point(this.middle(tip))],
        [`tip.${i + 1}.L`, `finger.${i + 1}.L`, this.point(this.middle(tip)), this.point(tip)],
      ]),
    ]
  }

  /** The border of the skin, with an arc between each finger and the next. */
  private border(): Flat[] {
    const { elbow, wrist, tips, root } = this.plan
    const points: Flat[] = [[0, 0.02], [elbow[0], elbow[1] + 0.01], wrist]
    ;[...tips, root].forEach((tip, i, all) => {
      points.push(tip)
      const next = all[i + 1]
      if (!next) return
      const pull = 0.3
      const [cx, cz] = [(tip[0] + next[0]) / 2, (tip[1] + next[1]) / 2]
      const c: Flat = [cx + (wrist[0] - cx) * pull * 1.3, cz + (wrist[1] - cz) * pull * 1.3]
      for (let k = 1; k < 7; k++) {
        const t = k / 7
        const [p, q, r] = [(1 - t) ** 2, 2 * t * (1 - t), t * t]
        points.push([tip[0] * p + c[0] * q + next[0] * r, tip[1] * p + c[1] * q + next[1] * r])
      }
    })
    return points
  }

  put(body: Piece, side: Side, anchors: readonly string[], look: WingLook): void {
    const { elbow, wrist, tips, arm } = this.plan
    const end = endOf(side)
    const frame = mirrored(side, this.frame)
    const border = this.border()
    const line = Float64Array.from(border.flat())
    const thick = 0.0085
    const [mx, mz] = [wrist[0] * 0.95, wrist[1] - this.reach * 0.35]
    const skin = new Solid((x, y, z) => {
      const up = Math.abs(y - this.high(x, z)) * 0.72
      // Far above or below, nobody asks where the border is.
      if (up > 0.25) return up - thick
      const d = polygon(line, x, z)
      return d > 0 ? hypot(d * 0.9, up) - thick : Math.max(up - thick, d)
    }, Math.max(...border.map(([x, z]) => hypot(x - mx, z - mz))) + this.plan.arch, mx, -this.plan.arch * 0.3, mz)
    const bones = ['wing.1', 'wing.2', ...tips.flatMap((_, i) => [`finger.${i + 1}`, `tip.${i + 1}`])].map((name) => `${name}.${end}`)
    body.put(skin, membrane((x, z) => this.far(x, z) / this.reach, (x, z) => this.ray(x, z), look.skin), [...anchors, ...bones], frame)

    const at = ([x, z]: Flat, r: number): [number, number, number, number] => [x, this.high(x, z), z, r]
    const between = (a: Flat, b: Flat, t: number): Flat => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    body.put(
      trail([at([0, 0], arm * 1.25), at(between([0, 0], elbow, 0.45), arm * 1.15), at(elbow, arm * 0.72), at(between(elbow, wrist, 0.35), arm * 0.86), at(wrist, arm * 0.62)], arm * 0.6),
      look.hide, [...anchors, bones[0]!, bones[1]!], frame,
    )
    tips.forEach((tip, i) => {
      const thin = 1 - i * 0.1
      const steps = [0, 0.18, 0.36, 0.52, 0.7, 0.86, 1]
      body.put(
        trail(steps.map((t) => at(between(wrist, tip, t), arm * thin * (0.5 - 0.36 * t + (t === 0.52 ? 0.07 : 0)))), 0.01),
        look.hide, [bones[1]!, bones[2 + i * 2]!, bones[3 + i * 2]!], frame,
      )
      // A nail beyond the border.
      const [x, , z] = at(tip, 0)
      const out = between(wrist, tip, 1.07)
      body.put(fang([x, this.high(...tip), z], [out[0], this.high(...tip) - arm * 0.3, out[1]], arm * 0.2), look.claw, bones[3 + i * 2]!, frame)
    })
    const [wx, wy, wz] = at(wrist, 0)
    body.put(
      trail([[wx, wy, wz, arm * 0.42], [wx + arm * 0.5, wy + arm * 0.9, wz + arm * 1.5, arm * 0.28], [wx + arm * 1.4, wy + arm * 0.9, wz + arm * 2.6, arm * 0.04]], 0.01),
      look.claw, bones[1]!, frame,
    )
  }
}

/** Distance from the border of a drawing on the ground: negative inside. */
function polygon(points: Float64Array, x: number, z: number): number {
  let best = 1e9
  let isIn = false
  // No small arrays here: this runs millions of times.
  for (let i = 0, j = points.length - 2; i < points.length; j = i, i += 2) {
    const ax = points[i]!
    const az = points[i + 1]!
    const bz = points[j + 1]!
    const ex = points[j]! - ax
    const ez = bz - az
    const wx = x - ax
    const wz = z - az
    const t = Math.max(0, Math.min(1, (wx * ex + wz * ez) / (ex * ex + ez * ez)))
    const dx = wx - ex * t
    const dz = wz - ez * t
    best = Math.min(best, dx * dx + dz * dz)
    if (az > z !== bz > z && x < (ex * (z - az)) / ez + ax) isIn = !isIn
  }
  return Math.sqrt(best) * (isIn ? -1 : 1)
}
