/**
 * Walls of wood. Each run is a post in the middle of a tile, and an arm from there to
 * each side where the wall goes on: arms are along +X, and stop where the next tile
 * begins. They are seen from both sides.
 */
import { crooked } from './houses.js'
import { BRONZE, DARK, FRESH, IRON, LOG, PLANK, put, ROPE, STONE, TIMBER, Works } from './joiner.js'

/** Half a tile, where the arms meet, and a little more to leave no line. */
const MEET = 0.508
const RAILS = [0.58, 1.34]

/** A trunk sunk in the ground, with a point cut by an axe: paler, and with few large sides. */
function stake(works, x, r, tall, turn, lean = 0) {
  works.keep(() => works.from(put([x, 0, 0], [0, turn, lean]), () => {
    works.turn([[r * 1.16, -0.02], [r * 1.02, 0.18], [r * 0.95, tall * 0.45], [r * 1.02, tall * 0.72], [r * 0.99, tall - r * 2.3]], LOG, { sides: 13, uneven: 0.11 })
    works.turn([[r * 0.95, tall - r * 2.36], [r * 0.93, tall - r * 2.25], [r * 0.52, tall - r * 0.9], [r * 0.16, tall - 0.02], [0.001, tall]], FRESH, { sides: 7, uneven: 0.08 })
  }))
  works.from(put([x, 0, 0], [0, turn, lean]), () => {
    // Bark that comes off.
    for (let i = 0; i < 3; i++) {
      const angle = works.random(0, 6.28)
      works.chunk([r * 0.34, works.random(0.16, 0.3), r * 0.14], LOG, { at: put([Math.sin(angle) * r * 0.93, works.random(0.3, tall * 0.66), Math.cos(angle) * r * 0.93], [0, (angle * 180) / Math.PI, works.random(-6, 6)]), chips: 3, deep: 1, sharp: 7, light: works.random(-0.22, 0.12) })
    }
  })
}

/** Turns of rope around a trunk, with a knot. */
function lashing(works, x, y, r, turns = 3) {
  for (let i = 0; i < turns; i++) works.hoop(r, 0.034, ROPE, { at: put([x, y + (i - (turns - 1) / 2) * 0.056, 0], [works.random(-5, 5), 0, works.random(-5, 5)]), sides: 5, count: 11, light: works.random(-0.12, 0.08) })
  works.chunk([0.05, 0.06, 0.04], ROPE, { at: put([x + r * 0.72, y, r * 0.72], [0, 45, 12]), chips: 2, sharp: 4 })
}

export function palisadePost() {
  const works = new Works(31)
  stake(works, 0, 0.19, 2.02, 10)
  // Around the rails too.
  for (const y of RAILS) lashing(works, 0, y, 0.225)
  for (const [x, z, w, turn] of [[0.17, 0.13, 0.085, 30], [-0.16, 0.14, 0.07, -20], [-0.06, -0.2, 0.08, 70]]) works.chunk([w, w * 0.8, w * 0.9], STONE, { at: put([x, w * 0.5, z], [6, turn, -8]), chips: 7, deep: 0.8, sharp: 8, light: works.random(-0.1, 0.1) })
  return works.finish('palisade-post', { foot: 0.7 })
}

/** Half of the joint of two arms: with the one that it meets, it is whole. */
function joint(works, y, z, tall, deep, dye) {
  works.chunk([0.06, tall / 2, deep / 2], dye, { at: put([MEET - 0.052, y, z]), chips: 0, sharp: 16, lines: [[-1, 1], [-1, -0.8, 0.8, 1], [-1, -0.7, 0.7, 1]] })
}

export function palisadeArm() {
  const works = new Works(32)
  // The trunks of a run are all a third of a tile apart.
  stake(works, 0.335, 0.162, 1.84, 30, 1.5)
  for (const y of RAILS) for (const z of [0.175, -0.175]) {
    works.keep(() => {
      works.beam([0, y, z], [MEET, y, z], 0.17, 0.1, TIMBER, { face: [0, 0, z], splits: 1, step: 0.5, even: true, ends: TIMBER })
      joint(works, y, z, 0.2, 0.125, IRON)
    })
    works.stud([MEET - 0.055, y, z * 1.35], [0, 0, z], 0.036, BRONZE)
    works.stud([0.335, y, z * 1.28], [0, 0, z], 0.034, PLANK)
  }
  return works.finish('palisade-arm', { foot: 0.7 })
}

/** Squared, with a cap of bronze: nobody takes it for the wall. */
export function gatePost() {
  const works = new Works(33, crooked(0, 0.012, 0))
  works.chunk([0.17, 0.13, 0.17], DARK, { at: put([0, 0.12, 0]), chips: 7, deep: 0.5, sharp: 9 })
  works.beam([0, 0.2, 0], [0, 1.72, 0], 0.27, 0.27, TIMBER, { splits: 3, even: true })
  for (const y of [0.38, 1.3]) {
    works.chunk([0.16, 0.07, 0.16], IRON, { at: put([0, y, 0]), chips: 3 })
    for (const [x, z] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) works.stud([x * 0.158, y, z * 0.158], [x, 0, z], 0.036, BRONZE)
  }
  works.chunk([0.172, 0.05, 0.172], IRON, { at: put([0, 1.7, 0]), chips: 2 })
  works.chunk([0.15, 0.045, 0.15], BRONZE, { at: put([0, 1.77, 0]), chips: 2 })
  works.turn([[0.17, 1.8], [0.13, 1.87], [0.05, 1.96], [0.001, 2.01]], IRON, { at: put([0, 0, 0], [0, 45, 0]), sides: 4, uneven: 0.02 })
  works.turn([[0.05, 1.93], [0.06, 1.965], [0.001, 2.03]], BRONZE, { sides: 7 })
  return works.finish('gate-post', { foot: 0.6 })
}

export function gateArm() {
  const works = new Works(34)
  // The second board goes on in the next tile.
  works.keep(() => {
    works.beam([0.142, 0.14, 0], [0.142, 1.6, 0], 0.216, 0.11, PLANK, { splits: 2, step: 0.5, light: -0.12, even: true })
    works.beam([0.385, 0.14, 0], [0.385, 1.72, 0], 0.248, 0.11, PLANK, { splits: 2, step: 0.5, even: true })
  })
  for (const y of [0.38, 1.3]) {
    works.keep(() => {
      works.beam([0, y, 0], [MEET, y, 0], 0.16, 0.18, IRON, { splits: 0, step: 0.5, even: true, ends: IRON })
      joint(works, y, 0, 0.19, 0.21, BRONZE)
    })
    for (const z of [1, -1]) for (const x of [0.142, 0.33]) works.stud([x, y, z * 0.09], [0, 0, z], 0.038, BRONZE)
  }
  // A board across, from one iron to the other.
  for (const z of [1, -1]) works.beam([0.06, 0.5, z * 0.07], [0.44, 1.18, z * 0.07], 0.12, 0.05, TIMBER, { face: [0, 0, z], splits: 1, even: true })
  return works.finish('gate-arm', { foot: 0.6 })
}
