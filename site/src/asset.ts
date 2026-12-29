/** The address of a picture or a font: the site is not always at the root. */
export const asset = (name: string) => `${import.meta.env.BASE_URL}assets/${name}`;
