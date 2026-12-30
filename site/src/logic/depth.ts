// How many pieces there are at each price, as columns of blocks.

export interface Column {
  side: "sell" | "buy";
  /** The prices the column holds. */
  least: number;
  most: number;
  quantity: number;
}

type Orders = { price: number; quantity: number }[];

/** One column for each price; if they are too many, for each stretch of prices. */
function side(orders: Orders, name: Column["side"], most: number): Column[] {
  const prices = [...new Set(orders.map((one) => one.price))].sort((a, b) => a - b);
  const groups = Math.min(most, prices.length);
  const each = prices.length / groups;
  return Array.from({ length: groups }, (_, index) => {
    const held = prices.slice(Math.round(index * each), Math.round((index + 1) * each));
    const quantity = orders.filter((one) => held.includes(one.price)).reduce((sum, one) => sum + one.quantity, 0);
    return { side: name, least: held[0]!, most: held.at(-1)!, quantity };
  });
}

/** The requests, then the offers, each from the lowest price; `most` in all. */
export function columns(sell: Orders, buy: Orders, most = 16): Column[] {
  const buys = new Set(buy.map((one) => one.price)).size;
  const sells = new Set(sell.map((one) => one.price)).size;
  // Each side has at least half of the room, or what the other leaves.
  const forBuy = Math.min(buys, Math.max(Math.floor(most / 2), most - sells));
  return [...side(buy, "buy", forBuy), ...side(sell, "sell", most - forBuy)];
}

/** How many pieces a block stands for, so that no column has more than `tall`. */
export function blockSize(most: number, tall = 10): number {
  for (let power = 1; ; power *= 10) {
    for (const step of [1, 2, 5]) {
      if (most <= step * power * tall) return step * power;
    }
  }
}
