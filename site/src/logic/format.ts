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

const compacts = new Intl.NumberFormat("it-IT", { maximumFractionDigits: 1 });
/** For the axis of a chart: from ten thousand on, in thousands. */
export const compact = (value: number) =>
  value >= 10_000 ? `${compacts.format(value / 1000)}K` : numbers.format(value);
/** With its sign and an arrow, so that the direction does not depend on colour. */
export const change = (value: number) =>
  value === 0 ? "= 0%" : `${value > 0 ? "▲ +" : "▼ −"}${compacts.format(Math.abs(value))}%`;
export const signed = (value: number) => `${value > 0 ? "+" : value < 0 ? "−" : ""}${numbers.format(Math.abs(value))}`;
export const rounded = (value: number) => compacts.format(value);
