import type { VNode } from "./vnode";

export function render(vnode: VNode | string, container: HTMLElement): void {
  container.innerHTML = "";
  mount(vnode, container);
}

function mount(vnode: VNode | string, container: HTMLElement): void {
  if (typeof vnode === "string") {
    container.appendChild(document.createTextNode(vnode));
    return;
  }

  const el = document.createElement(vnode.tag);

  if (vnode.props) {
    for (const [key, value] of Object.entries(vnode.props)) {
      if (key.startsWith("on") && typeof value === "function") {
        const event = key.slice(2).toLowerCase();
        el.addEventListener(event, value as EventListener);
      } else {
        el.setAttribute(key, String(value));
      }
    }
  }

  for (const child of vnode.children) {
    mount(child, el);
  }

  container.appendChild(el);
}
