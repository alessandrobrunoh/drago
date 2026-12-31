/**
 * Forty heroes are drawn together, each as tall as a finger: the game has a lighter copy
 * of them, that cannot be told apart from there. `--full` makes the ones for the portraits.
 */
export const IS_FULL = process.argv.includes('--full')

/** How much of the triangles is left to what the heroes are made of. */
export const SHARE = IS_FULL ? 1 : 0.42
