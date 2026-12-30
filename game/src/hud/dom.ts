export function element<K extends keyof HTMLElementTagNameMap>(
  parent: HTMLElement, tag: K, className = '', label = '',
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag)
  if (className) node.className = className
  if (label) node.textContent = label
  parent.append(node)
  return node
}

export function button(parent: HTMLElement, label: string, action: () => void, className = '') {
  const node = element(parent, 'button', className, label)
  node.type = 'button'
  node.addEventListener('click', action)
  return node
}

export function text(node: HTMLElement, value: string) {
  if (node.textContent !== value) node.textContent = value
}

export function hide(node: HTMLElement, value: boolean) {
  if (node.hidden !== value) node.hidden = value
}

export function attr(node: HTMLElement, name: string, value: string) {
  if (node.getAttribute(name) !== value) node.setAttribute(name, value)
}

export function property(node: HTMLElement, name: string, value: string) {
  if (node.style.getPropertyValue(name) !== value) node.style.setProperty(name, value)
}

export function readSaved(key: string): unknown {
  try { return JSON.parse(localStorage.getItem(`drago.hud.${key}`) ?? 'null') }
  catch { return null }
}

export function save(key: string, value: unknown) {
  try { localStorage.setItem(`drago.hud.${key}`, JSON.stringify(value)) }
  catch { /* The current visit works without persistent storage. */ }
}
