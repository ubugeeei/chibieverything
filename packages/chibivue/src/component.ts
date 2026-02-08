import type { VNode } from "./vnode";
import { effect } from "./reactivity";
import { render } from "./renderer";

export interface ComponentOptions {
  setup: () => () => VNode;
}

export function createApp(component: ComponentOptions) {
  return {
    mount(selector: string) {
      const container = document.querySelector(selector);
      if (!container) {
        throw new Error(`Cannot find element: ${selector}`);
      }

      const renderFn = component.setup();

      effect(() => {
        const vnode = renderFn();
        render(vnode, container as HTMLElement);
      });
    },
  };
}
