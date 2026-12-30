/**
 * What each part of the drawing offers to the others. `main.ts` joins them, and
 * no part imports another one directly.
 */

import type { Object3D, PerspectiveCamera, Scene, Vector3 } from 'three'
import type { BattleInfo, BattleOptions, Frame, FighterScore, Point, RuneKey, Side, Slot } from './protocol'

export const RUNE_COLORS: Record<RuneKey, number> = {
  fire: 0xff7926,
  stone: 0xd19c60,
  holy: 0xffda38,
  arcane: 0xa56bff,
}
export const SIDE_COLORS: Record<Side, number> = { 0: 0x3fa7ff, 1: 0xff4a4a }

/** Two steps of the rules, and how far the drawing is between them. */
export interface Moment {
  previous: Frame
  next: Frame
  /** From 0, the previous one, to 1. */
  alpha: number
  /** Seconds since the last drawing. */
  delta: number
}

/** `scene/`: renderer, light, ground, camera. Made once for the whole visit. */
export interface Stage {
  readonly scene: Scene
  readonly camera: PerspectiveCamera
  /** Builds the field of a battle, in place of the one before. */
  setField(info: BattleInfo): void
  /** The camera stays on this point of the ground, smoothly. */
  follow(x: number, y: number, delta: number): void
  zoom(steps: number): void
  /** From 0 to 1. Weaker shakes do not add up with a stronger one. */
  shake(strength: number): void
  /** Tile under a point of the window, in pixels. */
  groundAt(clientX: number, clientY: number): Point | null
  /** Pixels of a point of the world, or `null` behind the camera. */
  toScreen(point: Vector3): { x: number; y: number } | null
  render(): void
  readonly stats: { drawCalls: number; triangles: number }
}

/** `scene/`: the fighters, with weapons, animations and rings. */
export interface Fighters {
  readonly root: Object3D
  update(moment: Moment): void
  /** Plays what the events of a step ask for: attacks, casts, blows, deaths. */
  handle(frame: Frame): void
  /** Where a fighter is drawn now. The ground for `feet`. */
  anchor(id: number, part: 'feet' | 'chest' | 'hand' | 'head', out: Vector3): Vector3
  /** The fighter nearest to a tile, on a side, within this distance. */
  nearest(at: Point, side: Side, within: number): number | null
  /** The outline of who is aimed at. */
  highlight(id: number | null): void
  dispose(): void
}

/** `vfx/`: warnings, missiles, zones, blows and statuses. */
export interface Effects {
  readonly root: Object3D
  handle(frame: Frame): void
  update(moment: Moment): void
  /** Preview of the spell being aimed by the hero, or none. */
  preview(aim: { spell: number; from: Point; at: Point; second: Point | null } | null): void
  dispose(): void
}

export interface EffectsContext {
  info: BattleInfo
  scene: Scene
  camera: PerspectiveCamera
  anchor: Fighters['anchor']
  /** Asks the camera to shake for a blow at this tile. */
  shakeAt(at: Point, strength: number): void
}

/** `hud/`: everything written over the scene, in HTML. */
export interface Hud {
  /** Asks who one wants to be. Solved when the player starts. */
  choose(): Promise<BattleOptions>
  loading(text: string | null): void
  start(info: BattleInfo): void
  handle(frame: Frame): void
  update(moment: Moment): void
  /** The key that waits for a click on the ground, or none. */
  aiming(slot: Slot | null): void
  setTarget(id: number | null): void
  /** The table at the end. Solved with what the player wants next. */
  finish(frame: Frame, scores: FighterScore[]): Promise<'again' | 'menu'>
  readonly settings: HudSettings
}

export interface HudSettings {
  shakes: boolean
  /** Casts at once where the mouse is, without a second click. */
  quickCast: boolean
  numbers: boolean
}

export interface HudContext {
  toScreen: Stage['toScreen']
  anchor(id: number, part: 'feet' | 'chest' | 'hand' | 'head', out: Vector3): Vector3
  /** A click on a key of the bar. */
  press(slot: Slot): void
}
