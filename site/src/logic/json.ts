/** Beyond this many characters a value goes on several lines. */
const WIDTH = 60;

/** Written to be read: what is short stays on one line. */
export function pretty(value: unknown, indent = ""): string {
  // The only line breaks here are those of the layout: in the texts they are escaped.
  const flat = JSON.stringify(value, null, 1).replace(/\n\s*/g, " ");
  if (typeof value !== "object" || value === null || indent.length + flat.length <= WIDTH) return flat;
  const inner = `${indent}  `;
  const [open, close, parts] = Array.isArray(value)
    ? ["[", "]", value.map((one) => pretty(one, inner))]
    : ["{", "}", Object.entries(value).map(([key, one]) => `${JSON.stringify(key)}: ${pretty(one, inner)}`)];
  return `${open}\n${parts.map((part) => inner + part).join(",\n")}\n${indent}${close}`;
}
