/**
 * Where the hero of `docs/designs/reference-hero.png` has his joints, measured on the
 * picture: 1.9 tall, a little more than six heads, legs wide apart, fists closed.
 * +Z is forward, the right hand is at -X.
 */
import { place } from './sculpt.js'

export const HEIGHT = 1.9

const limbs = (side) => ({
  side,
  shoulder: [side * 0.215, 1.41, -0.015],
  /** The rolled sleeve ends here, just above the elbow. */
  sleeve: [side * 0.31, 1.215, -0.02],
  elbow: [side * 0.355, 1.135, -0.03],
  wrist: [side * 0.51, 0.965, 0.045],
  /** Middle of the fist. */
  fist: [side * 0.555, 0.895, 0.075],
  hip: [side * 0.1, 0.9, 0],
  knee: [side * 0.3, 0.61, 0.06],
  /** The trousers end here, in a folded cuff over the boot. */
  cuff: [side * 0.355, 0.42, 0.01],
  ankle: [side * 0.4, 0.13, -0.03],
  /** Where the foot points, on the ground. */
  toe: [side * 0.3, 0, 0.95],
})
export const RIGHT = limbs(-1)
export const LEFT = limbs(1)

/** The head: its origin is between the ears, z is where he looks. */
export const HEAD = place([0, 1.675, 0.02], [0, -0.03, 1])
export const CHIN = 1.565
/** Where the neck goes in the tunic, and the middle of the belt. */
export const NECK = [0, 1.475, -0.01]
export const BELT = [0, 0.99, 0]
