import { Color, Group, Matrix4, SkinnedMesh, Sphere, type Vector3 } from 'three'
import { SIDE_COLORS, type Fighters, type Moment } from '../contracts'
import { FIELD, FLAG, STEPS, STRIDE, type BattleInfo, type Frame, type Point, type Side } from '../protocol'
import { Animator } from './animator'
import { dress, geometryOf, lookOf, type Figure, type Look } from './looks'
import { Marks } from './marks'
import { MATERIALS } from './materials'
import type { Models } from './models'
import { hasBlinked, pick, placeBetween, turnBetween, type Place } from './motion'
import { view } from './view'

/** Share of the turn made in a second, so that nobody flips around in a frame. */
const TURNING = 20
/** Tiles from the middle of the view beyond which the bones move every other frame. */
const FAR = 15
const FAR_EVERY = 2
const HIDDEN_EVERY = 8
/** Share of the health that a blow must take to be felt. */
const FELT = 0.04
/** How much of the last step counts in the measured speed. */
const FRESH = 0.35

interface Actor {
  look: Look
  figure: Figure
  group: Group
  animator: Animator
  /** Seconds not yet given to the animation. */
  owed: number
}

export function createFighters(info: BattleInfo, models: Models): Fighters {
  return new Company(info, models)
}

class Company implements Fighters {
  readonly root = new Group()
  private readonly actors: Actor[]
  private readonly places: Place[]
  private readonly dead: Uint8Array
  private readonly marks: Marks
  private readonly outline: SkinnedMesh
  private last: Frame | null = null
  private tick = 0
  private readonly between: Place = { x: 0, z: 0, yaw: 0 }
  private readonly sphere = new Sphere()

  constructor(private readonly info: BattleInfo, models: Models) {
    this.actors = info.fighters.map((fighter) => {
      const look = lookOf(fighter)
      const figure = dress(look, geometryOf(fighter, look, models), models)
      const group = new Group()
      group.scale.setScalar(look.scale)
      group.add(figure.root, figure.mesh)
      this.root.add(group)
      const animator = new Animator(figure.root, figure.grip, look.hold, look.shield === 'hand', models)
      return { look, figure, group, animator, owed: 0 }
    })
    this.places = info.fighters.map(() => ({ x: info.center[0], z: info.center[1], yaw: 0 }))
    this.dead = new Uint8Array(info.fighters.length)
    this.marks = new Marks(info, this.actors.map(({ look }) => look))
    this.root.add(this.marks.root)
    // Lent to who is aimed at, with the bones and the shape of that fighter.
    const first = this.actors[0]!.figure.mesh
    this.outline = new SkinnedMesh(first.geometry, MATERIALS.outline)
    this.outline.frustumCulled = false
    // Only to put it in order: without one it would be measured on every vertex.
    this.outline.boundingSphere = first.boundingSphere!.clone()
  }

  handle(frame: Frame): void {
    const { last, info } = this
    this.last = frame
    for (let id = 0; id < this.actors.length; id++) this.follow(id, last ?? frame, frame)

    for (const event of frame.events) {
      switch (event.type) {
        case 'attack':
          this.actors[event.who]?.animator.attack()
          break
        case 'cast':
          this.actors[event.who]?.animator.cast(info.spells[event.spell]!.targeting, event.time)
          break
        case 'released':
          this.actors[event.who]?.animator.release(info.spells[event.spell]!.targeting)
          break
        case 'interrupted':
          this.actors[event.who]?.animator.interrupt()
          break
        case 'damage': {
          const most = frame.fighters[event.target * STRIDE + FIELD.maxHealth]!
          if (event.amount > most * FELT) this.actors[event.target]?.animator.flinch()
          break
        }
        case 'absorbed':
          this.actors[event.target]?.animator.parry()
          break
        case 'shoved':
          this.actors[event.target]?.animator.shove()
          break
      }
    }
  }

  update({ previous, next, alpha, delta }: Moment): void {
    this.tick += 1
    const turning = 1 - Math.exp(-TURNING * delta)
    for (let id = 0; id < this.actors.length; id++) {
      const actor = this.actors[id]!
      const place = this.places[id]!
      // The rules may turn or move who is dead: the body stays where it fell.
      if (!this.dead[id]) {
        placeBetween(previous.fighters, next.fighters, id, alpha, this.between)
        place.x = this.between.x
        place.z = this.between.z
        place.yaw += turnBetween(place.yaw, this.between.yaw) * turning
        actor.group.position.set(place.x, 0, place.z)
        actor.group.rotation.y = place.yaw
      }
      if (actor.animator.isDone) continue
      actor.owed += delta
      if ((this.tick + id) % this.every(place) === 0) {
        actor.animator.update(actor.owed)
        actor.owed = 0
      }
    }
    this.marks.update(delta, this.places, this.dead, view.hasBlobs)
  }

  anchor(id: number, part: 'feet' | 'chest' | 'hand' | 'head', out: Vector3): Vector3 {
    const actor = this.actors[id]
    if (!actor) return out.set(this.info.center[0], 0, this.info.center[1])
    const { x, z } = this.places[id]!
    if (part === 'hand') {
      // The matrices of the last drawing would be one frame late.
      actor.figure.hand.updateWorldMatrix(true, false)
      return out.setFromMatrixPosition(actor.figure.hand.matrixWorld)
    }
    if (part === 'feet') return out.set(x, 0, z)
    const { height } = actor.look
    if (this.dead[id]) return out.set(x, 0.3, z)
    return out.set(x, part === 'head' ? height : height * 0.42, z)
  }

  nearest(at: Point, side: Side, within: number): number | null {
    if (!this.last) return null
    return pick(this.info.fighters, this.places, this.last.fighters, at[0], at[1], side, within)
  }

  highlight(id: number | null): void {
    this.outline.removeFromParent()
    const actor = id === null ? undefined : this.actors[id]
    if (id === null || !actor || this.dead[id]) return
    const { mesh } = actor.figure
    this.outline.geometry = mesh.geometry
    this.outline.bind(mesh.skeleton, NO_CHANGE)
    MATERIALS.outline.color.set(SIDE_COLORS[this.info.fighters[id]!.side]).lerp(WHITE, 0.55)
    actor.group.add(this.outline)
  }

  dispose(): void {
    this.outline.removeFromParent()
    for (const { figure, animator } of this.actors) {
      animator.dispose()
      figure.mesh.skeleton.dispose()
    }
    this.marks.dispose()
    // The geometries stay with the models, for the next battle.
  }

  /** What the last step says of a fighter: life, speed and direction. */
  private follow(id: number, last: Frame, { fighters, score }: Frame): void {
    const at = id * STRIDE
    const { animator, figure, group } = this.actors[id]!
    const place = this.places[id]!
    if (last.fighters === fighters) {
      // The first step: nobody comes from anywhere.
      place.x = fighters[at + FIELD.x]!
      place.z = fighters[at + FIELD.y]!
      place.yaw = Math.atan2(fighters[at + FIELD.facingX]!, fighters[at + FIELD.facingY]!)
      group.position.set(place.x, 0, place.z)
      group.rotation.y = place.yaw
    }

    const { going } = animator
    going.flags = fighters[at + FIELD.flags]!
    going.hasWon = score.winner === this.info.fighters[id]!.side
    const isDead = (going.flags & FLAG.dead) !== 0
    if (isDead !== (this.dead[id] === 1)) {
      this.dead[id] = isDead ? 1 : 0
      figure.mesh.material = isDead ? MATERIALS.fallen : MATERIALS.living
      if (isDead) {
        animator.die()
        if (this.outline.parent === group) this.outline.removeFromParent()
      } else {
        animator.revive()
      }
    }

    let x = 0
    let z = 0
    if (!hasBlinked(last.fighters, fighters, id)) {
      x = (fighters[at + FIELD.x]! - last.fighters[at + FIELD.x]!) * STEPS
      z = (fighters[at + FIELD.y]! - last.fighters[at + FIELD.y]!) * STEPS
    }
    const speed = Math.hypot(x, z)
    going.speed += (speed - going.speed) * FRESH
    if (speed < 0.01) return
    const lookX = fighters[at + FIELD.facingX]!
    const lookZ = fighters[at + FIELD.facingY]!
    going.along = (x * lookX + z * lookZ) / speed
    // The left of who looks along +z is +x.
    going.across = (x * lookZ - z * lookX) / speed
  }

  /** Frames between two movements of the bones. */
  private every({ x, z }: Place): number {
    this.sphere.center.set(x, 1, z)
    this.sphere.radius = 2.5
    if (!view.frustum.intersectsSphere(this.sphere)) return HIDDEN_EVERY
    return Math.hypot(x - view.x, z - view.z) > FAR ? FAR_EVERY : 1
  }
}

const NO_CHANGE = new Matrix4()
const WHITE = new Color(0xffffff)
