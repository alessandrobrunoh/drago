// How numbers and times are written, the Italian way.

// Grouped from four digits on, as the game writes them: "12.500", "2.500".
const numbers = new Intl.NumberFormat("it-IT", { maximumFractionDigits: 2, useGrouping: "always" });
const moments = new Intl.DateTimeFormat("it-IT", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
const hours = new Intl.DateTimeFormat("it-IT", { hour: "2-digit", minute: "2-digit", second: "2-digit" });

export const number = (value: number) => numbers.format(value);
export const seconds = (value: number) => `${number(value)} s`;
/** `value` goes from 0 to 100. */
export const percent = (value: number) => `${number(value)}%`;
export const gold = (value: number) => `${number(value)} Gold`;
export const between = (least: number, most: number) =>
  least === most ? number(least) : `da ${number(least)} a ${number(most)}`;
export const moment = (at: string) => moments.format(new Date(at));
export const clock = (at: Date) => hours.format(at);
