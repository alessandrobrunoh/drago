export type ChestView = null | { state: "closed" } | { state: "open"; loot: string[]; keyboard: boolean };

export function startArena(tell: (chest: ChestView) => void): {
  stop: () => void;
  openChest: (keyboard: boolean) => void;
  closeChest: () => void;
};
