// What answers in place of the server in the demonstration, where there is none.
// The wiki is a copy of the real one; market and character are invented from it.
// Nothing is kept: a reload starts again.

import { ApiError } from "./api";
import { market } from "./demoMarket";
import type { Account, Wiki, Worn } from "./types";

let wiki: Promise<Wiki> | undefined;
let loggedIn = false;

function loadWiki(): Promise<Wiki> {
  wiki ??= fetch(`${import.meta.env.BASE_URL}wiki.json`)
    .then((response) => {
      if (!response.ok) throw new Error();
      return response.json() as Promise<Wiki>;
    })
    .catch(() => {
      wiki = undefined;
      throw new ApiError("La wiki non si carica.", 0);
    });
  return wiki;
}

export async function answer(url: string): Promise<unknown> {
  const [first, second, third, fourth] = url.replace("/api/v1/", "").split("/").map(decodeURIComponent);
  const data = await loadWiki();
  if (first === "wiki") return data;
  if (first === "market" && second) return market(data, second, third, fourth === "history");
  if (first === "account") {
    if (second === "logout" || second === "logout-all") {
      loggedIn = false;
      return undefined;
    }
    if (second === "login") loggedIn = true;
    if (!loggedIn) throw new ApiError("Non hai fatto l'accesso.", 401);
    return character(data);
  }
  throw new ApiError("Non c'è.", 404);
}

// The character ---------------------------------------------------------------

function character(data: Wiki): Account {
  const looks: [slot: string, rarity: string, durability: number][] = [
    ["weapon", "good", 82],
    ["helmet", "normal", 64],
    ["armor", "outstanding", 91],
    ["shoes", "good", 22],
    ["mount", "normal", 100],
  ];
  const worn = looks.flatMap(([slot, rarity, durability]): Worn[] => {
    const fitting = data.items.filter((item) => item.slot === slot);
    const item =
      fitting.find((one) => one.tier === 2 && (slot !== "weapon" || one.runic)) ?? fitting[0];
    if (!item) return [];
    const spells = item.spells.flatMap((group) => group.slice(0, 1));
    const rune = item.runic ? (data.runes[0]?.key ?? null) : null;
    return [{ slot, item: item.key, spells, rune, rune_broken: false, rarity, durability }];
  });
  return { name: "Prova", gold: 12500, fame: 340, health: null, worn };
}
